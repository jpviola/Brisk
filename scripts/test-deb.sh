#!/bin/bash
# Installs the Brisk .deb in a clean Docker image and checks it.
# Usage (from the repo root, inside Linux with a working `docker`):
#   scripts/test-deb.sh IMAGE [DEB]      e.g. scripts/test-deb.sh ubuntu:22.04
# IMAGE is ubuntu:22.04, ubuntu:24.04 or debian:12. DEB defaults to the newest
# build/deb/brisk_*_amd64.deb. Exits 0 only if every check passes.
set -euo pipefail
IMAGE=${1:?usage: scripts/test-deb.sh IMAGE [DEB]}
ROOT=$(cd "$(dirname "$0")/.." && pwd)
DEB=${2:-$(ls -t "$ROOT"/build/deb/brisk_*_amd64.deb 2>/dev/null | head -1 || true)}
if [ -z "$DEB" ] || [ ! -f "$DEB" ]; then
  echo "FAIL: no package (run scripts/package-deb.sh VERSION first)"
  exit 1
fi
DEB=$(cd "$(dirname "$DEB")" && pwd)/$(basename "$DEB")
echo "== $IMAGE: $(basename "$DEB")"

# CONTAINER-ONLY RELAXATION: Docker's default seccomp profile and capability set block the
# namespaces Chromium's sandbox uses, so the test container gets SYS_ADMIN and no seccomp
# filter. That lets Brisk's own sandbox run inside the container. Brisk itself never
# disables its sandbox, and nothing here passes --no-sandbox.
docker run --rm -i --cap-add SYS_ADMIN --security-opt seccomp=unconfined \
  -v "$(dirname "$DEB"):/pkg:ro" -e DEB="/pkg/$(basename "$DEB")" \
  "$IMAGE" bash -s <<'CHECKS'
set -u
FAILS=0
ok() { echo "ok: $*"; }
bad() { echo "FAIL: $*"; FAILS=$((FAILS + 1)); }
export DEBIAN_FRONTEND=noninteractive

# Minimal Docker images skip /usr/share/doc on install; a real system keeps it.
rm -f /etc/dpkg/dpkg.cfg.d/excludes
apt-get update -qq > /tmp/apt.log 2>&1
cp "$DEB" /tmp/brisk.deb
# AppArmor first, as on a real desktop, so the package sees which AppArmor it gets.
apt-get install -y -qq apparmor >> /tmp/apt.log 2>&1 || { tail -25 /tmp/apt.log; echo "FAIL: apparmor doesn't install"; exit 1; }
if ! apt-get install -y -qq /tmp/brisk.deb xvfb xauth expect python3 >> /tmp/apt.log 2>&1; then
  tail -25 /tmp/apt.log
  echo "FAIL: the package doesn't install"
  exit 1
fi
ok "installed"

# 1. Every file is where the package says.
missing=0
for f in /opt/brisk/brisk /opt/brisk/libcef.so /opt/brisk/chrome-sandbox /opt/brisk/libpdfium.so \
         /opt/brisk/icudtl.dat /opt/brisk/resources.pak /opt/brisk/v8_context_snapshot.bin \
         /opt/brisk/locales/en-US.pak /opt/brisk/CREDITS.html /opt/brisk/THIRD-PARTY-NOTICES.txt \
         /opt/brisk/blocklist-snapshot.txt /opt/brisk/blocklist-NOTICE.txt \
         /usr/share/applications/brisk.desktop /usr/share/brisk/apparmor/brisk \
         /usr/share/doc/brisk/copyright /usr/share/doc/brisk/changelog.gz; do
  [ -e "$f" ] || { bad "missing $f"; missing=1; }
done
for s in 16 32 48 64 128 256 512; do
  [ -f "/usr/share/icons/hicolor/${s}x${s}/apps/brisk.png" ] || { bad "missing ${s}px icon"; missing=1; }
