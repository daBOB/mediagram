#!/usr/bin/env bash
# Installs the iPhone controller service as a user service. Safe to run again, on its own or from setup.
set -euo pipefail

src="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/iphone/funstation_iphone"
lib=~/.local/lib/funstation-iphone

# Checked first: a missing package must not cost the install that is working now.
compgen -G "$src/*.py" >/dev/null || { echo "install-funstation-iphone: no package at $src" >&2; exit 1; }

# Replaced whole, so a module dropped from a newer version does not linger beside it.
rm -rf "$lib/funstation_iphone"
mkdir -p "$lib/funstation_iphone" ~/.config/systemd/user
cp "$src"/*.py "$lib/funstation_iphone/"

cat >~/.config/systemd/user/funstation-iphone.service <<'UNIT'
[Unit]
Description=Installs and re-signs the Spieltisch controller on household iPhones plugged into the funstation
PartOf=graphical-session.target
After=graphical-session.target android-tv-session.service

[Service]
Environment=PYTHONPATH=%h/.local/lib/funstation-iphone
Environment=PATH=%h/.local/bin:/usr/local/bin:/usr/bin
RestartSec=10
ExecStart=/usr/bin/python3 -m funstation_iphone
Restart=on-failure

[Install]
WantedBy=graphical-session.target
UNIT

if systemctl --user show-environment >/dev/null 2>&1; then
  systemctl --user daemon-reload
  systemctl --user enable funstation-iphone.service
  # enable --now leaves a running old version alone, so restart it to pick up the new files.
  systemctl --user restart funstation-iphone.service
else
  # No user manager to ask (a first setup over SSH): enable it by hand, the link `enable` would make.
  wants=~/.config/systemd/user/graphical-session.target.wants
  mkdir -p "$wants"
  ln -sfn ../funstation-iphone.service "$wants/funstation-iphone.service"
  echo "no user session: the iPhone service is enabled and starts with the next graphical session"
fi
