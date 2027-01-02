# Gotify for Claude Code

This plugin lets Claude Code send notifications and manage your Gotify server.

1. Install the `rgotify` command and make sure it is on your `PATH`. It runs on Linux x64, Windows x64 and Macs with Apple Silicon. The plugin starts it with `rgotify mcp`.
2. Put your Gotify address and tokens in `~/.gotify/.env`, or set them as environment variables. Never put them in the plugin's own files.

The plugin has no hooks. It installs nothing and changes none of your settings by itself.

This folder is a complete Agent Plugin 1.0 package. It is generated from `plugins/gotify/skills` by `python3 scripts/generate-native-plugins.py`, so change the source and run that again.
