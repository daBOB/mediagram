#!/usr/bin/env bash
# Installs the funstation doctor as a user service. Safe to run again, on its own or from setup.
set -euo pipefail

src="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/doctor/funstation_doctor"
lib=~/.local/lib/funstation-doctor

# Checked first: a missing package must not cost the install that is working now.
compgen -G "$src/*.py" >/dev/null || { echo "install-funstation-doctor: no package at $src" >&2; exit 1; }

# Replaced whole, so a module dropped from a newer version does not linger beside it.
rm -rf "$lib/funstation_doctor"
mkdir -p "$lib/funstation_doctor" ~/.config/systemd/user
cp "$src"/*.py "$lib/funstation_doctor/"

cat >~/.config/systemd/user/funstation-doctor.service <<'UNIT'
[Unit]
Description=Fixes stuck sound and Wi-Fi on the funstation and reports to mediagram
PartOf=graphical-session.target
After=graphical-session.target android-tv-session.service

[Service]
Environment=PYTHONPATH=%h/.local/lib/funstation-doctor
ExecStart=/usr/bin/python3 -m funstation_doctor
Restart=on-failure

[Install]
WantedBy=graphical-session.target
UNIT

if systemctl --user show-environment >/dev/null 2>&1; then
  systemctl --user daemon-reload
  systemctl --user enable funstation-doctor.service
  # enable --now leaves a running old version alone, so restart it to pick up the new files.
  systemctl --user restart funstation-doctor.service
else
  # No user manager to ask (a first setup over SSH): enable it by hand, the link `enable` would make.
  wants=~/.config/systemd/user/graphical-session.target.wants
  mkdir -p "$wants"
  ln -sfn ../funstation-doctor.service "$wants/funstation-doctor.service"
  echo "no user session: the doctor is enabled and starts with the next graphical session"
fi
