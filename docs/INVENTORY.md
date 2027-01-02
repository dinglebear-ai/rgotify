---
title: "Full list - rgotify"
created: "2026-07-30"
updated: "2027-01-02"
---

# Full list

Every action, command, setting and address of rgotify. The [README](../README.md) explains how to use them.

## MCP tools

Every action has its own tool, `gotify_<action>`, with its own inputs.
The older `gotify` tool takes the same inputs plus `action`.

### How much of Gotify 3.2.0 is covered

[Gotify's API description](https://github.com/gotify/server/blob/v3.2.0/docs/spec.json):
25 of its 43 method and path pairs are covered, including reading all messages and
reading those of one app. 2 of the 26 actions, `status` and `help`, are
rgotify's own. Not every way to sign in is covered: sending always uses the app
token from your settings. Use the Gotify web page to manage accounts and tokens.

These 18 are left out:

- the 8 `/auth/*` calls, which are for signing in by hand
- changing an application's security settings, giving a client more rights, and
  changing a password
- the 3 calls that let an admin change accounts
- the 2 calls for a plugin's settings, and its display page, which can hold
  anything, secrets included
- the `/stream` WebSocket, which never ends

To get the next page of messages, pass `next_since` as `since`, not
`next_offset`. `query` and `offset` only look at the current page.

### Actions that look things up

| Action | What it does | Needs | Can also take |
|--------|-------------|-----------------|-----------------|
| `info` | Shows public server details and sign-in options | | |
| `plugins` | Lists Gotify's plugins | | |
| `users` | Lists users (Gotify admins only) | | |
| `user` | Shows one user (Gotify admins only) | `user_id` | |
| `health` | Checks that Gotify is up. Needs no token | | |
| `version` | Shows the Gotify version. Needs no token | | |
| `me` | Shows whose client token you use | | |
| `messages` | Lists messages | | `app_id` (integer), `limit` (integer, default 50, at most 200), `since` (integer message ID), `query`, `offset` |
| `applications` | Lists applications | | `name` substring |
| `clients` | Lists clients | | |
| `status` | Shows how rgotify is doing, its settings and call counts | | |

### Actions that change things

| Action | What it does | Needs | Can also take |
|--------|-------------|-----------------|-----------------|
| `update_client` | Renames a client and can set when it expires | `client_id`, `name` | `expires_after_inactivity_seconds` |
| `send` | Sends a notification | `message` (string) | `title` (string), `priority` (integer), `extras` (object) |
| `create_application` | Creates an application | `name` (string) | `description` (string), `default_priority` (integer), `sort_key` |
| `update_application` | Changes an application | `app_id` (integer) | `name` (string), `description` (string), `default_priority` (integer), `sort_key` |
| `create_client` | Creates a client | `name` (string) | `expires_after_inactivity_seconds` |

### Actions you have to confirm

These need `confirm=true`, or `GOTIFY_ALLOW_DESTRUCTIVE=true` for all of them at once. Without it they stop with `destructive operation blocked` and change nothing.

| Action | What it does | Needs |
|--------|-------------|-----------------|
| `delete_application_messages` | Deletes one application's messages | `app_id`, `confirm` |
| `delete_application_image` | Removes the picture | `app_id`, `confirm` |
| `upload_application_image` | Replaces the picture (PNG, JPEG or GIF up to 45 KiB) | `app_id`, `image_base64`, `confirm` |
| `enable_plugin` / `disable_plugin` | Turns a plugin on or off | `plugin_id`, `confirm` |
| `delete_message` | Deletes one message | `id` (integer), `confirm` (boolean) |
| `delete_all_messages` | Deletes every message | `confirm` (boolean) |
| `delete_application` | Deletes an application and all its messages | `app_id` (integer), `confirm` (boolean) |
| `delete_client` | Deletes a client | `client_id` (integer), `confirm` (boolean) |

### Help

| Action | What it does |
|--------|-------------|
| `help` | Shows a short guide to all actions |

## Commands

The commands do the same work as the tools.

### Look things up

```
rgotify health [--json]
rgotify version [--json]
rgotify me [--json]
rgotify messages [--app-id N] [--limit N] [--since N] [--json]
rgotify applications [--json]
rgotify clients [--json]
rgotify info | plugins | users | user <id> [--json]
```

### Change things

```
rgotify send <message> [--title T] [--priority N] [--json]
rgotify create app <name> [--description D] [--priority N] [--sort-key KEY] [--json]
rgotify update app <app_id> [--name N] [--description D] [--priority N] [--sort-key KEY] [--json]
rgotify create client <name> [--expires-after seconds] [--json]
rgotify update client <id> <name> [--expires-after seconds] [--json]
```

### Commands you have to confirm

```
rgotify delete message <id> [--confirm] [--json]
rgotify delete all [--confirm] [--json]
rgotify delete app <app_id> [--confirm] [--json]
rgotify delete client <client_id> [--confirm] [--json]
rgotify enable|disable plugin <id> --confirm
rgotify delete app-image|app-messages <id> --confirm
rgotify upload app-image <id> <image_base64> --confirm
```

### Start the server

```
rgotify                  # HTTP MCP server (port 40020)
rgotify serve            # Same
rgotify serve mcp        # Same
rgotify mcp              # for an app that starts rgotify itself (stdio)
rgotify --help
rgotify --version
```

### Check and set up

```
rgotify doctor [--json]
rgotify setup check [--json]
rgotify setup repair [--json]
rgotify setup install
rgotify setup plugin-hook [--no-repair] [--json]
```

## Settings

| Setting | Needed | Default | Secret | What it is |
|----------|----------|---------|-----------|-------------|
| `GOTIFY_URL` | yes | | no | The address of your Gotify server |
| `GOTIFY_CLIENT_TOKEN` | for reading and managing | | yes | Gotify client token. Starts with `C` |
| `GOTIFY_APP_TOKEN` | for `send` | | yes | Gotify app token. Starts with `A` |
| `GOTIFY_ALLOW_DESTRUCTIVE` | no | `false` | no | `true` skips the confirmation |
| `GOTIFY_MCP_HOST` | no | `0.0.0.0` | no | Where the server listens |
| `GOTIFY_MCP_PORT` | no | `40020` | no | The port the server listens on |
| `GOTIFY_MCP_TOKEN` | no | | yes | The password apps must send |
| `GOTIFY_MCP_NO_AUTH` | no | `false` | no | `true` turns the password check off |
| `GOTIFY_NOAUTH` | no | `false` | no | `true` lets the server start on a network without a password or sign-in |
| `GOTIFY_MCP_ALLOWED_HOSTS` | no | | no | Names or addresses other computers use to reach rgotify, separated by commas. It refuses others |
| `GOTIFY_MCP_ALLOWED_ORIGINS` | no | | no | Extra websites that may call the server from a browser, separated by commas |
| `GOTIFY_MCP_AUTH_MODE` | no | `bearer` | no | `oauth` turns on sign-in with Google |
| `GOTIFY_MCP_PUBLIC_URL` | with `oauth` | | no | The address people use to reach the server |
| `GOTIFY_MCP_GOOGLE_CLIENT_ID` | with `oauth` | | no | The client ID from Google |
| `GOTIFY_MCP_GOOGLE_CLIENT_SECRET` | with `oauth` | | yes | The client secret from Google |
| `GOTIFY_MCP_AUTH_ADMIN_EMAIL` | with `oauth` | | no | The first Google account that may sign in |
| `GOTIFY_MCP_TOKEN_ENCRYPTION_KEY` | with `oauth` | | yes | Encrypts stored sign-ins. Keep it the same |
| `GOTIFY_MCP_AUTH_SQLITE_PATH` | no | `<data>/auth.db` | no | Where sign-ins are stored |
| `GOTIFY_MCP_AUTH_KEY_PATH` | no | `<data>/auth-jwt.pem` | no | The key file that signs them |
| `GOTIFY_MCP_HOME` | no | `~/.gotify` or `/data` | no | The folder that `rgotify setup` uses |
| `RUNNING_IN_CONTAINER` | no | | no | Set it to make rgotify use `/data` |
| `RUST_LOG` | no | `info` for the server, `warn` otherwise | no | How much is written to the log |

## Addresses

| Address | Method | Needs a password | What it is |
|----------|--------|---------------|-------------|
| `/mcp` | POST | Yes, unless it listens on `127.` or the check is off | Where AI apps connect (Streamable HTTP) |
| `/health` | GET | No | Says that rgotify runs: `{"status":"ok"}`. Doesn't check Gotify |

## Port

| Port | Protocol | What for |
|------|----------|---------|
| 40020 | TCP | The MCP server |

## Libraries it uses

| Crate | What for |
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

## Libraries for the tests

| Crate | What for |
|-------|---------|
| `tempfile` | Temporary directories for tests |
| `tower` | HTTP testing utilities |
| `rmcp` (client features) | MCP client for integration tests |
