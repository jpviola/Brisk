#!/bin/bash
# Publishes the signed apt repository that scripts/release-linux.sh made (the owner's step).
# Usage (from the repo root, with rclone set up as in packaging/apt/README.md):
#   scripts/publish-linux.sh DEST [--repo-dir DIR]
#     DEST      where the repository goes, as rclone names it: r2:brisk-apt
#     DIR       the repository to publish (default: build/apt-repo)
# It uploads the package first and the signed index last, so apt never finds an index whose
# package isn't there yet. It never deletes anything, and never replaces a published package.
set -euo pipefail
usage="usage: scripts/publish-linux.sh DEST [--repo-dir DIR]"
DEST="" DIR="build/apt-repo"
while [ $# -gt 0 ]; do
  case "$1" in
    --repo-dir) DIR=${2:?$usage}; shift 2 ;;
    -*) echo "$usage"; exit 1 ;;
    *) DEST=${1%/}; shift ;;
  esac
done
[ -n "$DEST" ] || { echo "$usage"; exit 1; }
command -v rclone > /dev/null || { echo "rclone isn't installed (see packaging/apt/README.md)."; exit 1; }
cd "$DIR"

# Schools' computers will refuse an index their keyring doesn't verify: check it here first.
if ! gpgv --keyring ./brisk-archive-keyring.gpg dists/stable/InRelease > /dev/null 2>&1; then
  echo "$DIR: InRelease isn't signed by the key in brisk-archive-keyring.gpg. Nothing was published."
  exit 1
fi

# Cloudflare keeps .gz files in its cache by default; an old Packages.gz next to a new
# InRelease makes apt refuse the update. no-cache makes it ask the bucket every time.
FRESH=(--checksum --header-upload "Cache-Control: no-cache")
rclone copy --checksum --immutable pool "$DEST/pool"
rclone copyto "${FRESH[@]}" brisk-archive-keyring.gpg "$DEST/brisk-archive-keyring.gpg"
rclone copy "${FRESH[@]}" dists/stable/main "$DEST/dists/stable/main"
rclone copy "${FRESH[@]}" dists/stable "$DEST/dists/stable"
echo "Published $DIR to $DEST."
