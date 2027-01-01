#!/bin/sh
# Run directly as the image's unprivileged user. Mounted files must already be
# owned/writable by that user; never recursively change host file permissions.
set -eu

case "${1:-}" in
  --version|-V|--help|-h|help) exec /usr/local/bin/rgotify "$@" ;;
esac

# Preserve the existing container contract: runtime credentials arrive from
# environment/Compose, not the image or logs.
if [ -z "${GOTIFY_URL:-}" ] || [ -z "${GOTIFY_CLIENT_TOKEN:-}" ]; then
    echo "FATAL: GOTIFY_URL and GOTIFY_CLIENT_TOKEN must be set at runtime" >&2
    exit 1
fi
if [ ! -w /data ] || ! mkdir -p /data/logs; then
    echo "FATAL: /data must be writable by the container's UID 1000/GID 1000" >&2
    exit 1
fi

exec /usr/local/bin/rgotify "$@"
