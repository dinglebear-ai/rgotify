#!/usr/bin/env bash
# Validate plugin manifests, MCP config, and skills for this repo.
set -euo pipefail

plugin_root="${PLUGIN_ROOT:-}"
if [[ -z "${plugin_root}" ]]; then
  plugin_root="$(find plugins -mindepth 1 -maxdepth 1 -type d | sort | head -1)"
fi

[[ -n "${plugin_root}" ]] || { echo "MISSING: plugin root"; exit 1; }
[[ -d "${plugin_root}" ]] || { echo "MISSING: ${plugin_root}"; exit 1; }
command -v jq >/dev/null 2>&1 || { echo "MISSING: jq"; exit 1; }

claude_manifest="${plugin_root}/.claude-plugin/plugin.json"
codex_manifest="${plugin_root}/.codex-plugin/plugin.json"
mcp_json="${plugin_root}/.mcp.json"
skills_dir="${plugin_root}/skills"

for file in "${claude_manifest}" "${codex_manifest}" "${mcp_json}"; do
  [[ -f "${file}" ]] || { echo "MISSING: ${file}"; exit 1; }
  jq empty "${file}"
done

for file in "${claude_manifest}" "${codex_manifest}"; do
  [[ "$(jq -er 'has("version")' "${file}")" == "false" ]] || {
    echo "FORBIDDEN: ${file} contains version"
    exit 1
  }
done

jq -er '.mcpServers | type == "object" and length > 0' "${mcp_json}" >/dev/null
jq -er '.mcpServers.gotify.command == "npx" and .mcpServers.gotify.args == ["-y", "@dinglebear/rgotify", "mcp"]' "${mcp_json}" >/dev/null

# The plugin ships no Claude Code hooks: setup is run manually via `rgotify setup`.
if [[ -e "${plugin_root}/hooks" ]]; then
  echo "FORBIDDEN: ${plugin_root}/hooks (plugin hooks were removed)"
  exit 1
fi
[[ "$(jq -er 'has("hooks")' "${claude_manifest}")" == "false" ]] || {
  echo "FORBIDDEN: ${claude_manifest} contains hooks"
  exit 1
}

[[ -d "${skills_dir}" ]] || { echo "MISSING: ${skills_dir}"; exit 1; }
skill_count=0
while IFS= read -r skill_file; do
  skill_count=$((skill_count + 1))
  grep -q '^name:' "${skill_file}" || { echo "MISSING name: ${skill_file}"; exit 1; }
  grep -q '^description:' "${skill_file}" || { echo "MISSING description: ${skill_file}"; exit 1; }
done < <(find "${skills_dir}" -mindepth 2 -maxdepth 2 -name SKILL.md | sort)
(( skill_count > 0 )) || { echo "MISSING: ${skills_dir}/*/SKILL.md"; exit 1; }

echo "OK"

# Verify both self-contained Agent Plugin distributions and native skill paths.
for platform in claude codex; do
  pack="$plugin_root/$platform"
  [[ "$platform" == claude ]] && hidden=.claude || hidden=.agents
  for manifest in "$pack/plugin.json" "$pack/.$platform-plugin/plugin.json"; do
    jq -e '.name == "gotify" and .license == "AGPL-3.0-only" and (has("hooks")|not) and (has("userConfig")|not) and (has("version")|not)' "$manifest" >/dev/null
  done
  for mcp in "$pack/mcp.json" "$pack/.mcp.json"; do
    jq -e '.mcpServers.gotify == {"type":"stdio","command":"npx","args":["-y","@dinglebear/rgotify","mcp"]}' "$mcp" >/dev/null
  done
  cmp "$plugin_root/skills/gotify/SKILL.md" "$pack/skills/gotify/SKILL.md"
  cmp "$plugin_root/skills/gotify/SKILL.md" "$pack/$hidden/skills/gotify/SKILL.md"
  [[ ! -e "$pack/hooks" ]]
done
