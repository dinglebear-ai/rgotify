#!/usr/bin/env bash
# Called only after exact-candidate scanning and smoke testing succeed.
set -euo pipefail
: "${IMAGE:?}" "${TAG:?}" "${VERSION:?}" "${DIGEST:?}" "${SOURCE_SHA:?}" "${GITHUB_REPOSITORY:?}"
[[ "$IMAGE" == ghcr.io/dinglebear-ai/rgotify ]]
[[ "$GITHUB_REPOSITORY" == dinglebear-ai/rgotify ]]
[[ "$DIGEST" =~ ^sha256:[a-f0-9]{64}$ ]]
[[ "$SOURCE_SHA" =~ ^[a-f0-9]{40}$ ]]
[[ "$TAG" =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]]
[[ "$VERSION" == "${TAG#v}" ]]
error_file="$(mktemp)"
trap 'rm -f "$error_file"' EXIT

# Refuse to publish a source whose release tag changed during the build.
tags="$(git -C source ls-remote --tags origin "refs/tags/$TAG" "refs/tags/$TAG^{}")"
current="$(awk -v tag="refs/tags/$TAG^{}" '$2 == tag {print $1}' <<< "$tags")"
if [[ -z "$current" ]]; then
  current="$(awk -v tag="refs/tags/$TAG" '$2 == tag {print $1}' <<< "$tags")"
fi
[[ "$current" == "$SOURCE_SHA" ]] || { echo "::error::Release source tag changed"; exit 1; }
release="$(gh release view "$TAG" --repo "$GITHUB_REPOSITORY" --json tagName,isDraft,isPrerelease)"
jq -e --arg tag "$TAG" '.tagName == $tag and .isDraft == false' <<< "$release" >/dev/null

# Return 0 for an existing matching digest, 1 only for a confirmed absent
# manifest. All other results fail closed, before changing either alias.
check_immutable() {
  local target="$IMAGE:$1" existing
  if existing="$(docker buildx imagetools inspect "$target" --format '{{.Manifest.Digest}}' 2>"$error_file")"; then
    [[ "$existing" == "$DIGEST" ]] || {
      echo "::error::Refusing to replace existing immutable version: $target"
      exit 1
    }
    return 0
  fi
  if grep -Eiq 'manifest unknown|: not found|404 Not Found' "$error_file"; then
    return 1
  fi
  echo "::error::Cannot establish whether $target already exists"
  exit 1
}

# Check both aliases before creating either one. Recheck immediately before
# promotion too, so an externally created version is never knowingly replaced.
for tag in "$TAG" "$VERSION"; do
  if check_immutable "$tag"; then :; fi
done
for tag in "$TAG" "$VERSION"; do
  if ! check_immutable "$tag"; then
    docker buildx imagetools create --prefer-index=false --tag "$IMAGE:$tag" "$IMAGE@$DIGEST"
  fi
  [[ "$(docker buildx imagetools inspect "$IMAGE:$tag" --format '{{.Manifest.Digest}}')" == "$DIGEST" ]]
done

# Only GitHub's current stable release may advance latest. An old or prerelease
# recovery never rolls the moving tag backwards.
if jq -e '.isPrerelease == false' <<< "$release" >/dev/null; then
  latest="$(gh release view --repo "$GITHUB_REPOSITORY" --json tagName --jq .tagName)"
  if [[ "$latest" == "$TAG" ]]; then
    docker buildx imagetools create --prefer-index=false --tag "$IMAGE:latest" "$IMAGE@$DIGEST"
    [[ "$(docker buildx imagetools inspect "$IMAGE:latest" --format '{{.Manifest.Digest}}')" == "$DIGEST" ]]
  fi
fi
echo "Published $IMAGE:$VERSION at $DIGEST (source $SOURCE_SHA)" >> "${GITHUB_STEP_SUMMARY:?}"
