---
title: "How rgotify is built"
created: "2026-07-30"
updated: "2027-01-02"
---

# How rgotify is built

For people who work on the code. The [README](../../README.md) explains how to use rgotify.

## The path of a call

```
Claude / MCP client  (Claude Code, Codex, curl)
         │
         ▼
HTTP Transport (axum, port 40020)
         │
         ▼
Auth Middleware  (bearer token check)
         │
         ▼
RMCP Streamable HTTP service  (stateless JSON-response mode)
         │
         ▼
mcp/tools.rs  (thin shim: parse JSON args → call service)
         │
         ▼
GotifyService (app.rs)  (business logic, destructive gate)
         │
         ▼
GotifyClient (gotify.rs)  (reqwest HTTP client)
         │  X-Gotify-Key: <token>
         ▼
Gotify REST API  (external server)
```

## How it starts (main.rs)

`main.rs` reads the first argument and picks one of 3 ways to run:

| Arguments | Function | What it does |
|------|-------------|-------------|
| (none), `serve`, `serve mcp` | `serve_mcp()` | Serves MCP over Streamable HTTP on port 40020 |
| `mcp` | `serve_stdio_mcp()` | Serves MCP over stdio, for an app that starts rgotify itself |
| anything else | `run_cli()` | Runs one command and stops |

All 3 load the same `Config` and create the same `GotifyService`. Only the way calls come in differs. The `setup` commands run before any of this and load no `Config`.

## What each part does

### gotify.rs: talks to Gotify

- Holds the `reqwest::Client` and Gotify's address.
- Makes every call to Gotify: GET, POST, PUT and DELETE.
- Sends the right token in the `X-Gotify-Key` header: `app_token` for `send_message`, `client_token` for everything else that needs one.
- Turns an empty answer into `{"status":"ok"}`.
- Stops with the HTTP status and the answer when it is not 2xx.
- Makes no decisions. It only handles HTTP.

### app.rs: `GotifyService`, the actual work

- The commands and the MCP tools share one `GotifyService`.
- `destructive_gate(confirm)` is the one check before anything is deleted or replaced. It returns `Err` unless `confirm == true` or `allow_destructive == true`.
- It checks input such as the size of a picture, and then calls `GotifyClient`.

### mcp/tools.rs: the MCP tools

- `execute_tool(state, action, args)` runs one action and counts calls and errors. The list in `mcp/schemas.rs` gives each `gotify_*` tool its inputs and its permission. The older `gotify` tool still works.
- `dispatch(state, action, args)` finds the action, reads its inputs from the `serde_json::Value` and calls `GotifyService`.
- It makes no decisions. Input it can't read returns an `anyhow::Error`.

### cli.rs: the commands

- Reads the arguments into a `CliCommand`.
- Calls the same `GotifyService` methods as the MCP tools.
- Prints the result as text, or as JSON with `--json`.

### mcp.rs and mcp/routes.rs: the HTTP server

- Sets up `/mcp` and `/health` with `axum::Router`.
- `AuthPolicy` decides whether callers are checked, or not because only this computer can reach the server.
- Passes `/mcp` to the RMCP service.

## One call from start to finish

```
POST /mcp  { "method": "tools/call", "params": { "name": "gotify_send", "arguments": { "message": "..."} } }
   ↓
Auth middleware  (checks Authorization: Bearer header)
   ↓
RMCP layer  (validates JSON-RPC envelope, routes to tool handler)
   ↓
execute_tool("send", args)
   ↓
dispatch() → match "send" → GotifyService::send(...)
   ↓
GotifyClient::send_message(...)  →  POST /message  (X-Gotify-Key: <app_token>)
   ↓
Gotify server returns created message JSON
   ↓
Value returned up the call stack → wrapped in MCP content → JSON-RPC response
```

## Who is let in

The first row that fits counts.

| When | What happens |
|-----------|---------------|
| stdio | Not checked. Only the app that started rgotify can talk to it |
| `GOTIFY_MCP_NO_AUTH=true` | Not checked |
| The host starts with `127.` | Not checked. Only this computer can reach it |
| `GOTIFY_MCP_AUTH_MODE=oauth` | Every `/mcp` call needs a sign-in |
| `GOTIFY_MCP_TOKEN` is set | Every `/mcp` call needs that token |
| Nothing is set, and the host is not loopback | The server doesn't start, unless `GOTIFY_NOAUTH=true` |

`/health` never needs a password.

## When something fails

| Where | What is wrong | What happens |
|--------|-------|----------|
| Auth middleware | The token is missing or wrong | HTTP 401 |
| Tool dispatch | No such tool | RMCP tool error |
| Tool handler | A needed input is missing | RMCP "invalid params" error |
| Destructive gate | Not confirmed | `anyhow::Error` → MCP `isError: true` |
| `GotifyClient` | Gotify's answer is not 2xx | `anyhow::bail!` with the status and the answer |
| Config | `GOTIFY_URL` is empty | rgotify starts and logs a warning. Each call to Gotify fails, and `health` says why |

## Read more

- [TECH.md](TECH.md): what it is built with, and why
- [../INVENTORY.md](../INVENTORY.md): every action, command and setting
- [../../README.md](../../README.md): how to use it
