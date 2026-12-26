#!/usr/bin/env bash
# Sandbox checks on a real Ubuntu 24.04 kernel, where AppArmor limits user namespaces.
# Run inside the VM as a user who can sudo (not root: Chromium won't run as root), with
# the package copied in:   bash vm-checks.sh brisk_VERSION_amd64.deb
#
#   1. install the .deb
#   2. start: the log says "sandbox: namespaces" (the AppArmor profile allows them)
#   3. unload the profile, start: "sandbox: setuid helper"
#   4. also drop the setuid bit, start: exit code 3, the log names the problem, no window
#   5. dpkg-reconfigure brisk restores both: back to namespaces
#
# Each start runs under Xvfb and is ended by timeout, which stops its own child by PID.
set -u
DEB=${1:?usage: vm-checks.sh brisk_VERSION_amd64.deb}
LOG="$HOME/.local/share/Brisk/brisk.log"
FAILS=0
ok() { echo "ok: $*"; }
bad() { echo "FAIL: $*"; FAILS=$((FAILS + 1)); }

echo "kernel $(uname -r); apparmor_restrict_unprivileged_userns=$(sysctl -n kernel.apparmor_restrict_unprivileged_userns 2> /dev/null || echo absent)"

# 1. Install.
if sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --reinstall "$(realpath "$DEB")" > /tmp/vm-install.log 2>&1; then
  ok "1. installed $(dpkg-query -W -f '${Version}' brisk)"
else
  bad "1. install"; tail -20 /tmp/vm-install.log; exit 1
fi
sudo aa-status 2> /dev/null | grep -q '^ *brisk$' && echo "   AppArmor profile brisk is loaded" || echo "   AppArmor profile brisk is NOT loaded"

# One start: prints the exit code, the sandbox line, and whether a Brisk window appeared.
start() {
  rm -f "$LOG"
  # Inside Xvfb: run Brisk (up to 25 s), then look for its window before Xvfb closes.
  xvfb-run -a sh -c '
    timeout 25 /usr/bin/brisk > /tmp/vm-brisk.out 2>&1 &
    pid=$!
    win=no
    for i in $(seq 1 25); do
      sleep 1
      if xwininfo -root -children 2> /dev/null | grep -qi "\"brisk\"\|Brisk"; then win=yes; fi
      kill -0 $pid 2> /dev/null || break
    done
    wait $pid; echo "rc=$? window=$win"
  ' > /tmp/vm-start.out 2>&1
  RC=$(grep -o 'rc=[0-9]*' /tmp/vm-start.out | cut -d= -f2)
  WIN=$(grep -o 'window=[a-z]*' /tmp/vm-start.out | cut -d= -f2)
  SANDBOX=$(grep -o 'sandbox: [a-z ]*' "$LOG" 2> /dev/null | head -1)
}

expect_running() {  # step, expected sandbox line
  start
  # 124 is timeout ending a Brisk that was still running, as it should be.
  if [ "$SANDBOX" = "$2" ] && [ "$RC" = 124 ] && grep -q 'ui ready' "$LOG"; then
    ok "$1 $SANDBOX, ui ready, window=$WIN"
  else
    bad "$1 expected \"$2\", got \"$SANDBOX\" rc=$RC window=$WIN"; cat "$LOG" 2> /dev/null | tail -15; tail -15 /tmp/vm-brisk.out
  fi
}

# 2. With the profile: user namespaces.
expect_running "2." "sandbox: namespaces"

# 3. Without the profile, the setuid helper.
sudo apparmor_parser -R /etc/apparmor.d/brisk
expect_running "3." "sandbox: setuid helper"

# 4. Neither: refuse to start.
sudo chmod 0755 /opt/brisk/chrome-sandbox
start
if [ "$RC" = 3 ] && grep -q 'sandbox: none available' "$LOG" && [ "$WIN" = no ] && ! grep -q 'ui ready' "$LOG"; then
  ok "4. exit 3, \"$(grep -o 'sandbox: none available[^;]*' "$LOG")\", no window"
else
  bad "4. expected exit 3 and no window, got rc=$RC window=$WIN"; cat "$LOG" 2> /dev/null | tail -15
fi

# 5. Reconfigure restores the setuid bit and the profile.
sudo DEBIAN_FRONTEND=noninteractive dpkg-reconfigure brisk > /tmp/vm-reconf.log 2>&1
expect_running "5." "sandbox: namespaces"
[ "$(stat -c %a /opt/brisk/chrome-sandbox)" = 4755 ] && ok "5. chrome-sandbox is 4755 again" || bad "5. chrome-sandbox is $(stat -c %a /opt/brisk/chrome-sandbox)"

echo "== $FAILS failed"
exit $FAILS
