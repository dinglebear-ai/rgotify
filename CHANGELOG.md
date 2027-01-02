# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.4.0](https://github.com/dinglebear-ai/rgotify/compare/v0.3.0...v0.4.0) (2027-01-02)


### Added

* add a logo, tool icons and store pictures ([#44](https://github.com/dinglebear-ai/rgotify/issues/44)) ([d03a423](https://github.com/dinglebear-ai/rgotify/commit/d03a423875c620407751f8fd48a620b3e6a8fae2))
* publish verified non-root Gotify container images ([#43](https://github.com/dinglebear-ai/rgotify/issues/43)) ([a417d49](https://github.com/dinglebear-ai/rgotify/commit/a417d49e2c3ed7d1803953b5630a6121409afabd))


### Fixed

* **ci:** preserve native MSVC compiler in hosted release ([#42](https://github.com/dinglebear-ai/rgotify/issues/42)) ([2aadd77](https://github.com/dinglebear-ai/rgotify/commit/2aadd774d4953529b82b58129bece676c1319820))
* read sign-in settings from config.toml and keep sign-ins in rgotify's own folder ([#48](https://github.com/dinglebear-ai/rgotify/issues/48)) ([196faa8](https://github.com/dinglebear-ai/rgotify/commit/196faa8ef86f567eb4294cbf0589d25eec572d99))
* **release:** raise the version in Cargo.lock too ([#47](https://github.com/dinglebear-ai/rgotify/issues/47)) ([bdd061b](https://github.com/dinglebear-ai/rgotify/commit/bdd061b9a7b19c549a15464764e34fff30855a8b))

## [Unreleased]

- Add a logo, a README banner and an icon for every kind of tool. MCP apps now show them for the server and its tools.
- Sign-in with Google reads `[mcp.auth]` in `config.toml`. Before, only environment variables worked and the server didn't start with the values in the file.
- Store sign-ins in `~/.gotify`, or `/data` in Docker. Files that are already in `~/.labby` stay in use.
- Say at startup which sign-in settings in `config.toml` do nothing: `allowed_emails` and `disable_static_token_with_oauth`.
- Publish scanned Linux amd64 GHCR images from immutable release source.
- Use statically linked musl binaries, a scratch runtime and unprivileged UID/GID
  1000, with a local health check and explicit host appdata ownership.

## [0.3.0](https://github.com/dinglebear-ai/rgotify/compare/v0.2.0...v0.3.0) (2027-01-01)

OAuth deployments (GOTIFY_MCP_AUTH_MODE=oauth) now require a stable
GOTIFY_MCP_TOKEN_ENCRYPTION_KEY for provider credentials at rest. Existing
bearer and loopback modes do not require this setting.

Before an approved OAuth upgrade, back up the OAuth state database and current
configuration. If an encryption key already exists, retain it; otherwise
generate a 32-byte random secret with openssl rand -hex 32 and store it once
as GOTIFY_MCP_TOKEN_ENCRYPTION_KEY in the protected service environment.
Keep that exact value across restarts and out of shell history and logs.
After restarting during the agreed maintenance window, verify readiness and
an OAuth sign-in. Reauthenticate if pre-upgrade sessions need renewal.
Do not add this setting to bearer-only deployments just to upgrade.

### Added

- Native Apple Silicon macOS ARM64 release archives and version-verified installers.
- Independent native Claude and Codex plugin packs using the installed stdio MCP binary.
- Current compatible stable Rust dependencies, rmcp 3.17.1, Rust 1.99.1, and matched Kache 2.6.1 CI client/engine.

### Changed

- Add typed Gotify tools with the legacy dispatcher, server info, plugin and
  user discovery, plugin toggles, application image and per-app message
  management, sort keys, and client updates and expiry.
- Honor documented write scopes, retain confirmation gates, redact tokens
  from responses and stop forwarding raw upstream errors or redirects.
- Preserve omitted application fields, expose paging cursors, and handle
  empty mutation responses.

## [0.2.0](https://github.com/dinglebear-ai/rgotify/compare/v0.1.2...v0.2.0) (2026-08-05)


### Added

* **release:** publish canonical MCP Registry metadata ([#20](https://github.com/dinglebear-ai/rgotify/issues/20)) ([0f5abc0](https://github.com/dinglebear-ai/rgotify/commit/0f5abc02c341fc386a5172353f2df2a479cbbf3b))


### Fixed

* **ci:** preserve existing Kache config ([#19](https://github.com/dinglebear-ai/rgotify/issues/19)) ([30afba9](https://github.com/dinglebear-ai/rgotify/commit/30afba9dfd6fe9a0db3ac2e5d49b672772f0a78b))
* **compose:** bind MCP to trusted interfaces ([#22](https://github.com/dinglebear-ai/rgotify/issues/22)) ([f705529](https://github.com/dinglebear-ai/rgotify/commit/f70552945677077402df04513f98e182e6531e57))
* **mcp:** use DNS-only Registry publisher ([#21](https://github.com/dinglebear-ai/rgotify/issues/21)) ([c77b440](https://github.com/dinglebear-ai/rgotify/commit/c77b4402f2fbfb872048adec667c7a969177ea0a))
* publish npm launcher as @dinglebear/rgotify ([a73f7e1](https://github.com/dinglebear-ai/rgotify/commit/a73f7e1f7716e90643d4580ace32cef3e1064c45))
* **release:** sync launcher binary version ([#25](https://github.com/dinglebear-ai/rgotify/issues/25)) ([6ebdab4](https://github.com/dinglebear-ai/rgotify/commit/6ebdab439573318df808476ad37011d3a774df88))
* **release:** update workspace-owned version ([#23](https://github.com/dinglebear-ai/rgotify/issues/23)) ([922b34f](https://github.com/dinglebear-ai/rgotify/commit/922b34fc7c9a76986b9e8d24d8b27d67575b84bf))
* route rust builds through sccache wrapper ([1b01ba0](https://github.com/dinglebear-ai/rgotify/commit/1b01ba0343043777f71105235d1cb16524451e84))
* **version:** resync server.json/package.json to the released 0.1.2 ([#10](https://github.com/dinglebear-ai/rgotify/issues/10)) ([2dd84ee](https://github.com/dinglebear-ai/rgotify/commit/2dd84ee96974381a7fe206bc5b87a8c0d88adb7b))

## [0.1.2](https://github.com/jmagar/rgotify/compare/v0.1.1...v0.1.2) (2026-07-08)


### Fixed

* **ci:** switch OpenWiki to local openai-compatible proxy ([e7591aa](https://github.com/jmagar/rgotify/commit/e7591aafefec7b9bbf75e198b5b0cf2a86bb23a3))

## [Unreleased]

### Fixed

- Package release archives with the canonical internal binary names expected by the npm installer and support asset-only recovery runs.
- Publish npm releases through token-free OIDC and allow the release workflow to resume an existing immutable tag.
- Keep the npm launcher `binaryVersion` synchronized with the release tag so it downloads the matching native binary.
- Update the workspace-owned Cargo version explicitly during release-please runs instead of treating the inherited package version as directly tagged.

### Changed


- Relicense Dinglebear-owned original work under AGPL-3.0-only and document separate commercial licensing; third-party material retains its original terms.
- Pin the shared Rust cache action to Kache 0.13.0 so hosted and self-hosted jobs use the same stabilized daemon protocol.
- Bind the production MCP port only to DEVHOST's Tailscale and LAN addresses instead of every host interface.

## [0.1.1] - 2026-06-01

### Changed

- Plugin `SessionStart`/`ConfigChange` hooks now call `${CLAUDE_PLUGIN_ROOT}/bin/rgotify setup plugin-hook` directly instead of going through the `plugin-setup.sh` shell wrapper. The env-var mapping the script performed (`CLAUDE_PLUGIN_OPTION_*` → `GOTIFY_*`, plus `CLAUDE_PLUGIN_DATA` → `GOTIFY_MCP_HOME`) now lives in `apply_plugin_options()` in `src/cli/setup.rs`, applied at the top of the plugin-hook path. The script's `.env`-fallback was dropped (immaterial: the binary never persists option values to `.env` and the setup checks read live process env).

### Removed

- `plugins/gotify/hooks/plugin-setup.sh` — the wrapper was a pure env-mapping middleman now handled by the binary's `setup plugin-hook` command.

## [0.1.0] - 2026-05-13

### Added

- Initial release of `gotify-mcp`: Rust MCP server bridging Claude to a Gotify push notification server.
- MCP tool `gotify` with action dispatch: `health`, `version`, `me`, `messages`, `applications`, `clients`, `send`, `create_application`, `update_application`, `create_client`, `delete_message`, `delete_all_messages`, `delete_application`, `delete_client`, `help`.
- Destructive operation safety gate: requires `confirm=true` or `GOTIFY_ALLOW_DESTRUCTIVE=true`.
- RMCP Streamable HTTP transport on port 9158.
- stdio MCP transport for local child-process clients.
- CLI with matching commands for all actions.
- Dual-token model: `GOTIFY_CLIENT_TOKEN` for management, `GOTIFY_APP_TOKEN` for sending.
