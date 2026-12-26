#!/bin/bash
# Adds a Brisk release to the signed apt repository (the gh-pages branch, served by GitHub
# Pages at https://jpviola.github.io/Brisk).
# Usage (from the repo root, on Ubuntu 22.04 with the Linux build set up):
#   scripts/release-linux.sh VERSION --key KEY [--repo-dir DIR] [--deb FILE] [--test]
#     KEY       the signing key's id or fingerprint; gpg must hold its secret key
#     DIR       the checkout of the gh-pages branch (default: build/apt-repo)
#     --deb     publish this already-built package instead of building it
#     --test    build a test package (scripts/package-deb.sh --test); never publish one
# It never pushes. Publishing is the owner's step: cd DIR && git add -A && git commit && git push
set -euo pipefail
usage="usage: scripts/release-linux.sh VERSION --key KEY [--repo-dir DIR] [--deb FILE] [--test]"
VERSION="" KEY="" DIR="build/apt-repo" DEB="" TEST=""
while [ $# -gt 0 ]; do
  case "$1" in
    --key) KEY=${2:-}; shift 2 ;;
    --repo-dir) DIR=${2:?$usage}; shift 2 ;;
    --deb) DEB=${2:?$usage}; shift 2 ;;
    --test) TEST=--test; shift ;;
    -*) echo "$usage"; exit 1 ;;
    *) VERSION=$1; shift ;;
  esac
done
[ -n "$VERSION" ] || { echo "$usage"; exit 1; }
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "VERSION must look like 1.2.3, not $VERSION"; exit 1; }
if [ -z "$KEY" ]; then
  echo "No signing key: pass --key with the archive key's id. Nothing was published."
  exit 1
fi
if ! gpg --batch --list-secret-keys "$KEY" > /dev/null 2>&1; then
  echo "gpg doesn't hold the secret key $KEY, so the repository can't be signed. Nothing was published."
  exit 1
fi
ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"

if [ -z "$DEB" ]; then
  bash scripts/package-deb.sh $TEST "$VERSION"
  DEB="build/deb/brisk_${VERSION}_amd64.deb"
fi
[ -f "$DEB" ] || { echo "No package at $DEB"; exit 1; }
got=$(dpkg-deb -f "$DEB" Version)
[ "$got" = "$VERSION" ] || { echo "$DEB is version $got, not $VERSION"; exit 1; }

mkdir -p "$DIR"
DIR=$(cd "$DIR" && pwd)
install -D -m 0644 "$DEB" "$DIR/pool/main/b/brisk/brisk_${VERSION}_amd64.deb"
# GitHub refuses a pushed file over 100 MB, and the Brisk package is bigger: a gh-pages
# repository needs the package hosted where large files are allowed (packaging/apt/README.md).
LARGE=$(find "$DIR/pool" -type f -size +100M -printf '%f (%s bytes)\n')
if [ -n "$LARGE" ]; then
  echo "WARNING: over GitHub's 100 MB file limit; a push to gh-pages will be refused:" >&2
  echo "$LARGE" | sed 's/^/  /' >&2
fi

cd "$DIR"
BIN=dists/stable/main/binary-amd64
mkdir -p "$BIN"
apt-ftparchive packages pool > "$BIN/Packages"
gzip -9nkf "$BIN/Packages"
# apt-ftparchive release lists every file under dists/stable, so Release is written aside first.
apt-ftparchive \
  -o APT::FTPArchive::Release::Origin=Brisk \
  -o APT::FTPArchive::Release::Label=Brisk \
  -o APT::FTPArchive::Release::Suite=stable \
  -o APT::FTPArchive::Release::Codename=stable \
  -o APT::FTPArchive::Release::Architectures=amd64 \
  -o APT::FTPArchive::Release::Components=main \
  -o "APT::FTPArchive::Release::Description=Brisk, a web browser for families and schools" \
  release dists/stable > "$DIR/Release.new"
rm -f dists/stable/Release dists/stable/InRelease dists/stable/Release.gpg
mv "$DIR/Release.new" dists/stable/Release
gpg --batch --yes --local-user "$KEY" --clearsign -o dists/stable/InRelease dists/stable/Release
gpg --batch --yes --local-user "$KEY" --armor --detach-sign -o dists/stable/Release.gpg dists/stable/Release
gpg --batch --yes --export "$KEY" > brisk-archive-keyring.gpg
# GitHub Pages serves the files as they are (no Jekyll).
touch .nojekyll

echo "Brisk $VERSION is in the repository at $DIR, signed with $KEY."
echo "To publish it (the owner's step): cd \"$DIR\" && git add -A && git commit -m \"Brisk $VERSION\" && git push"
