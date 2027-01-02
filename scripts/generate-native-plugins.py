#!/usr/bin/env python3
"""Generate self-contained Claude and Codex Agent Plugin packs from the shared skill."""
from pathlib import Path
import json
import shutil

base = Path(__file__).resolve().parent.parent
root = base / "plugins" / "gotify"
description = "Gotify notification history, delivery and application/client management through typed MCP tools."
shared = {
    "$schema": "https://agent-plugins.org/schemas/1.0.0/plugin.schema.json",
    "name": "gotify",
    "description": description,
    "author": {"name": "dinglebear-ai"},
    "repository": "https://github.com/dinglebear-ai/rgotify",
    "license": "AGPL-3.0-only",
}
native_mcp = {"mcpServers": {"gotify": {
    "type": "stdio", "command": "rgotify", "args": ["mcp"]
}}}
portable_mcp = {"$schema": "https://agent-plugins.org/schemas/1.0.0/mcp.schema.json", **native_mcp}


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2) + "\n")


def native_manifest(platform):
    result = {key: value for key, value in shared.items() if key != "$schema"}
    result["skills"] = "./skills"
    result["mcpServers"] = "./.mcp.json"
    if platform == "claude":
        result["$schema"] = "https://json.schemastore.org/claude-code-plugin-manifest.json"
    return result


# Retain the historical mixed root entry point with corrected config.
write_json(root / ".mcp.json", native_mcp)
write_json(root / ".claude-plugin/plugin.json", native_manifest("claude"))
write_json(root / ".codex-plugin/plugin.json", native_manifest("codex"))

for platform, hidden in (("claude", ".claude"), ("codex", ".agents")):
    pack = root / platform
    write_json(pack / "plugin.json", shared)
    write_json(pack / "mcp.json", portable_mcp)
    write_json(pack / ".mcp.json", native_mcp)
    write_json(pack / f".{platform}-plugin/plugin.json", native_manifest(platform))
    for dest in (pack / "skills/gotify", pack / hidden / "skills/gotify"):
        dest.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(root / "skills/gotify/SKILL.md", dest / "SKILL.md")
    shutil.copyfile(base / "LICENSE", pack / "LICENSE")
    app = {"claude": "Claude Code", "codex": "Codex"}[platform]
    (pack / "README.md").write_text(
        f"# Gotify for {app}\n\n"
        f"This plugin lets {app} send notifications and manage your Gotify server.\n\n"
        "1. Install the `rgotify` command and make sure it is on your `PATH`. It runs on Linux x64, "
        "Windows x64 and Macs with Apple Silicon. The plugin starts it with `rgotify mcp`.\n"
        "2. Put your Gotify address and tokens in `~/.gotify/.env`, or set them as environment "
        "variables. Never put them in the plugin's own files.\n\n"
        "The plugin has no hooks. It installs nothing and changes none of your settings by itself.\n\n"
        "This folder is a complete Agent Plugin 1.0 package. It is generated from "
        "`plugins/gotify/skills` by `python3 scripts/generate-native-plugins.py`, so change the "
        "source and run that again.\n"
    )
