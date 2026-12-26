#!/usr/bin/env bash
# The Linux build environment: Rust, Node, CEF and PDFium. Usage: . scripts/linux/dev-env.sh
# (set up once by scripts/linux/setup-wsl.sh).
# shellcheck disable=SC1091
[ -f "$HOME/.cargo/env" ] && . "$HOME/.cargo/env"
export PATH="$HOME/.local/node/bin:$PATH"
export CEF_PATH="$HOME/.local/share/cef"
export LD_LIBRARY_PATH="$CEF_PATH${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
# The prebuilt PDFium (no V8, no XFA) used by brisk-pdf in debug builds and tests.
export PDFIUM_DYNAMIC_LIB_PATH="$HOME/.local/share/pdfium/lib/libpdfium.so"
# .cargo/config.toml names a Windows build folder (C:/brisk-build/target): build here instead.
export CARGO_TARGET_DIR="$HOME/brisk-target"
