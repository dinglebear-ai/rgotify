![Rgotify](https://raw.githubusercontent.com/dinglebear-ai/rgotify/main/assets/brand/banner.png)

# rgotify

Lets your AI app send Gotify notifications and look after your messages, apps and clients.

[Gotify](https://gotify.net/) is a small server you run yourself that sends messages
to your phone and browser.

Ask your assistant to "send me a notification when the backup is done", and it
arrives like any other Gotify message. It can also list your messages, check that
Gotify is up, and add or remove Gotify apps and clients. You can do the same by
hand with the `rgotify` command.

rgotify is an MCP server: a program that gives an AI app new tools. MCP is the
standard that apps such as Claude and Codex use to talk to them.

You need a Gotify server that is already running. rgotify does not replace it or
keep its own copy of your messages.

## Contents

- [Install it](#install-it)
- [Try it](#try-it)
- [Connect it to your AI app](#connect-it-to-your-ai-app)
- [What it can do](#what-it-can-do)
- [Use the command line](#use-the-command-line)
- [Settings](#settings)
- [Who can use it](#who-can-use-it)
- [Keep it safe](#keep-it-safe)
- [Run it with Docker](#run-it-with-docker)
- [When something goes wrong](#when-something-goes-wrong)
- [How it works](#how-it-works)
- [Work on the code](#work-on-the-code)
- [Names](#names)
- [Related servers](#related-servers)
- [More docs](#more-docs)
- [License](#license)

## Install it

Pick one way. If you have Node.js, `npx` is the quickest: it downloads rgotify
and runs it, with nothing else to install.

| Way | Command | Good for |
|---|---|---|
| npx | `npx -y @dinglebear/rgotify --help` | Trying it out, and AI apps on your own computer |
| Install script | `curl -fsSL https://raw.githubusercontent.com/dinglebear-ai/rgotify/main/scripts/install.sh \| bash` | A computer without Node.js. Puts `rgotify` in `~/.local/bin` |
| Docker | `docker compose -f docker-compose.prod.yml up -d` | One server that several apps share. See [Run it with Docker](#run-it-with-docker) |
| From source | `cargo build --release` | Working on the code |
| Claude Code plugin | `claude --plugin-dir plugins/gotify/claude` | Trying the plugin from a copy of this repo. See [Use the plugin](#use-the-plugin) |

The ready-made downloads work on Linux (x64), Windows (x64) and Macs with Apple
Silicon. The install script checks each download against its checksum.

### Build it from source

You need Rust 1.99.1 or newer.

```bash
git clone https://github.com/dinglebear-ai/rgotify
cd rgotify
cargo build --release
./target/release/rgotify --help
```

## Try it

### 1. Say where your Gotify server is

```bash
export GOTIFY_URL=https://gotify.example.com
```

That is enough to check that Gotify is up:

```bash
npx -y @dinglebear/rgotify health --json
```

### 2. Add your tokens

Gotify has 2 kinds of token, and each does one job. You create both in the Gotify
web page.

| Token | Setting | What it is for |
|---|---|---|
| App token, starts with `A` | `GOTIFY_APP_TOKEN` | Sending notifications |
| Client token, starts with `C` | `GOTIFY_CLIENT_TOKEN` | Everything else that needs a sign-in, such as reading messages and managing apps and clients |

```bash
export GOTIFY_APP_TOKEN=Axxxxxxxxxxxxxxxx
export GOTIFY_CLIENT_TOKEN=Cxxxxxxxxxxxxxxxx
```

### 3. Send yourself a notification

```bash
npx -y @dinglebear/rgotify send "Hello from rgotify" --title "Test"
```

## Connect it to your AI app

There are 2 ways to connect:

- **On the same computer (stdio).** The app starts rgotify itself and talks to it
  directly. This is the simplest way.
- **Over the network (HTTP).** You start rgotify once, and one or more apps
  connect to its address.

### Claude Code, on the same computer

```bash
claude mcp add gotify \
  -e GOTIFY_URL=https://gotify.example.com \
  -e GOTIFY_CLIENT_TOKEN=Cxxxxxxxxxxxxxxxx \
  -e GOTIFY_APP_TOKEN=Axxxxxxxxxxxxxxxx \
  -- npx -y @dinglebear/rgotify mcp
```

Or put it in a project's `.mcp.json`:

```json
{
  "mcpServers": {
    "gotify": {
      "command": "npx",
      "args": ["-y", "@dinglebear/rgotify", "mcp"],
      "env": {
        "GOTIFY_URL": "https://gotify.example.com",
        "GOTIFY_CLIENT_TOKEN": "Cxxxxxxxxxxxxxxxx",
        "GOTIFY_APP_TOKEN": "Axxxxxxxxxxxxxxxx"
      }
    }
  }
}
```

### Claude Code, over the network

Start rgotify first. This version only answers apps on the same computer, so it
needs no password:

```bash
GOTIFY_MCP_HOST=127.0.0.1 npx -y @dinglebear/rgotify serve
```

Check that it runs:

```bash
curl -sf http://127.0.0.1:40020/health
```

Then add it to `.mcp.json`. The `Authorization` line is only needed when you set
`GOTIFY_MCP_TOKEN`, rgotify's own password:

```json
{
  "mcpServers": {
    "gotify": {
      "type": "http",
      "url": "http://127.0.0.1:40020/mcp",
      "headers": {
        "Authorization": "Bearer ${GOTIFY_MCP_TOKEN}"
      }
    }
  }
}
```

To reach rgotify from other computers, first read
[Who can use it](#who-can-use-it).

### Codex

```toml
[mcp_servers.gotify]
command = "npx"
args = ["-y", "@dinglebear/rgotify", "mcp"]
env = { GOTIFY_URL = "https://gotify.example.com", GOTIFY_CLIENT_TOKEN = "Cxxxxxxxxxxxxxxxx", GOTIFY_APP_TOKEN = "Axxxxxxxxxxxxxxxx" }
```

### Labby

[Labby](https://github.com/dinglebear-ai/labby) puts all your MCP servers behind
one address. Start rgotify over HTTP and add its address to Labby as a server, or
let Labby start it on the same computer.

### Any other MCP app

```json
{
  "command": "rgotify",
  "args": ["mcp"],
  "env": {
    "GOTIFY_URL": "https://gotify.example.com"
  }
}
```

### Check the connection by hand

This asks a running server to check Gotify, the same way an AI app would:

```bash
curl -s -X POST http://127.0.0.1:40020/mcp \
  -H "Content-Type: application/json" \
  -H "Accept: application/json, text/event-stream" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"gotify","arguments":{"action":"health"}}}'
```

### Use the plugin

The plugin adds rgotify and a short guide for your agent in one step. There is
one for Claude Code in `plugins/gotify/claude` and one for Codex in
`plugins/gotify/codex`. Each is complete on its own. The older combined package
in `plugins/gotify` still works too.

Both start the `rgotify` command, so install rgotify first and make sure it is on
your `PATH`. To load the Claude Code plugin from a copy of this repo:

```bash
claude --plugin-dir plugins/gotify/claude
```

The plugin never changes your computer by itself. Run these once after you
install or update it:

```bash
rgotify setup repair     # create ~/.gotify and an empty settings file in it
rgotify setup install    # copy rgotify into ~/.local/bin
rgotify setup check      # look only: folder, settings file, PATH and port 40020
```

Then put your Gotify address and tokens in `~/.gotify/.env`. If you typed them
into an older version of the plugin, move them there. Never put them in the
plugin's own files.

## What it can do

rgotify has 26 tools. Each is named `gotify_` and then the action, such as
`gotify_messages` with `{"app_id":7,"limit":10}`.

There is also one older tool, `gotify`, that does everything:
`{"action":"messages","app_id":7,"limit":10}`. Use it only if you already depend
on it. Leave `action` out when you call the separate tools. A tool refuses any
input it doesn't know.

Tokens never appear in answers, not even for an app or client that was just
created. Copy those from the Gotify web page.

### Look things up

| Action | What it does | Needs | Can also take |
|---|---|---|---|
| `health` | Checks that Gotify is up | | |
| `version` | Shows the Gotify version | | |
| `info` | Shows public server details and sign-in options | | |
| `me` | Shows whose client token you use | | |
| `messages` | Lists messages | | `app_id`, `limit`, `since`, `query`, `offset` |
| `applications` | Lists apps | | `name`, a part of the name |
| `clients` | Lists clients | | |
| `plugins` | Lists Gotify's plugins | | |
| `users` | Lists users (Gotify admins only) | | |
| `user` | Shows one user (Gotify admins only) | `user_id` | |
| `status` | Shows how rgotify is doing, its settings and call counts | | |
| `help` | Shows a short guide to the actions | | |

### Send and change things

| Action | What it does | Needs | Can also take |
|---|---|---|---|
| `send` | Sends a notification | `message` | `title`, `priority`, `extras` |
| `create_application` | Adds an app | `name` | `description`, `default_priority`, `sort_key` |
| `update_application` | Changes an app | `app_id` and at least one change | `name`, `description`, `default_priority`, `sort_key` |
| `create_client` | Adds a client | `name` | `expires_after_inactivity_seconds` |
| `update_client` | Renames a client and can set when it expires | `client_id`, `name` | `expires_after_inactivity_seconds` |

### Delete things, or change them in a way that is hard to undo

These only run when you say so: with `confirm=true` in a tool call, `--confirm` on
the command line, or `GOTIFY_ALLOW_DESTRUCTIVE=true` for all of them at once.
Deleted messages, apps and clients don't come back.

| Action | What it does | Needs |
|---|---|---|
| `delete_message` | Deletes one message | `id`, `confirm` |
| `delete_application_messages` | Deletes all messages of one app | `app_id`, `confirm` |
| `delete_all_messages` | Deletes every message | `confirm` |
| `delete_application` | Deletes an app and its messages | `app_id`, `confirm` |
| `delete_client` | Deletes a client | `client_id`, `confirm` |
| `upload_application_image` | Replaces an app's picture (PNG, JPEG or GIF, up to 45 KiB) | `app_id`, `image_base64`, `confirm` |
| `delete_application_image` | Removes an app's picture | `app_id`, `confirm` |
| `enable_plugin`, `disable_plugin` | Turns a Gotify plugin on or off | `plugin_id`, `confirm` |

### Prompts and the tool list

| Kind | Name | What it is for |
|---|---|---|
| Prompt | `send_notification` | Walks an agent through sending a notification |
| Prompt | `check_status` | Checks Gotify and sums up recent messages |
| Resource | `gotify://schema/mcp-tool` | The exact inputs of every tool |

[The full list](https://github.com/dinglebear-ai/rgotify/blob/main/docs/INVENTORY.md) says which parts of Gotify 3.2.0 are covered
and which are left out on purpose.

## Use the command line

The commands do the same work as the tools. Add `--json` to get the raw answer.

```bash
rgotify health [--json]
rgotify version [--json]
rgotify me [--json]
rgotify messages [--app-id N] [--limit N] [--since N] [--json]
rgotify applications [--json]
rgotify clients [--json]
rgotify info | plugins | users | user <id> [--json]

rgotify send <message> [--title T] [--priority N] [--json]
rgotify create app <name> [--description D] [--priority N] [--sort-key KEY] [--json]
rgotify update app <app_id> [--name N] [--description D] [--priority N] [--sort-key KEY] [--json]
rgotify create client <name> [--expires-after seconds] [--json]
rgotify update client <id> <name> [--expires-after seconds] [--json]

rgotify delete message <id> [--confirm] [--json]
rgotify delete all [--confirm] [--json]
rgotify delete app <app_id> [--confirm] [--json]
rgotify delete client <client_id> [--confirm] [--json]
rgotify enable|disable plugin <id> --confirm
rgotify delete app-image|app-messages <id> --confirm
rgotify upload app-image <id> <image_base64> --confirm

rgotify serve
rgotify serve mcp
rgotify mcp
rgotify doctor [--json]
rgotify setup check [--json]
rgotify setup repair [--json]
rgotify setup install
rgotify setup plugin-hook [--no-repair] [--json]
```

- `rgotify serve` starts the server for apps that connect over the network.
  `rgotify` alone and `rgotify serve mcp` do the same.
- `rgotify mcp` is for an app that starts rgotify itself.
- `rgotify doctor` checks your settings and the connection to Gotify, and says what
  to fix.
- `setup plugin-hook` does `setup install`, `setup check` and, if needed,
  `setup repair` in one go.

These also work with a hyphen: `create-app`, `update-app`, `create-client`,
`delete-message`, `delete-all`, `delete-app`, `delete-client`.

The `status` action has no command of its own. Use `rgotify doctor --json`.

## Settings

rgotify reads its settings from environment variables. To keep them in a file,
put them in `~/.gotify/.env`, or `/data/.env` in a container, one `NAME=value` per
line. A variable that is already set wins over that file.

Settings that are not secret can also go in a `config.toml` in the folder you
start rgotify from. Environment variables win over it.

### Gotify

| Setting | Needed | What it is |
|---|---|---|
| `GOTIFY_URL` | yes | The address of your Gotify server, such as `https://gotify.example.com` |
| `GOTIFY_CLIENT_TOKEN` | for reading and managing | Your Gotify client token |
| `GOTIFY_APP_TOKEN` | for `send` | Your Gotify app token |
| `GOTIFY_ALLOW_DESTRUCTIVE` | no | `true` skips the confirmation for every delete. Off by default |

### The server

These matter when you run `rgotify serve`.

| Setting | Default | What it is |
|---|---|---|
| `GOTIFY_MCP_HOST` | `0.0.0.0` | Where it listens. `0.0.0.0` is every network, `127.0.0.1` is only this computer |
| `GOTIFY_MCP_PORT` | `40020` | The port it listens on |
| `GOTIFY_MCP_TOKEN` | empty | The password apps must send to use rgotify |
| `GOTIFY_MCP_NO_AUTH` | `false` | `true` turns the password check off. Only for use on your own computer, or behind a gateway that checks who is calling |
| `GOTIFY_NOAUTH` | `false` | `true` lets rgotify start on a network without any sign-in. See [Who can use it](#who-can-use-it) |
| `GOTIFY_MCP_ALLOWED_HOSTS` | empty | The names or addresses other computers use to reach rgotify, separated by commas, such as `192.168.1.5,myserver`. Without it only `localhost` and the public address work |
| `GOTIFY_MCP_ALLOWED_ORIGINS` | empty | Extra websites that may call rgotify from a browser, separated by commas |
| `GOTIFY_MCP_HOME` | `~/.gotify` or `/data` | The folder that `rgotify setup` uses |
| `RUNNING_IN_CONTAINER` | not set | Set it to make rgotify use `/data` |
| `RUST_LOG` | `info` for the server, `warn` otherwise | How much rgotify writes to its log |

### Sign-in with Google

These matter when you set `GOTIFY_MCP_AUTH_MODE=oauth`. You can also set all but the
encryption key in `config.toml`. [`config.example.toml`](https://github.com/dinglebear-ai/rgotify/blob/main/config.example.toml) has the names.

| Setting | Default | What it is |
|---|---|---|
| `GOTIFY_MCP_AUTH_MODE` | `bearer` | `oauth` turns on sign-in with Google |
| `GOTIFY_MCP_PUBLIC_URL` | empty | The address people use to reach rgotify |
| `GOTIFY_MCP_GOOGLE_CLIENT_ID` | empty | The client ID from Google |
| `GOTIFY_MCP_GOOGLE_CLIENT_SECRET` | empty | The client secret from Google |
| `GOTIFY_MCP_AUTH_ADMIN_EMAIL` | empty | The first Google account that may sign in |
| `GOTIFY_MCP_TOKEN_ENCRYPTION_KEY` | not set | Required. Create it with `openssl rand -hex 32`, store it with your secrets and don't change it |
| `GOTIFY_MCP_AUTH_SQLITE_PATH` | `auth.db` in `~/.gotify`, or `/data` in Docker | Where sign-ins are stored |
| `GOTIFY_MCP_AUTH_KEY_PATH` | `auth-jwt.pem` in the same folder | The key that signs them |

Older versions stored sign-ins in `~/.labby`, or `/data/.labby` in Docker. Files that are
already there stay in use, and rgotify names them when it starts. If Labby runs on the same
computer, those files are Labby's own. To give rgotify its own, set
`GOTIFY_MCP_AUTH_SQLITE_PATH` and `GOTIFY_MCP_AUTH_KEY_PATH`, for example to
`/home/you/.gotify/auth.db` and `/home/you/.gotify/auth-jwt.pem`.

Two settings in `config.toml` do nothing, and rgotify says so
when it starts: `allowed_emails` and `disable_static_token_with_oauth`.

Sign-in is handled by `lab-auth`, a library from Labby. It reads some more
`GOTIFY_MCP_*` settings that are not listed here.

### npm package

You only need these to test the package itself.

| Setting | What it does |
|---|---|
| `GOTIFY_RMCP_SKIP_DOWNLOAD=1` | Skips the download during install |
| `GOTIFY_RMCP_VERSION` or `GOTIFY_RMCP_BINARY_VERSION` | Picks the release to download |
| `GOTIFY_RMCP_REPO` | Downloads from another GitHub repo |
| `GOTIFY_RMCP_RELEASE_BASE_URL` | Downloads from another address |

## Who can use it

Anyone who can reach rgotify can use your Gotify tokens through it, so decide who
that is:

| How you run it | Who gets in |
|---|---|
| `rgotify mcp` | The app that started it. It runs as you, with everything you may do on that computer |
| `GOTIFY_MCP_HOST` starts with `127.` | Any program on this computer, without a password |
| `GOTIFY_MCP_TOKEN` is set | Apps that send the header `Authorization: Bearer <token>` |
| `GOTIFY_MCP_AUTH_MODE=oauth` | People who sign in with an allowed Google account |
| `GOTIFY_MCP_NO_AUTH=true` | Everyone who can reach it. Only for use on your own computer, or behind a gateway that checks who is calling |

rgotify won't start on a network without a password or sign-in. Set
`GOTIFY_MCP_TOKEN`, or turn on sign-in with Google. Set `GOTIFY_NOAUTH=true` only
if a gateway in front of rgotify really checks who is calling.

With a sign-in there are 2 permissions: `gotify:read` for looking things up, and
`gotify:write` for everything. `GOTIFY_MCP_TOKEN` gives both. If you come from an
older version, check who has `gotify:write`: it now really allows changes, where
every change used to be refused.

## Keep it safe

- Keep tokens and passwords in environment variables, the `.env` file or your AI
  app's secret storage. Never pass them as input to a tool. rgotify has no tool
  that asks for them.
- Before you open rgotify to other computers, set a password or a sign-in, and put
  a reverse proxy with TLS (an `https://` address) in front of it. With a
  password, let the proxy pass only `/mcp` and `/health`. With sign-in, let it pass
  every address, because the sign-in pages have their own. Keep the headers that MCP
  uses.
- Leave `GOTIFY_ALLOW_DESTRUCTIVE` off, so that an agent has to say that it means
  to delete something.
- Started by an app, rgotify runs with your own permissions. It is not a sandbox.

rgotify doesn't schedule notifications, pass on webhooks from other services, or
keep several people's data apart.

## Run it with Docker

You need the files of this repo, Docker, and a Gotify address and token. The image
is `ghcr.io/dinglebear-ai/rgotify`, for Linux on amd64.

1. Copy `.env.example` to `.env` and fill it in. Set a long random
   `GOTIFY_MCP_TOKEN`: `openssl rand -hex 32` makes one. Make the file readable
   only by you, with `chmod 600 .env`.
2. Create the Docker network once: `docker network create rustify`. Set
   `DOCKER_NETWORK` if you want to use another one.
3. Create the folder `~/.gotify`, which the container sees as `/data`. The
   container runs as user and group 1000, so they must be able to write to it. It
   never changes the owner of your files.
4. Start it:

```bash
docker compose -f docker-compose.prod.yml pull
docker compose -f docker-compose.prod.yml up -d
curl -sf http://127.0.0.1:40020/health
```

`/health` says that rgotify runs. It doesn't check that Gotify can be reached. Use
the `health` action for that.

Only this computer can reach the container at first. To change that, set
`GOTIFY_MCP_BIND_ADDRESS` or `GOTIFY_MCP_HOST_PORT`. Inside the container the port
is always 40020. Also add the address those computers use to
`GOTIFY_MCP_ALLOWED_HOSTS`, such as `192.168.1.5`, or rgotify refuses them.

Each release has its own version tag. To stay on one version, set `RGOTIFY_IMAGE`
to that tag or its digest. `latest` moves to a new release only after that exact
image has started correctly and passed a security scan.

The image holds only rgotify, the certificates it needs and a list of its parts.
It has no shell and none of your tokens.

`docker compose up -d` builds the image from your copy of the code instead.

## When something goes wrong

Start with `rgotify doctor`. It checks your settings, tokens and connection.

| What you see | Why | What to do |
|---|---|---|
| rgotify won't start: "Refusing to bind" | It would be open to the network without a password | Set `GOTIFY_MCP_TOKEN`, or `GOTIFY_MCP_HOST=127.0.0.1` to use it on this computer only |
| `401` from `/mcp` | The password or sign-in is missing or wrong | Compare `GOTIFY_MCP_TOKEN` with the header your app sends |
| `GOTIFY_URL not configured` | rgotify doesn't know where Gotify is | Set `GOTIFY_URL`, and check that this computer can open that address |
| `send` is refused by Gotify | It needs the app token, not the client token | Put the token that starts with `A` in `GOTIFY_APP_TOKEN` |
| `destructive operation blocked` | You have to confirm a delete | Add `confirm=true` or `--confirm` |
| `Host header is not allowed` | You use a name or address that rgotify doesn't know | Add it to `GOTIFY_MCP_ALLOWED_HOSTS` |
| Your app reports broken JSON | Something wrote log lines into the connection | Start rgotify directly with `rgotify mcp`, not through a script that prints text |
| npx says that the program is missing | The download failed or was skipped | Install again, check `GOTIFY_RMCP_VERSION`, or [build it from source](#build-it-from-source) |

## How it works

```text
MCP client / CLI
       |
       v
rgotify
       |
       +-- MCP shim: JSON args -> GotifyService -> structured result
       +-- CLI shim: argv -> GotifyService -> stdout
       |
       v
GotifyService
       |
       v
GotifyClient
       |
       v
Gotify REST API
```

| Path | What is in it |
|---|---|
| `src/app.rs` | The actual work, and the check before a delete |
| `src/gotify.rs` | The calls to Gotify |
| `src/mcp/` | The MCP tools, prompts and permission checks |
| `src/cli.rs`, `src/cli/` | The commands, `doctor` and `setup` |
| `src/config.rs` | Settings and their defaults |
| `packages/gotify-rmcp/` | The npm package, which downloads the right program |

The tools and the commands only read the input and show the result. Everything else
happens in `GotifyService`, so both always behave the same.

Gotify keeps the messages, users, apps and tokens. rgotify stores none of them. It
also has no web page or web API of its own, because Gotify already has both.

## Work on the code

```bash
cargo fmt -- --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --release
npm --prefix packages/gotify-rmcp run check
```

Try your build against a real Gotify server:

```bash
./target/release/rgotify --version
GOTIFY_URL=https://gotify.example.com ./target/release/rgotify health --json
```

### Files that change together

| What | Files | Must match |
|---|---|---|
| The program | `Cargo.toml`, `Cargo.lock` | The Git tag, the release files and the install scripts |
| npm package | `packages/gotify-rmcp/package.json`, `bin/rgotify.js`, `lib/platform.js`, `scripts/install.js` | The release tag and its files `rgotify-x86_64.tar.gz`, `rgotify-windows-x86_64.tar.gz` and `rgotify-macos-arm64.tar.gz` |
| GitHub release | `.github/workflows/*`, `scripts/install.sh` | The version, program name, checksums and supported systems |
| Docker | `config/Dockerfile`, `docker-compose*.yml` | Port `40020`, the check at `/health` and the settings file |
| MCP registry | `server.json` | The name `ai.dinglebear/rgotify`, the settings, the address and the version |
| Plugins | `plugins/gotify` | The Claude and Codex packages, the start command and the skill |
| Docs | `README.md`, `docs/INVENTORY.md`, `docs/QUICKSTART.md` | The program name, port, actions and settings |

The version in the npm package, the Rust package, `server.json` and the release tag
always change together. This README is copied into the npm package: run
`node packages/gotify-rmcp/scripts/sync-readme.js` after you change it.

If a release stops halfway, its workflow can be started again by hand for a tag
that already exists. It uses the code of that tag and never replaces a version that
is already published with a different one.

## Names

The project has a few names, on purpose:

| What | Name |
|---|---|
| Repository | `dinglebear-ai/rgotify` |
| Command | `rgotify` |
| npm package | `@dinglebear/rgotify`, with the commands `rgotify` and `gotify-rmcp` |
| Rust package | `gotify-mcp` |
| MCP tools | `gotify_<action>` and `gotify` |
| MCP registry | `ai.dinglebear/rgotify` |
| Settings folder | `~/.gotify`, or `/data` in containers |
| Settings | `GOTIFY_*`, `GOTIFY_MCP_*`, and `GOTIFY_RMCP_*` for the npm package |

## Related servers

More MCP servers from Dinglebear:

- [labby](https://github.com/dinglebear-ai/labby): puts all your MCP servers behind one address.
- [rapprise](https://github.com/dinglebear-ai/rapprise): sends notifications through Apprise, to Slack, email, Telegram and many more.
- [runifi](https://github.com/dinglebear-ai/runifi): looks after a UniFi network.
- [rtailscale](https://github.com/dinglebear-ai/rtailscale): manages the devices, users and keys of a Tailscale network.
- [unraid](https://github.com/dinglebear-ai/unraid): looks after an Unraid server.
- [rarcane](https://github.com/dinglebear-ai/rarcane): manages Docker containers through Arcane.
- [synapse](https://github.com/dinglebear-ai/synapse): looks after Docker and files on several computers over SSH.
- [yarr](https://github.com/dinglebear-ai/yarr): works with Sonarr, Radarr, Prowlarr, Plex and other media apps.
- [ytdl-rmcp](https://github.com/dinglebear-ai/rytdl): downloads videos and their details.
- [cortex](https://github.com/dinglebear-ai/cortex): collects and searches the logs of your computers.
- [axon](https://github.com/dinglebear-ai/axon): reads websites and searches what it found.
- [lumen](https://github.com/dinglebear-ai/lumen): searches code by meaning, on your own computer.
- [soma](https://github.com/dinglebear-ai/soma): the base for building servers like these.

## More docs

- [Quickstart](https://github.com/dinglebear-ai/rgotify/blob/main/docs/QUICKSTART.md): from nothing to a first notification.
- [Full list](https://github.com/dinglebear-ai/rgotify/blob/main/docs/INVENTORY.md): every action, command, setting and address.
- [Rust setup](https://github.com/dinglebear-ai/rgotify/blob/main/docs/RUST.md): what you need to build it.
- [How it is built](https://github.com/dinglebear-ai/rgotify/blob/main/docs/stack/ARCH.md) and [what it is built with](https://github.com/dinglebear-ai/rgotify/blob/main/docs/stack/TECH.md).
- [`server.json`](https://github.com/dinglebear-ai/rgotify/blob/main/server.json): its entry in the MCP registry.
- [Security](https://github.com/dinglebear-ai/rgotify/blob/main/SECURITY.md): how to report a problem in private.

## License

The parts written by Dinglebear are licensed under [AGPL-3.0-only](https://github.com/dinglebear-ai/rgotify/blob/main/LICENSE). If your
organization needs other terms, you can get a separate commercial license. Code from
others keeps its own license. See
[LICENSING.md](https://github.com/dinglebear-ai/rgotify/blob/main/LICENSING.md).
