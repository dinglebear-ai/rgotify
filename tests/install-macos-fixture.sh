#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
fixture="$(mktemp -d)"
trap 'rm -rf "$fixture"' EXIT
mkdir -p "$fixture/mock" "$fixture/assets" "$fixture/binary"
printf '#!/bin/sh\necho fixture\n' > "$fixture/binary/rgotify"
chmod +x "$fixture/binary/rgotify"
tar -C "$fixture/binary" -czf "$fixture/assets/rgotify-macos-arm64.tar.gz" rgotify
(cd "$fixture/assets" && shasum -a 256 rgotify-macos-arm64.tar.gz > rgotify-macos-arm64.tar.gz.sha256)
cat > "$fixture/mock/uname" <<'SH'
#!/bin/sh
case "$1" in -s) echo Darwin;; -m) echo arm64;; *) exit 1;; esac
SH
cat > "$fixture/mock/curl" <<'SH'
#!/bin/sh
set -eu
test "$1" = -fsSL
src="${2##*/}"
test "$3" = -o
cp "$FIXTURE_ASSETS/$src" "$4"
SH
chmod +x "$fixture/mock/uname" "$fixture/mock/curl"
export FIXTURE_ASSETS="$fixture/assets" PATH="$fixture/mock:$PATH" INSTALL_DIR="$fixture/install" GOTIFY_RMCP_VERSION=vfixture
bash "$root/scripts/install.sh"
test "$("$fixture/install/rgotify")" = fixture
printf 'bad\n' > "$fixture/assets/rgotify-macos-arm64.tar.gz.sha256"
export INSTALL_DIR="$fixture/invalid"
if bash "$root/scripts/install.sh"; then
  echo "checksum regression" >&2
  exit 1
fi
test ! -e "$fixture/invalid/rgotify"
