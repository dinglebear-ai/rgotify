---
title: "Component Inventory - gotify-rmcp"
created: "2026-07-30"
updated: "2026-07-30"
---

# Component Inventory — gotify-rmcp

Complete listing of all MCP actions, CLI commands, environment variables, and HTTP endpoints.

## MCP tool: `gotify`

Every action has a `gotify_<action>` tool with its own input schema.
The legacy `gotify` tool also accepts these parameters plus `action`.

### Gotify 3.2.0 coverage

[Upstream spec](https://github.com/gotify/server/blob/v3.2.0/docs/spec.json):
25 of 43 method/path pairs, including both global and per-app message reads.
26 actions include two local actions (`status` and `help`). Route coverage
does not mean all auth modes: sending always uses the configured app token.
Use the Gotify UI for account and credential administration.

Not exposed (18): eight `/auth/*` operations (interactive login/session
flows), application security updates, client elevation, password changes,
three admin account mutations, two plugin config operations and raw plugin
display (arbitrary data including secrets), and the continuous `/stream`
WebSocket. Pagination uses `next_since` as the next `since` value, not
`next_offset`; text filtering and offset apply to the current page only.

### Read actions

| Action | Description | Required params | Optional params |
|--------|-------------|-----------------|-----------------|
| `info` | Public server and login options | — | — |
| `plugins` | Plugin metadata | — | — |
| `users` | List users (admin) | — | — |
| `user` | Get user (admin) | `user_id` | — |
| `health` | Server health check (no Gotify auth) | — | — |
| `version` | Server version (no Gotify auth) | — | — |
| `me` | Current authenticated user | — | — |
| `messages` | List messages | — | `app_id` (integer), `limit` (integer, default 50), `since` (integer message ID), `query`, `offset` |
| `applications` | List all applications | — | `name` substring |
| `clients` | List all clients | — | — |
| `status` | Runtime status, config snapshot, and counters | — | — |

### Write actions

| Action | Description | Required params | Optional params |
|--------|-------------|-----------------|-----------------|
| `update_client` | Rename client and optionally set expiry | `client_id`, `name` | `expires_after_inactivity_seconds` |
| `send` | Send a push notification | `message` (string) | `title` (string), `priority` (integer), `extras` (object) |
| `create_application` | Create an application | `name` (string) | `description` (string), `default_priority` (integer), `sort_key` |
| `update_application` | Update an application | `app_id` (integer) | `name` (string), `description` (string), `default_priority` (integer), `sort_key` |
| `create_client` | Create a client | `name` (string) | `expires_after_inactivity_seconds` |

### Destructive actions

Require `confirm=true` or `GOTIFY_ALLOW_DESTRUCTIVE=true`. Without either, returns error: `"destructive operation — pass confirm=true or set GOTIFY_ALLOW_DESTRUCTIVE=true"`.

| Action | Description | Required params |
|--------|-------------|-----------------|
| `delete_application_messages` | Clear one application's messages | `app_id`, `confirm` |
| `delete_application_image` | Remove image | `app_id`, `confirm` |
| `upload_application_image` | Replace image (PNG, JPEG or GIF up to 45 KiB) | `app_id`, `image_base64`, `confirm` |
| `enable_plugin` / `disable_plugin` | Change plugin state | `plugin_id`, `confirm` |
| `delete_message` | Delete one message | `id` (integer), `confirm` (boolean) |
| `delete_all_messages` | Delete all messages | `confirm` (boolean) |
| `delete_application` | Delete an application and all its messages | `app_id` (integer), `confirm` (boolean) |
| `delete_client` | Delete a client | `client_id` (integer), `confirm` (boolean) |

### Meta

| Action | Description |
|--------|-------------|
| `help` | Built-in markdown documentation for all actions |

## CLI commands

All CLI commands call the same `GotifyService` methods as the MCP actions.

### Read commands

```
rgotify health [--json]
rgotify version [--json]
rgotify me [--json]
rgotify messages [--app-id N] [--limit N] [--since N] [--json]
rgotify applications [--json]
rgotify clients [--json]
rgotify info | plugins | users | user <id> [--json]
```

### Write commands

```
rgotify send <message> [--title T] [--priority N] [--json]
rgotify create app <name> [--description D] [--priority N] [--json]
rgotify create client <name> [--expires-after seconds] [--json]
rgotify update client <id> <name> [--expires-after seconds] [--json]
```

### Destructive commands

```
rgotify delete message <id> [--confirm] [--json]
rgotify delete all [--confirm] [--json]
rgotify delete app <app_id> [--confirm] [--json]
rgotify delete client <client_id> [--confirm] [--json]
rgotify enable|disable plugin <id> --confirm
rgotify delete app-image|app-messages <id> --confirm
rgotify upload app-image <id> <image_base64> --confirm
```

### Server modes

```
rgotify                  # HTTP MCP server (port 40020)
rgotify serve            # Same
rgotify serve mcp        # Same
rgotify mcp              # stdio MCP transport
rgotify --help
rgotify --version
```

## Environment variables

| Variable | Required | Default | Sensitive | Description |
|----------|----------|---------|-----------|-------------|
| `GOTIFY_URL` | yes | — | no | Gotify server base URL |
| `GOTIFY_CLIENT_TOKEN` | yes | — | yes | Client token (starts `C`) for management |
| `GOTIFY_APP_TOKEN` | yes for send | — | yes | App token (starts `A`) for sending |
| `GOTIFY_ALLOW_DESTRUCTIVE` | no | `false` | no | Skip confirm gate for destructive ops |
| `GOTIFY_MCP_HOST` | no | `0.0.0.0` | no | MCP HTTP bind host |
| `GOTIFY_MCP_PORT` | no | `40020` | no | MCP HTTP bind port |
| `GOTIFY_MCP_TOKEN` | no | — | yes | Static bearer token for MCP auth |
| `GOTIFY_MCP_NO_AUTH` | no | `false` | no | Disable MCP authentication |
| `GOTIFY_MCP_PUBLIC_URL` | no | — | no | Public URL (reserved for OAuth mode) |
| `GOTIFY_MCP_AUTH_ADMIN_EMAIL` | no | — | no | Admin email (reserved for OAuth mode) |
| `RUST_LOG` | no | `info` | no | Log filter |

## HTTP endpoints

| Endpoint | Method | Auth required | Description |
|----------|--------|---------------|-------------|
| `/mcp` | POST | Yes (when token set) | RMCP Streamable HTTP endpoint |
| `/health` | GET | No | Health probe — always `{"status":"ok"}` |

## Network ports

| Port | Protocol | Purpose |
|------|----------|---------|
| 40020 | TCP | RMCP Streamable HTTP MCP server |

## Runtime dependencies

| Crate | Purpose |
|-------|---------|
| `tokio` | Async runtime |
| `axum` | HTTP framework |
| `rmcp` (=3.17.1) | MCP SDK (Streamable HTTP + stdio) |
| `tower-http` | CORS and tracing middleware |
| `reqwest` | Gotify REST API HTTP client |
| `serde` / `serde_json` | Serialization |
| `toml` | Config file parsing |
| `lab-auth` (labby-auth 2.11.0) | OAuth/JWT auth, encrypted token state |
| `tracing` / `tracing-subscriber` | Structured logging |
| `anyhow` | Error handling |
| `url` | URL validation |

## Development dependencies

| Crate | Purpose |
|-------|---------|
| `tempfile` | Temporary directories for tests |
| `tower` | HTTP testing utilities |
| `rmcp` (client features) | MCP client for integration tests |
