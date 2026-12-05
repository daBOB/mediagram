"""Every command the doctor runs on the box. Nothing else in the package touches the system.

A failed command (non-zero exit, timeout, missing tool) reads as "". Methods whose
empty output would look like a sign of trouble return None on failure instead.
"""
import os
import re
import subprocess
import tempfile
import time
from pathlib import Path

from .readings import FRONT_MARK, front_is_android, hdmi_sink_name, router_answers, sink_volume_percent, top_package

HOME = Path.home()
APP = "com.mediagram.android"
ANDROID = ["sudo", "-n", "waydroid", "shell", "--"]
REQUESTS = HOME / f".local/share/waydroid/data/media/0/Android/data/{APP}/files/funstation/requests"
KWIN = ["qdbus6", "org.kde.KWin"]
KWIN_PLUGIN = "funstation-doctor"
# The module, not the driver: rtw88's driver name is not a name modprobe knows.
WIFI_MODULE = Path("/sys/class/net/wlan0/device/driver/module")
# pactl and nmcli translate their words; the parsers read the English ones.
ENV = {**os.environ, "LC_ALL": "C.UTF-8"}


def _proc(argv, timeout, text=True, check=False):
    codec = {"encoding": "utf-8", "errors": "replace"} if text else {}
    return subprocess.run(argv, capture_output=True, timeout=timeout, check=check, env=ENV, **codec)


def _run(argv, timeout, text=True):
    try:
        return _proc(argv, timeout, text)
    except (OSError, subprocess.SubprocessError):
        return None


def _out(argv, timeout=20):
    r = _run(argv, timeout)
    return r.stdout if r is not None and r.returncode == 0 else None


def _ok(argv, timeout=20):
    r = _run(argv, timeout)
    return r is not None and r.returncode == 0


