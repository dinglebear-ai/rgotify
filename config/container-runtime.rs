//! Std-only static init and liveness probe for the scratch release image.
#![forbid(unsafe_code)]

use std::env;
use std::ffi::OsString;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, ExitCode};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn health() -> io::Result<()> {
    let port = env::var("GOTIFY_MCP_PORT")
        .unwrap_or_else(|_| "40020".to_owned())
        .parse::<u16>()
        .ok()
        .filter(|port| *port != 0)
        .ok_or_else(|| io::Error::other("invalid local health port"))?;
    // Keep probes inside the container, selecting the listener family where
    // possible. Fall back to the other loopback family if it cannot connect.
    let v4 = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let v6 = SocketAddr::from((Ipv6Addr::LOCALHOST, port));
    let host = env::var("GOTIFY_MCP_HOST").unwrap_or_default();
    let (primary, secondary) = if host.starts_with('[') || host.parse::<Ipv6Addr>().is_ok() {
        (v6, v4)
    } else {
        (v4, v6)
    };
    let timeout = Duration::from_secs(1);
    let mut conn = TcpStream::connect_timeout(&primary, timeout)
        .or_else(|_| TcpStream::connect_timeout(&secondary, timeout))?;
    conn.set_read_timeout(Some(timeout))?;
    conn.set_write_timeout(Some(timeout))?;
    conn.write_all(b"GET /health HTTP/1.0\r\nHost: localhost\r\nConnection: close\r\n\r\n")?;
    // Local liveness must be a small successful JSON response.
    let mut response = String::new();
    conn.take(4097).read_to_string(&mut response)?;
    let (headers, body) = response
        .split_once("\r\n\r\n")
        .ok_or_else(|| io::Error::other("invalid local health response"))?;
    let code = headers
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1));
    if response.len() > 4096 || code != Some("200") || body.trim() != r#"{"status":"ok"}"# {
        return Err(io::Error::other("local health response was not successful"));
    }
    Ok(())
}

fn validate_data_dir() -> io::Result<()> {
    fs::create_dir_all("/data/logs")?;
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    let probe = Path::new("/data").join(format!(".rgotify-write-{}-{nonce}", std::process::id()));
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)?;
    drop(file);
    fs::remove_file(probe)
}

fn start(args: &[OsString]) -> io::Result<()> {
    let help_or_version = args
        .first()
        .and_then(|arg| arg.to_str())
        .is_some_and(|arg| matches!(arg, "--version" | "-V" | "--help" | "-h" | "help"));
    if !help_or_version {
        if ["GOTIFY_URL", "GOTIFY_CLIENT_TOKEN"]
            .iter()
            .any(|key| env::var_os(key).is_none_or(|value| value.is_empty()))
        {
            return Err(io::Error::other(
                "GOTIFY_URL and GOTIFY_CLIENT_TOKEN must be set at runtime",
            ));
        }
        validate_data_dir()
            .map_err(|_| io::Error::other("/data must be writable by the container UID/GID"))?;
    }
    // Replace PID 1; no shell, root privileges or host volume chmod/chown.
    Err(Command::new("/usr/local/bin/rgotify").args(args).exec())
}

fn main() -> ExitCode {
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let result = if args.len() == 1 && args[0] == "--container-health" {
        health()
    } else {
        start(&args)
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rgotify-container: {error}");
            ExitCode::FAILURE
        }
    }
}
