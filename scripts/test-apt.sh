#!/bin/bash
# Checks the signed apt repository end to end, with throwaway keys.
# Usage (from the repo root, inside Linux with a working `docker`, after
# scripts/package-deb.sh [--test] 0.1.0):
#   scripts/test-apt.sh [IMAGE]          IMAGE defaults to debian:12
# It builds two repositories with scripts/release-linux.sh (0.1.0, then 0.1.1 on top),
# publishes them with scripts/publish-linux.sh to plain folders (so it needs rclone), and
# builds a third signed with a different key. A container trusting only the first key must install
# 0.1.0, upgrade to 0.1.1, and refuse the third. The keys live in a temporary GNUPGHOME that
# is deleted at the end. Exits 0 only if every check passes.
set -euo pipefail
IMAGE=${1:-debian:12}
ROOT=$(cd "$(dirname "$0")/.." && pwd)
cd "$ROOT"
DEB=build/deb/brisk_0.1.0_amd64.deb
STAGE=build/deb/brisk_0.1.0_amd64
[ -f "$DEB" ] && [ -d "$STAGE" ] || { echo "FAIL: no 0.1.0 package (run scripts/package-deb.sh --test 0.1.0 first)"; exit 1; }
[ -x scripts/release-linux.sh ] || [ -f scripts/release-linux.sh ] || { echo "FAIL: no scripts/release-linux.sh"; exit 1; }

WORK=$(mktemp -d)
SERVER=""
cleanup() {
  [ -n "$SERVER" ] && kill "$SERVER" 2> /dev/null || true
  rm -rf "$WORK"
}
trap cleanup EXIT
FAILS=0
ok() { echo "ok: $*"; }
bad() { echo "FAIL: $*"; FAILS=$((FAILS + 1)); }

# Throwaway keys, never the owner's.
export GNUPGHOME="$WORK/gnupg"
mkdir -m 700 "$GNUPGHOME"
gpg --batch --quiet --passphrase '' --quick-gen-key "Brisk test archive key (throwaway)" ed25519 sign never
gpg --batch --quiet --passphrase '' --quick-gen-key "Some other key (throwaway)" ed25519 sign never
GOOD=$(gpg --list-secret-keys --with-colons "Brisk test archive key" | awk -F: '/^fpr/ {print $10; exit}')
OTHER=$(gpg --list-secret-keys --with-colons "Some other key" | awk -F: '/^fpr/ {print $10; exit}')

# The release script refuses without a key, or with a key gpg doesn't hold.
if bash scripts/release-linux.sh 0.1.0 --deb "$DEB" --repo-dir "$WORK/x" > /dev/null 2>&1; then bad "release without --key"; else ok "refuses without --key"; fi
if bash scripts/release-linux.sh 0.1.0 --key 0123456789ABCDEF --deb "$DEB" --repo-dir "$WORK/x" > /dev/null 2>&1; then bad "release with an unknown key"; else ok "refuses an unknown key"; fi

# 0.1.1: the 0.1.0 package with a new version, enough for apt to see an upgrade.
cp -a "$STAGE" "$WORK/brisk_0.1.1_amd64"
sed -i 's/^Version: .*/Version: 0.1.1/' "$WORK/brisk_0.1.1_amd64/DEBIAN/control"
dpkg-deb --root-owner-group -Zgzip -z1 --build "$WORK/brisk_0.1.1_amd64" "$WORK/brisk_0.1.1_amd64.deb" > /dev/null

bash scripts/release-linux.sh 0.1.0 --key "$GOOD" --deb "$DEB" --repo-dir "$WORK/repo1" > "$WORK/r1.log"
cp -a "$WORK/repo1" "$WORK/repo2"
bash scripts/release-linux.sh 0.1.1 --key "$GOOD" --deb "$WORK/brisk_0.1.1_amd64.deb" --repo-dir "$WORK/repo2" > "$WORK/r2.log"
bash scripts/release-linux.sh 0.1.0 --key "$OTHER" --deb "$DEB" --repo-dir "$WORK/wrong" > "$WORK/r3.log"
for f in dists/stable/InRelease dists/stable/Release dists/stable/Release.gpg \
         dists/stable/main/binary-amd64/Packages dists/stable/main/binary-amd64/Packages.gz \
         brisk-archive-keyring.gpg pool/main/b/brisk/brisk_0.1.0_amd64.deb; do
  [ -f "$WORK/repo1/$f" ] || bad "repo is missing $f"
done
grep -q '^Origin: Brisk$' "$WORK/repo1/dists/stable/Release" && grep -q '^Suite: stable$' "$WORK/repo1/dists/stable/Release" \
  && ok "repository layout" || bad "Release fields"
cp "$WORK/repo1/brisk-archive-keyring.gpg" "$WORK/trusted.gpg"

