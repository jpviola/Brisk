#!/usr/bin/env bash
# Sets up a Linux build of Brisk inside WSL Ubuntu 22.04 (run once, as the build user).
# Usage: bash setup-wsl.sh <path of the Windows checkout, as /mnt/c/...> [branch]
set -euo pipefail
SRC=${1:?usage: setup-wsl.sh /mnt/c/path/to/Brisk [branch]}
BRANCH=${2:-}
CEF_TAG="cef-v158.1.1+158.0.7"
NODE_VERSION="20.18.1"

# Build tools, CEF's runtime libraries, a virtual display for headless runs, and the fonts
# PDF text uses (brisk-pdf edit.rs: Noto, DejaVu).
sudo apt-get update -q
sudo DEBIAN_FRONTEND=noninteractive apt-get install -yq \
  build-essential pkg-config cmake ninja-build git curl rsync ca-certificates \
  libgtk-3-dev libnss3 libxss1 libasound2 libdbus-1-dev xvfb dbus-x11 \
  fonts-noto-core fonts-wqy-microhei fonts-dejavu-core

# Node 20 (Ubuntu 22.04's own is too old for Vite): the official build, in ~/.local/node.
if ! "$HOME/.local/node/bin/node" --version 2>/dev/null | grep -q '^v2'; then
  mkdir -p "$HOME/.local/node"
  curl -fsSL "https://nodejs.org/dist/v$NODE_VERSION/node-v$NODE_VERSION-linux-x64.tar.xz" \
    | tar -xJ -C "$HOME/.local/node" --strip-components=1
fi

# Rust stable.
if [ ! -x "$HOME/.cargo/bin/cargo" ]; then
  curl -fsSL https://sh.rustup.rs | sh -s -- -y --profile minimal --component clippy
fi
# shellcheck disable=SC1091
. "$HOME/.cargo/env"

# The repository, built in the Linux file system (building on /mnt/c is slow).
if [ ! -d "$HOME/brisk/.git" ]; then
  git clone "$SRC" "$HOME/brisk"
fi
if [ -n "$BRANCH" ]; then
  git -C "$HOME/brisk" fetch -q origin "$BRANCH"
  git -C "$HOME/brisk" checkout -q -B "$BRANCH" FETCH_HEAD
fi

# CEF for linux64, exported by the cef-rs tools at the tag Windows uses.
if [ ! -f "$HOME/.local/share/cef/libcef.so" ]; then
  [ -d "$HOME/cef-rs" ] || git clone -q --depth 1 --branch "$CEF_TAG" https://github.com/tauri-apps/cef-rs.git "$HOME/cef-rs"
  (cd "$HOME/cef-rs" && cargo run -q -p export-cef-dir -- --force "$HOME/.local/share/cef")
fi

# PDFium (the same pdfium-binaries release as Windows: chromium/8218).
if [ ! -f "$HOME/.local/share/pdfium/lib/libpdfium.so" ]; then
  mkdir -p "$HOME/.local/share/pdfium"
  curl -fsSL https://github.com/bblanchon/pdfium-binaries/releases/download/chromium/8218/pdfium-linux-x64.tgz \
    | tar -xz -C "$HOME/.local/share/pdfium"
fi

. "$HOME/brisk/scripts/linux/dev-env.sh"
cargo --version
node --version
