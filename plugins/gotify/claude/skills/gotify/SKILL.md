---
name: gotify
description: Use Gotify for push notifications, notification history, applications, clients, plugins, user metadata and service health through typed MCP tools or the rgotify CLI.
---

# Gotify

Prefer the individual `gotify_<action>` MCP tools. Call `gotify_help` or discover
`tools/list` for the exact available schemas. The legacy `gotify` router accepts
`action=<suffix>`; individual tools never accept an action field.

## Read operations

- `gotify_health`, `gotify_version`, `gotify_info`: upstream health, version and public login settings.
- `gotify_status`: local runtime counts and upstream health.
- `gotify_me`, `gotify_users`, `gotify_user(user_id)`: user information subject to upstream permission.
- `gotify_messages(app_id?, limit?, since?, query?, offset?)`: history. Default limit 50, max 200. Use `next_since` as the next page's `since`; reset the page-local offset to zero.
- `gotify_applications(name?)`, `gotify_clients`, `gotify_plugins`: service inventory, without tokens.

## Write operations

| Tool suffix | Required | Optional |
|---|---|---|
| `send` | message | title, priority, extras |
| `create_application` | name | description, default_priority, sort_key |
| `update_application` | app_id, at least one changed field | name, description, default_priority, sort_key |
| `create_client` | name | expires_after_inactivity_seconds |
| `update_client` | client_id, name | expires_after_inactivity_seconds |

For rich notification content, extras may include `{"client::display":{"contentType":"text/markdown"}}`.
Application and client creation return metadata, not raw credentials. Provision credentials through Gotify's UI.
The update application operation reads existing values first to preserve omitted fields.

## Destructive operations

Confirm user intent before calling mutations that remove data or change plugin/image state.
The server requires `confirm=true` (or an explicit operator-level destructive configuration).
Never choose a different execution path just to avoid a confirmation.

| Tool suffix | Required fields beyond confirm |
|---|---|
| `delete_message` | id |
| `delete_all_messages` | none (all applications) |
| `delete_application` | app_id |
| `delete_application_messages` | app_id |
| `delete_client` | client_id |
| `delete_application_image` | app_id |
| `upload_application_image` | app_id, image_base64 (PNG/GIF/JPEG up to 45 KiB) |
| `enable_plugin`, `disable_plugin` | plugin_id |

## CLI fallback

If the tools are unavailable, use `rgotify --help` and the CLI with the same confirmation and authorization requirements.
For example, `rgotify messages --limit 20 --json` or `rgotify applications --json`.
Use `--confirm` only after confirmation for destructive operations.
Do not invoke direct HTTP requests to circumvent missing permissions.

## Connection and credentials

- Local plugins launch `rgotify mcp` from PATH (use the matching release or npm launcher for Linux/Windows x64 or Apple Silicon macOS) using stdio and the existing `~/.gotify/.env` (or `/data/.env` inside containers) or inherited environment.
- `GOTIFY_URL` is the upstream URL. `GOTIFY_CLIENT_TOKEN` is for management, while `GOTIFY_APP_TOKEN` is for sending only. Public health, version and info use no upstream token.
- HTTP MCP clients connect to `/mcp` on configured port 40020, with bearer or configured OAuth. OAuth requires a stable secret `GOTIFY_MCP_TOKEN_ENCRYPTION_KEY`.
- Reads require `gotify:read` or `gotify:write`; writes require `gotify:write`.
- Never ask for, expose, or embed raw credentials in tool arguments or plugin manifests.