class Box:
    request_folder = REQUESTS

    def __init__(self):
        self._wifi_module = self._read_wifi_module()

    # Android's sound
    def audio_flinger(self) -> str:
        return _out(ANDROID + ["dumpsys", "media.audio_flinger"]) or ""

    def lshal(self) -> str:
        return _out(ANDROID + ["lshal"]) or ""

    def sink_inputs(self) -> str | None:
        # None on failure: pactl prints nothing when there is no stream, a sign of the deadlock.
        return _out(["pactl", "list", "sink-inputs"], 5)

    # Wi-Fi
    def iw_link(self) -> str:
        return _out(["iw", "dev", "wlan0", "link"], 5) or ""

    def nmcli_devices(self) -> str | None:
        # None on failure: an empty list would read as "Wi-Fi not connected".
        return _out(["nmcli", "-t", "-f", "DEVICE,TYPE,STATE", "device"], 10)

    def nm_journal_24h(self) -> str:
        return _out(["sudo", "-n", "journalctl", "-u", "NetworkManager", "--since", "-24h",
                     "-q", "--no-pager"], 30) or ""

    def gateway_answers(self) -> bool | None:
        # None when the check itself fails: that must never count as a silent router.
        routes = _out(["ip", "-4", "route", "show", "default"], 5)
        if routes is None:
            return None
        route = re.search(r"\bvia (\S+)", routes)
        if route is None:
            return False  # linked but without a gateway: nothing beyond the box can answer
        ping = _run(["ping", "-c", "2", "-W", "2", route.group(1)], 10)
        code = ping.returncode if ping is not None else None
        neigh = _out(["ip", "neigh", "show", route.group(1), "dev", "wlan0"], 5) if code == 1 else None
        return router_answers(code, neigh)

    def nmcli_connect(self) -> bool:
        return _ok(["sudo", "-n", "nmcli", "--wait", "30", "device", "connect", "wlan0"], 40)

    def radio_cycle(self) -> bool:
        off = _ok(["sudo", "-n", "nmcli", "radio", "wifi", "off"], 15)
        time.sleep(2)
        return _ok(["sudo", "-n", "nmcli", "radio", "wifi", "on"], 15) and off

    def reload_driver(self) -> bool:
        self._wifi_module = self._read_wifi_module() or self._wifi_module
        if not self._wifi_module:
            return False
        _ok(["sudo", "-n", "modprobe", "-r", self._wifi_module], 30)
        # Loaded even when removing failed: a module that is already gone must come back.
        return _ok(["sudo", "-n", "modprobe", self._wifi_module], 30)

    @staticmethod
    def _read_wifi_module() -> str | None:
        return os.path.basename(os.path.realpath(WIFI_MODULE)) if WIFI_MODULE.exists() else None

    # Android's session and window
    def top_app(self) -> str | None:
        return top_package(_out(ANDROID + ["dumpsys", "activity", "activities"]) or "")

    def android_in_front(self) -> bool | None:
        with tempfile.NamedTemporaryFile("w", suffix=".js") as js:
            js.write(f'print("{FRONT_MARK} " + workspace.activeWindow?.resourceClass);\n')
            js.flush()
            _run(KWIN + ["/Scripting", "org.kde.kwin.Scripting.unloadScript", KWIN_PLUGIN], 5)
            script = (_out(KWIN + ["/Scripting", "org.kde.kwin.Scripting.loadScript", js.name,
                                   KWIN_PLUGIN], 5) or "").strip()
            if not script.isdigit():
                return None
            _run(KWIN + [f"/Scripting/Script{script}", "org.kde.kwin.Script.run"], 5)
            _run(KWIN + ["/Scripting", "org.kde.kwin.Scripting.unloadScript", KWIN_PLUGIN], 5)
        time.sleep(0.5)  # KWin's line reaches the journal a moment later
        return front_is_android(_out(["journalctl", "--user", "-t", "kwin_wayland", "--since", "-5s",
                                      "-o", "cat", "-q", "--no-pager"], 10) or "")

    def session_stop(self) -> bool:
        return _ok(["waydroid", "session", "stop"], 60)

    def session_restart(self) -> bool:
        return _ok(["systemctl", "--user", "restart", "android-tv-session"], 60)

    def boot_completed(self) -> bool:
        return (_out(ANDROID + ["getprop", "sys.boot_completed"], 10) or "").strip() == "1"

    def bring_android(self, package: str | None) -> bool:
        launcher = str(HOME / ".local/bin/funstation-android")
        return _ok(["systemd-run", "--user", "--collect", launcher, *([package] if package else [])], 15)

    def open_troubleshooting(self) -> None:
        _run(ANDROID + ["am", "start", "-a", f"{APP}.action.OPEN_TROUBLESHOOTING", "-p", APP], 20)

    def broadcast(self, status_json: str) -> None:
        # One argv element all the way to `am`: waydroid shell hands argv to lxc-attach unchanged.
        _run(ANDROID + ["am", "broadcast", "-a", f"{APP}.FUNSTATION_STATUS", "-p", APP,
                        "--es", "status", status_json], 20)

    # The HDMI output
    def hdmi_sink(self) -> str | None:
        return hdmi_sink_name(_out(["pactl", "list", "sinks", "short"], 5) or "")

    def sink_muted(self, name: str) -> bool | None:
        out = _out(["pactl", "get-sink-mute", name], 5)
        return None if out is None else "yes" in out

    def sink_volume(self, name: str) -> int | None:
        return sink_volume_percent(_out(["pactl", "get-sink-volume", name], 5) or "")

    def suspend_toggle(self, name: str) -> None:
        _run(["pactl", "suspend-sink", name, "1"], 5)
        time.sleep(1)
        _run(["pactl", "suspend-sink", name, "0"], 5)

    def capture_monitor(self, name: str, seconds: int) -> bytes:
        r = _run(["timeout", str(seconds), "parec", "-d", f"{name}.monitor", "--format=s16le",
                  "--rate=48000", "--channels=2"], seconds + 5, text=False)
        # timeout ends parec with exit 124 by design, so the bytes count whatever the exit code.
        return r.stdout if r is not None else b""

    def boot_id(self) -> str:
        try:
            return Path("/proc/sys/kernel/random/boot_id").read_text().strip()
        except OSError:
            return ""

    # The request folder: written by an app, so treated as untrusted. Needs sudo.
    def names(self, folder: Path) -> list[str]:
        # Regular files only; a folder that doesn't exist yet (the app never wrote) lists nothing.
        out = _out(["sudo", "-n", "find", str(folder), "-maxdepth", "1", "-type", "f", "-printf", "%f\\0"], 10)
        return [name for name in (out or "").split("\0") if name]

    def read(self, path: Path) -> str:
        # Capped, and raises on failure so take_requests drops the file instead of trusting "".
        return _proc(["sudo", "-n", "head", "-c", "64", "--", str(path)], 10, check=True).stdout

    def delete(self, path: Path) -> None:
        _proc(["sudo", "-n", "rm", "-f", "--", str(path)], 10, check=True)
