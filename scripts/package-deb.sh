#!/bin/bash
# Builds the Brisk Debian package, build/deb/brisk_<VERSION>_amd64.deb.
# Usage (from the repo root, on Ubuntu 22.04 after scripts/linux/setup-wsl.sh):
#   scripts/package-deb.sh VERSION          a release: the lists and the Spanish must be approved
#   scripts/package-deb.sh --test VERSION   a test package for scripts/test-deb.sh; never release it
# VERSION looks like 1.2.3.
set -euo pipefail
TEST=0
if [ "${1:-}" = "--test" ]; then TEST=1; shift; fi
VERSION=${1:?usage: scripts/package-deb.sh [--test] VERSION}
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || { echo "VERSION must look like 1.2.3, not $VERSION"; exit 1; }
ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
. scripts/linux/dev-env.sh
step() { echo "== $*"; }

# The same gates as the Windows bundle (scripts/bundle.ps1).
if [ $TEST -eq 0 ]; then
  for list in ratings blocked-sites; do
    if ! grep -Eq '^# status: approved [0-9]{4}-[0-9]{2}-[0-9]{2}[[:space:]]*$' "data/$list.txt"; then
      echo "data/$list.txt is not approved: the owner must review it and set the line \"# status: approved YYYY-MM-DD\" before a release package."
      exit 1
    fi
  done
  python3 -I scripts/l10n_review.py --check || { echo "A release package ships only Spanish the owner has reviewed."; exit 1; }
  step "language status"
  python3 -I scripts/l10n_review.py --write-status
  export BRISK_RELEASE=1 VITE_BRISK_RELEASE=1
else
  echo "TEST PACKAGE: not for release (lists and languages unchecked, drafts shown)."
fi

step "interface"
(cd ui && npm ci --no-audit --no-fund && npm run build)
step "brisk"
cargo build --release -p brisk
REL="$CARGO_TARGET_DIR/release"

NAME="brisk_${VERSION}_amd64"
STAGE="build/deb/$NAME"
OPT="$STAGE/opt/brisk"
step "stage $STAGE"
rm -rf "$STAGE" "build/deb/$NAME.deb"
install -d -m 0755 "$STAGE/DEBIAN" "$OPT" "$STAGE/usr/bin" "$STAGE/etc/brisk"

# The app and the CEF runtime (from CEF's distribution), next to each other in /opt/brisk.
install -m 0755 "$REL/brisk" "$OPT/brisk"
for f in libcef.so libvk_swiftshader.so libvulkan.so.1; do
  install -m 0644 "$CEF_PATH/$f" "$OPT/$f"
done
for f in icudtl.dat resources.pak chrome_100_percent.pak chrome_200_percent.pak \
         v8_context_snapshot.bin vk_swiftshader_icd.json CREDITS.html; do
  install -m 0644 "$CEF_PATH/$f" "$OPT/$f"
