# Gotify for claude

Self-contained Agent Plugin 1.0 directory. The client-native files provide the same skills and MCP connection. Configure the upstream Gotify URL and tokens in the existing ~/.gotify/.env (or your environment); do not put credentials in the manifest. MCP runs via `rgotify mcp` on PATH. Build the native binary for macOS; Linux/Windows users may use the npm launcher if supported. This plugin ships no hooks. No automatic install or configuration mutation occurs.

Generated from plugins/gotify/skills by python3 scripts/generate-native-plugins.py.
