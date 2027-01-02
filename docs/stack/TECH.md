---
title: "What rgotify is built with"
created: "2026-07-30"
updated: "2027-01-02"
---

# What rgotify is built with

The main libraries, and why they were picked.

## Language: Rust 1.99.1

- rgotify is one file. Nothing else has to be installed next to it.
- It is memory-safe without a garbage collector, so there are no sudden pauses.
- The compiler catches many mistakes in how the API is used.
- `reqwest` is a good HTTP client for it, with `rustls` for TLS.

## Async runtime: tokio

Lets rgotify handle many calls at once:
- `tokio::net` listens for connections.
- `tokio::signal` lets it stop cleanly on SIGTERM or Ctrl+C.
- `tokio::task` runs the tasks of the RMCP service.

## HTTP framework: axum

A small HTTP framework:
- It routes `POST /mcp` and `GET /health`.
- `tower-http` adds CORS, a size limit and logging.
- The RMCP service plugs straight into it.

## MCP SDK: rmcp 3.17.1

RMCP takes care of the MCP protocol:
- Streamable HTTP, stateless and with JSON answers.
- stdio, for apps that start rgotify themselves.
- Checking the `Host` and `Origin` headers.
- Listing tools and passing on calls.

`POST /mcp` answers with `Content-Type: application/json`. There are no SSE streams.

## HTTP client: reqwest 0.13

Makes the calls to Gotify:
- `json` reads and writes JSON.
- `rustls` adds TLS without OpenSSL.
- It can send the `X-Gotify-Key` header.

rgotify keeps no Gotify data, so it needs no database for it.

## Reading and writing data: serde, serde_json and toml

- `serde` turns settings and other types into data and back.
- `serde_json` handles tool inputs and results, and what goes to and from Gotify.
- `toml` reads `config.toml`.

## Sign-in: lab-auth

The sign-in library from the Labby repository (labby-auth 2.11.0). It:
- checks the token that apps send to the MCP server
- adds sign-in with Google when you turn it on, with permissions per sign-in. Stored sign-ins are encrypted with a key that must stay the same.

Comparing the token always takes the same time, so the time gives nothing away.

## Logging: tracing + tracing-subscriber

- `RUST_LOG` sets how much is logged.
- Lines are readable text with a time.
- Everything goes to stderr. Over stdio, stdout is only for MCP messages.

## Errors: anyhow

The code returns `anyhow::Result` everywhere: for settings, calls to Gotify and tools.

## All libraries it uses

| Crate | What for |
|-------|---------|
| `tokio` | Async runtime |
| `axum` | HTTP framework |
| `rmcp` | MCP SDK (Streamable HTTP + stdio) |
| `tower-http` | CORS and tracing middleware |
| `reqwest` | Gotify REST API client |
| `serde` / `serde_json` | Serialization |
| `toml` | Config file parsing |
| `lab-auth` | OAuth/JWT auth |
| `tracing` / `tracing-subscriber` | Structured logging |
| `anyhow` | Error handling |
| `url` | URL validation |

## Libraries for the tests

| Crate | What for |
|-------|---------|
| `tempfile` | Temporary directories for tests |
| `tower` | HTTP testing utilities |
| `rmcp` (client features) | MCP client for integration tests |

## Read more

- [ARCH.md](ARCH.md): how it is put together
- [../INVENTORY.md](../INVENTORY.md): everything in one list
