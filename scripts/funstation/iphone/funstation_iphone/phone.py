"""Every command the service runs. Nothing else in the package touches the system.

A failed command (non-zero exit, timeout, missing tool) reads as None or False.
"""
import logging
import os
import re
import subprocess
from pathlib import Path

from .rules import HEARTBEAT_MAX, Seen

SPIELTISCH = "com.mediagram.spieltisch"
STATUS_ACTION = f"{SPIELTISCH}.IPHONE_STATUS"
# Spieltisch's external files folder, seen from the host; Android's media storage needs sudo.
HEARTBEAT = (Path.home() / ".local/share/waydroid/data/media/0/Android/data"
             / SPIELTISCH / "files/funstation/iphone.json")
ANDROID = ["sudo", "-n", "waydroid", "shell", "--"]
UDID = re.compile(r"^[0-9A-Fa-f-]{24,40}$")
INSTALL_TIMEOUT_S = 300
# The parsers read English words.
ENV = {**os.environ, "LC_ALL": "C.UTF-8"}
log = logging.getLogger("funstation_iphone")

SIGNED_OUT = "Apple-ID abgemeldet — am Rechner neu anmelden"
NO_DEVICE = "Kein iPhone gefunden"
LOCKED = "iPhone ist gesperrt – entsperren"
# Apple's 409 on a phone's very first install: that try registered it, the next one goes through
JUST_REGISTERED = "Apple kennt das iPhone noch nicht – gleich noch einmal"
# Apple's 403: the team's places are taken (three iPhones a week on a free Apple ID, a hundred a year
# under the paid membership)
TEAM_FULL = "Apple lässt gerade kein weiteres iPhone zu – im Browser mitspielen"
NO_APP = "Keine App-Datei auf der Funstation"
FAILED = "Installieren hat nicht geklappt – Kabel neu einstecken"


def _run(argv, timeout, text=True):
    try:
        # stdin closed: a tool that wants to ask (xtool's login) must fail, not wait forever
        return subprocess.run(argv, capture_output=True, timeout=timeout, env=ENV, text=text,
                              stdin=subprocess.DEVNULL)
    except (OSError, subprocess.SubprocessError):
        return None


def _out(argv, timeout=20) -> str | None:
    r = _run(argv, timeout)
    return r.stdout if r is not None and r.returncode == 0 else None


def _ok(argv, timeout=20) -> bool:
    r = _run(argv, timeout)
    return r is not None and r.returncode == 0


def install_error(output: str) -> str:
    """xtool's failure in plain German words for the guide page.

    Never "signed out": a locked phone also says "password" and "session", so the service asks
    `xtool auth status` instead of guessing from words.
    """
    low = output.lower()
    if "no current ios devices" in low:
        return JUST_REGISTERED
    if "maximum number of registered" in low:
        return TEAM_FULL
    if any(w in low for w in ("password protected", "passcode", "device is locked")):
        return LOCKED
    # "device", not just "not found": a missing tool ("zip is not found") is no missing iPhone
    if any(w in low for w in ("device not found", "no device", "disconnected", "could not connect")):
        return NO_DEVICE
    return FAILED


# The controller's process name on the phone (its executable, from ios/controller/Package.swift)
APP_PROCESS = "Spieltisch"


def app_in_pidlist(out: str | None) -> bool:
    """`idevicesyslog pidlist` prints `<pid> <name>` per running process."""
    return any(line.split()[1:2] == [APP_PROCESS] for line in (out or "").splitlines())


def parse_devmode(out: str | None, udid: str) -> bool | None:
    """`idevicedevmodectl list` prints `<udid> enabled|disabled` per device; anything else is unknown."""
    for line in (out or "").splitlines():
        parts = line.split()
        if len(parts) >= 2 and parts[0] == udid and parts[1] in ("enabled", "disabled"):
            return parts[1] == "enabled"
    return None


class Phone:
    def usb(self) -> list[Seen]:
        # usbmuxd runs only while an Apple device is plugged in: no answer means no device
        out = _out(["idevice_id", "-l"], 10) or ""
        udids = sorted({line.strip() for line in out.splitlines() if UDID.match(line.strip())})
        return [Seen(u, _ok(["idevicepair", "-u", u, "validate"], 10)) for u in udids]

    def pair(self, udid: str) -> None:
        # until „Vertrauen“ is tapped this fails; the next poll asks again
        _ok(["idevicepair", "-u", udid, "pair"], 10)

    def name(self, udid: str) -> str:
        return (_out(["ideviceinfo", "-u", udid, "-k", "DeviceName"], 10) or "").strip() or udid

    def is_ipad(self, udid: str) -> bool:
        # -s reads it before „Vertrauen“ is tapped: the TV asks before any pairing
        return (_out(["ideviceinfo", "-u", udid, "-s", "-k", "DeviceClass"], 10) or "").strip() == "iPad"

    def devmode(self, udid: str) -> bool | None:
        return parse_devmode(_out(["idevicedevmodectl", "list", "-u", udid], 10), udid)

    def app_running(self, udid: str) -> bool:
        # iOS only starts the app once its developer is trusted: running means step 4 is done
        return app_in_pidlist(_out(["idevicesyslog", "-u", udid, "pidlist"], 20))

    def reveal(self, udid: str) -> None:
        # shows the Developer Mode switch in Settings before anyone has to look for it
        _ok(["idevicedevmodectl", "reveal", "-u", udid], 10)

    def install(self, udid: str, ipa: Path) -> str | None:
        """None when installed; else the reason in German."""
        if not ipa.is_file():
            return NO_APP
        r = _run(["xtool", "install", "--usb", "--udid", udid, str(ipa)], INSTALL_TIMEOUT_S)
        if r is None:
            # timed out or did not start: without this line the journal would not say why
            log.warning("xtool install: no answer within %d s (or xtool missing)", INSTALL_TIMEOUT_S)
            return FAILED
        if r.returncode == 0:
            return None
        # xtool's own words in the journal: the German summary alone hides what really failed
        log.warning("xtool install: %s", (r.stdout + r.stderr).strip()[-600:])
        return install_error(r.stdout + r.stderr)

    def paid_team(self) -> bool:
        """The Apple ID's team is in the paid developer programme: its installs last a year, not a week."""
        return "Apple Developer Program (iOS)" in (_out(["xtool", "ds", "teams", "list"], 30) or "")

    def signed_in(self) -> bool:
        return "Logged in." in (_out(["xtool", "auth", "status"], 30) or "")

    def heartbeat(self) -> bytes | None:
        # one byte over the limit is enough to see the file is too big, without reading all of it
        r = _run(["sudo", "-n", "head", "-c", str(HEARTBEAT_MAX + 1), str(HEARTBEAT)], 10, text=False)
        return r.stdout if r is not None and r.returncode == 0 else None

    def broadcast(self, status: str) -> None:
        _run(ANDROID + ["am", "broadcast", "-a", STATUS_ACTION, "-p", SPIELTISCH, "--es", "status", status], 20)