done
install -d -m 0755 "$OPT/locales"
install -m 0644 "$CEF_PATH"/locales/*.pak "$OPT/locales/"
# The setuid sandbox helper; postinst sets root:root 4755 again on the installed file.
install -m 4755 "$CEF_PATH/chrome-sandbox" "$OPT/chrome-sandbox"
install -m 0644 "$PDFIUM_DYNAMIC_LIB_PATH" "$OPT/libpdfium.so"
# The blocklist snapshot (GPL-3.0) ships unmodified as a separate data file.
install -m 0644 crates/brisk/assets/blocklist-snapshot.txt crates/brisk/assets/blocklist-NOTICE.txt "$OPT/"
step "notices"
python3 scripts/notices.py --target x86_64-unknown-linux-gnu \
  --pdfium "$(dirname "$(dirname "$PDFIUM_DYNAMIC_LIB_PATH")")" --out "$OPT/THIRD-PARTY-NOTICES.txt"
# Debug symbols stay out of the package (CEF's libcef.so carries 1.3 GB of them).
strip --strip-unneeded "$OPT/brisk" "$OPT/chrome-sandbox" "$OPT/libcef.so" "$OPT/libpdfium.so" \
  "$OPT/libvk_swiftshader.so" "$OPT/libvulkan.so.1"
chmod 4755 "$OPT/chrome-sandbox"

ln -s /opt/brisk/brisk "$STAGE/usr/bin/brisk"
install -D -m 0644 packaging/deb/brisk.desktop "$STAGE/usr/share/applications/brisk.desktop"
ICONS=$(mktemp -d)
python3 scripts/make-icons.py --out "$ICONS" --sizes 16,32,48,64,128,256,512 > /dev/null
for s in 16 32 48 64 128 256 512; do
  install -D -m 0644 "$ICONS/brisk-$s.png" "$STAGE/usr/share/icons/hicolor/${s}x${s}/apps/brisk.png"
done
rm -rf "$ICONS"
install -D -m 0644 packaging/deb/apparmor-brisk "$STAGE/etc/apparmor.d/brisk"
install -D -m 0644 packaging/deb/lintian-overrides "$STAGE/usr/share/lintian/overrides/brisk"

DOC="$STAGE/usr/share/doc/brisk"
install -D -m 0644 packaging/deb/copyright "$DOC/copyright"
{
  echo "brisk ($VERSION) stable; urgency=medium"
  echo
  echo "  * Brisk $VERSION for Linux. See https://github.com/jpviola/Brisk/releases"
  echo
  echo " -- jpviola <jpviola@users.noreply.github.com>  $(date -R ${SOURCE_DATE_EPOCH:+-d @$SOURCE_DATE_EPOCH})"
} | gzip -9n > "$DOC/changelog.gz"
chmod 0644 "$DOC/changelog.gz"
install -d -m 0755 "$DOC/school-guide"
install -m 0644 docs/school-guide/*.md "$DOC/school-guide/"

step "control"
install -m 0755 packaging/deb/postinst packaging/deb/prerm packaging/deb/postrm "$STAGE/DEBIAN/"
echo /etc/apparmor.d/brisk > "$STAGE/DEBIAN/conffiles"
chmod 0644 "$STAGE/DEBIAN/conffiles"
# Depends: the system libraries the binaries link to, as dpkg-shlibdeps finds them.
SHL=$(mktemp -d)
mkdir "$SHL/debian"
printf 'Source: brisk\n\nPackage: brisk\nArchitecture: amd64\n' > "$SHL/debian/control"
DEPENDS=$(cd "$SHL" && dpkg-shlibdeps -O -l"$ROOT/$OPT" \
  -e"$ROOT/$OPT/brisk" -e"$ROOT/$OPT/libcef.so" -e"$ROOT/$OPT/libpdfium.so" \
  -e"$ROOT/$OPT/libvk_swiftshader.so" -e"$ROOT/$OPT/libvulkan.so.1" 2> "$SHL/err" \
  | sed -n 's/^shlibs:Depends=//p') || { cat "$SHL/err"; exit 1; }
rm -rf "$SHL"
[ -n "$DEPENDS" ] || { echo "dpkg-shlibdeps found no dependencies"; exit 1; }
SIZE=$(du -sk --exclude=DEBIAN "$STAGE" | cut -f1)
sed -e "s#@VERSION@#$VERSION#" -e "s#@INSTALLED_SIZE@#$SIZE#" -e "s#@DEPENDS@#$DEPENDS#" \
  packaging/deb/control.in > "$STAGE/DEBIAN/control"
chmod 0644 "$STAGE/DEBIAN/control"
find "$STAGE" -type d -exec chmod 0755 {} +

step "build/deb/$NAME.deb"
dpkg-deb --root-owner-group -Zxz --build "$STAGE" "build/deb/$NAME.deb"
ls -la "build/deb/$NAME.deb"
sha256sum "build/deb/$NAME.deb"