# Every guide gives schools the address the release script publishes for.
BASE=$(sed -n 's/^BASE=//p' scripts/release-linux.sh)
stray=$(grep -L "signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg\] $BASE stable main" docs/school-guide/*.md packaging/apt/README.md || true)
nokey=$(grep -L "$BASE/brisk-archive-keyring.gpg" docs/school-guide/*.md packaging/apt/README.md || true)
[ -n "$BASE" ] && [ -z "$stray$nokey" ] && ok "the guides use $BASE" || bad "address \"$BASE\" missing in: $stray $nokey"

# Publishing: 0.1.0 to an empty place, then 0.1.1 over a copy of it, as on the real host.
publish() { bash scripts/publish-linux.sh "$2" --repo-dir "$1" > "$WORK/publish.log" 2>&1; }
if publish "$WORK/repo1" "$WORK/pub1" && cp -a "$WORK/pub1" "$WORK/pub2" && publish "$WORK/repo2" "$WORK/pub2" \
   && diff -r "$WORK/repo2" "$WORK/pub2"; then
  ok "publish, then publish an update over it"
else
  bad "publish"; cat "$WORK/publish.log"
fi
# A published package never changes, and a repository that isn't properly signed stays home.
cp -a "$WORK/repo1" "$WORK/changed"
echo x >> "$WORK/changed/pool/main/b/brisk/brisk_0.1.0_amd64.deb"
publish "$WORK/changed" "$WORK/pub1" && bad "a published package was replaced" || ok "refuses to replace a published package"
cp -a "$WORK/repo1" "$WORK/tampered"
sed -i 's/^Suite: stable/Suite: st4ble/' "$WORK/tampered/dists/stable/InRelease"
publish "$WORK/tampered" "$WORK/pub3" || true
[ ! -e "$WORK/pub3" ] && ok "refuses a repository with a bad signature" || bad "published a repository with a bad signature"

# Serve "served", a link the container moves between the three repositories.
ln -sfn pub1 "$WORK/served"
PORT=8765
python3 -m http.server "$PORT" --bind 127.0.0.1 --directory "$WORK/served" > "$WORK/http.log" 2>&1 &
SERVER=$!
sleep 1

docker run --rm -i --network host -v "$WORK:/work" -e PORT="$PORT" "$IMAGE" bash -s <<'CHECKS' || FAILS=$((FAILS + 1))
set -u
FAILS=0
ok() { echo "ok: $*"; }
bad() { echo "FAIL: $*"; FAILS=$((FAILS + 1)); }
export DEBIAN_FRONTEND=noninteractive
version() { dpkg-query -W -f '${Version}' brisk 2> /dev/null; }
serve() { ln -sfn "$1" /work/served; }

apt-get update -qq > /tmp/apt.log 2>&1
install -m 0644 /work/trusted.gpg /usr/share/keyrings/brisk-archive-keyring.gpg
echo "deb [arch=amd64 signed-by=/usr/share/keyrings/brisk-archive-keyring.gpg] http://127.0.0.1:$PORT stable main" \
  > /etc/apt/sources.list.d/brisk.list

serve pub1
if apt-get update > /tmp/u1.log 2>&1 && apt-get install -y -qq brisk > /tmp/i1.log 2>&1 && [ "$(version)" = 0.1.0 ]; then
  ok "install 0.1.0 from the repository"
else
  bad "install 0.1.0 (version: $(version))"; tail -15 /tmp/u1.log /tmp/i1.log
fi

serve pub2
if apt-get update > /tmp/u2.log 2>&1 && apt-get upgrade -y -qq > /tmp/i2.log 2>&1 && [ "$(version)" = 0.1.1 ]; then
  ok "upgrade to 0.1.1"
else
  bad "upgrade (version: $(version))"; tail -15 /tmp/u2.log /tmp/i2.log
fi

# Newer timestamps, as a hostile mirror would serve; the test server would
# otherwise answer apt's If-Modified-Since with 304 and apt would never fetch it.
find /work/wrong -exec touch {} +
serve wrong
# A source that verified before keeps its old index when a new signature fails:
# apt prints the refusal as a warning and exits 0, so read the message and the index.
REFUSED="NO_PUBKEY|not signed|couldn't be verified|Missing key|signature verification"
apt-get update > /tmp/u3.log 2>&1
if grep -Eq "$REFUSED" /tmp/u3.log && apt-cache madison brisk | grep -q "0.1.1 .*127.0.0.1"; then
  ok "a computer with the source refuses another key and keeps its index"
else
  bad "a repository signed with another key was accepted"; tail -15 /tmp/u3.log
fi

# A computer adding the source for the first time gets an error, not an index.
rm -f /var/lib/apt/lists/127.0.0.1*
if apt-get update > /tmp/u4.log 2>&1; then
  bad "a new computer accepted a repository signed with another key"; tail -15 /tmp/u4.log
elif grep -Eq "$REFUSED" /tmp/u4.log; then
  ok "a new computer refuses a repository signed with another key"
else
  bad "apt-get update failed for another reason"; tail -15 /tmp/u4.log
fi
exit $FAILS
CHECKS

echo "== $FAILS failed"
exit $FAILS