done
[ "$(readlink -f /usr/bin/brisk)" = /opt/brisk/brisk ] || { bad "/usr/bin/brisk isn't a link to /opt/brisk/brisk"; missing=1; }
[ -d /etc/brisk ] || { bad "no /etc/brisk"; missing=1; }
guides=$(ls /usr/share/doc/brisk/school-guide/*.md 2>/dev/null | wc -l)
[ "$guides" -eq 14 ] || { bad "$guides school guides, not 14"; missing=1; }
[ $missing -eq 0 ] && ok "1. files"

# 2. The sandbox helper is setuid root.
mode=$(stat -c %U:%a /opt/brisk/chrome-sandbox)
[ "$mode" = root:4755 ] && ok "2. chrome-sandbox $mode" || bad "2. chrome-sandbox is $mode"

# 3. Brisk is a browser alternative.
if update-alternatives --query x-www-browser | grep -q '^Alternative: /usr/bin/brisk$' &&
   update-alternatives --query gnome-www-browser | grep -q '^Alternative: /usr/bin/brisk$'; then
  ok "3. alternatives"
else
  bad "3. /usr/bin/brisk isn't an x-www-browser and gnome-www-browser alternative"
fi

# 4. The school file tool writes a file the room parser accepts (its shape, checked here).
expect > /tmp/make.log 2>&1 <<'EXP'
set timeout 30
spawn /usr/bin/brisk --make-school-file /tmp/s.json
expect "Age group" { send "teen\r" }
expect "School PIN" { send "12345678\r" }
expect "same PIN" { send "12345678\r" }
expect eof
EXP
if python3 -c '
import json, re
d = json.load(open("/tmp/s.json"))
assert d["version"] == 1 and d["ageGroup"] == "teen", d
assert re.fullmatch("[0-9a-f]{32}", d["pin"]["salt"]) and re.fullmatch("[0-9a-f]{64}", d["pin"]["hash"]), d
' 2> /tmp/json.log; then
  ok "4. school file"
else
  bad "4. school file"; cat /tmp/make.log /tmp/json.log
fi

# 7. The AppArmor profile goes where AppArmor reads it only on AppArmor 4 (Ubuntu 24.04 and
#    later), and parses there. On AppArmor 3 the boot-time service would fail to parse it.
if [ -e /etc/apparmor.d/abi/4.0 ]; then
  if [ -f /etc/apparmor.d/brisk ] && apparmor_parser -QTK /etc/apparmor.d/brisk > /tmp/aa.log 2>&1; then
    ok "7. AppArmor 4: the profile is in /etc/apparmor.d and parses"
  else
    bad "7. AppArmor 4: profile missing or doesn't parse"; cat /tmp/aa.log 2> /dev/null
  fi
elif [ ! -e /etc/apparmor.d/brisk ]; then
  ok "7. AppArmor 3: no profile in /etc/apparmor.d"
else
  bad "7. AppArmor 3: /etc/apparmor.d/brisk is there ($(apparmor_parser -QTK /etc/apparmor.d/brisk 2>&1 | head -1))"
fi

# 5. Three starts reach "ui ready", each with its room line. Chromium won't run as root,
#    so a student account runs Brisk.
useradd -m student
LOG=/home/student/.local/share/Brisk/brisk.log
start() {  # name, expected "family: room ..." text
  rm -f "$LOG"
  runuser -u student -- xvfb-run -a timeout 20 /usr/bin/brisk > "/tmp/run-$1.log" 2>&1
  if grep -q "ui ready" "$LOG" 2>/dev/null && grep -q "family: room $2" "$LOG"; then
    ok "5. start, $1: $(grep -o 'ui ready.*' "$LOG" | head -1), $(grep -o "family: room $2" "$LOG")"
  else
    bad "5. start, $1"; cat "$LOG" 2>/dev/null; tail -15 "/tmp/run-$1.log"
  fi
}
start "no room file" home
install -m 0644 -o root /tmp/s.json /etc/brisk/school.json
start "room file" managed
printf '{"version": 1, "ageGroup": "nobody"}\n' > /etc/brisk/school.json
start "invalid room file" unreadable

# 6. Removing and purging keeps the room file.
install -m 0644 -o root /tmp/s.json /etc/brisk/school.json
apt-get remove -y -qq brisk > /tmp/rm.log 2>&1 && apt-get purge -y -qq brisk >> /tmp/rm.log 2>&1 || { bad "6. remove/purge"; tail /tmp/rm.log; }
if [ -f /etc/brisk/school.json ] && [ ! -e /opt/brisk/brisk ] && [ ! -e /etc/apparmor.d/brisk ]; then
  ok "6. purge keeps /etc/brisk/school.json"
else
  bad "6. after purge: $(ls -d /etc/brisk/school.json /opt/brisk/brisk /etc/apparmor.d/brisk 2>&1 | tr '\n' ' ')"
fi

echo "== $FAILS failed"
exit $FAILS
CHECKS
