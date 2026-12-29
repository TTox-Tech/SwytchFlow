#!/usr/bin/env bash
# Install the .deb, open the app, remove it. Usage: scripts/try-linux.sh FILE.deb
# Needs a display (xvfb-run) and xdotool. The records go to a folder of their own.
set -euo pipefail
deb=$(realpath "$1")
SWYTCHFLOW_HOME=$(mktemp -d); export SWYTCHFLOW_HOME SWYTCHFLOW_PASSPHRASE=only-for-this-test
sudo apt-get install -y "$deb"
swytchflow-app & app=$!
trap 'kill $app 2>/dev/null || true' EXIT
# The page itself makes the database, so its file proves that the window works, not only that it opened.
for _ in $(seq 60); do
  kill -0 $app || { echo "the app closed by itself"; exit 1; }
  if xdotool search --onlyvisible --name "SwytchFlow by TTox.Tech" >/dev/null 2>&1 && [ -s "$SWYTCHFLOW_HOME/crm.db" ]; then opened=1; break; fi
  sleep 1
done
[ "${opened:-}" ] || { echo "no window with a database after a minute"; find "$SWYTCHFLOW_HOME"; exit 1; }
kill $app; wait $app 2>/dev/null || true
sudo apt-get remove -y "$(dpkg-deb -f "$deb" Package)"
if command -v swytchflow-app; then echo "the app is still there"; exit 1; fi
[ -s "$SWYTCHFLOW_HOME/crm.db" ] || { echo "removing the app took the records along"; exit 1; }
echo "installed, opened, removed; the records stayed"
