#!/usr/bin/env bash
# Smoke only a supplied image on an isolated network and ephemeral data mount.
set -euo pipefail
image="${1:?usage: smoke-container.sh IMAGE VERSION}"
version="${2:?usage: smoke-container.sh IMAGE VERSION}"
container="rgotify-smoke-$$-$RANDOM"
trap 'docker rm -f "$container" "$container-missing" "$container-health-missing" >/dev/null 2>&1 || true' EXIT

[[ "$(docker image inspect "$image" --format '{{.Config.User}}')" == "1000:1000" ]]
# Refuse image defaults that accidentally bake in credentials. Only inspect
# the provided fixture/release image, never an installed service.
docker image inspect "$image" --format '{{json .Config.Env}}' |
  python3 -c 'import json,sys; forbidden={"GOTIFY_CLIENT_TOKEN","GOTIFY_APP_TOKEN","GOTIFY_MCP_TOKEN","GOTIFY_MCP_GOOGLE_CLIENT_SECRET","GOTIFY_MCP_TOKEN_ENCRYPTION_KEY"}; assert not any(entry.split("=",1)[0] in forbidden for entry in json.load(sys.stdin))'
[[ "$(docker run --rm --network none "$image" --version)" == "gotify-mcp $version" ]]
# Missing runtime credentials must fail rather than silently start.
set +e
timeout 10s docker run --rm --name "$container-missing" --network none "$image" serve mcp >/dev/null 2>&1
missing_rc=$?
set -e
if [[ "$missing_rc" != 1 ]]; then
  echo "Container did not fail cleanly with missing runtime credentials (exit $missing_rc)" >&2
  exit 1
fi
# A health probe without the local server must fail closed.
set +e
timeout 10s docker run --rm --name "$container-health-missing" --network none "$image" --container-health >/dev/null 2>&1
health_rc=$?
set -e
if [[ "$health_rc" != 1 ]]; then
  echo "Health probe returned unexpected exit $health_rc with no local server" >&2
  exit 1
fi
# Test both default IPv4 and an explicit IPv6-only listener. Never publish
# ports or connect to a real upstream service during either fixture.
for host in 0.0.0.0 '[::1]'; do
  network_options=(--network none)
  if [[ "$host" == '[::1]' ]]; then
    # The none driver may disable IPv6 loopback. Enable only lo inside
    # this fixture's private network namespace, without any extra interfaces.
    network_options+=(--sysctl net.ipv6.conf.lo.disable_ipv6=0)
  fi
  docker run -d --name "$container" "${network_options[@]}" --read-only \
    --tmpfs /data:rw,uid=1000,gid=1000,mode=0700 \
    --cap-drop ALL --security-opt no-new-privileges \
    -e GOTIFY_URL=http://127.0.0.1:9 \
    -e GOTIFY_CLIENT_TOKEN=container-fixture-token \
    -e GOTIFY_MCP_TOKEN=container-fixture-mcp-token \
    -e "GOTIFY_MCP_HOST=$host" \
    "$image" serve mcp >/dev/null

  [[ "$(docker inspect "$container" --format '{{.Config.User}}')" == "1000:1000" ]]
  [[ "$(docker inspect "$container" --format '{{.HostConfig.NetworkMode}}')" == "none" ]]
  healthy=false
  for _ in {1..30}; do
    if docker exec "$container" /usr/local/bin/rgotify-container --container-health 2>/dev/null; then
      healthy=true
      break
    fi
    sleep 1
  done
  if [[ "$healthy" != true ]]; then
    echo "Isolated container never became healthy on $host" >&2
    exit 1
  fi
  docker stop --time 5 "$container" >/dev/null
  [[ "$(docker inspect "$container" --format '{{.State.ExitCode}}')" == "0" ]]
  docker rm "$container" >/dev/null
  echo "Verified UID 1000, local liveness ($host) and graceful shutdown: $version"
done
