"""Parsers for what the box's own tools print. Pure functions: text in, data out."""
import math
import re
from array import array
from dataclasses import dataclass

OLD_WRITE_MS = 30000
STREAM_APP = "Waydroid"
FRONT_MARK = "funstation-doctor-front:"  # what the KWin one-shot script prints before the window class


@dataclass(frozen=True)
class MixerThread:
    name: str
    blocked: bool
    last_write_ms: int | None
    standby: bool


@dataclass(frozen=True)
class AudioSigns:
    blocked: bool
    old_write: bool
    no_stream: bool
    readable: bool

    @property
    def all_three(self) -> bool:
        return self.readable and self.blocked and self.old_write and self.no_stream


@dataclass(frozen=True)
class WifiLink:
    connected: bool
    ssid: str | None
    freq_mhz: int | None
    signal_dbm: int | None


_THREAD = re.compile(r"^Output thread .*\bname (\S+?),")


def _yes(block: str, label: str) -> bool:
    return re.search(rf"^\s*{label}: yes\b", block, re.M) is not None


def mixer_threads(dumpsys_text: str) -> list[MixerThread]:
    threads = []
    name, lines = None, []

    def close():
        if name is None:
            return
        block = "\n".join(lines)
        m = re.search(r"Last write occurred \(msecs\): (\d+)", block)
        threads.append(MixerThread(name, _yes(block, "Blocked in write"),
                                   int(m.group(1)) if m else None, _yes(block, "Standby")))

    for line in dumpsys_text.splitlines():
        header = _THREAD.match(line)
        # An unindented non-header line starts another dumpsys section.
        if header or (line.strip() and not line[0].isspace()):
            close()
            name, lines = (header.group(1) if header else None), []
        elif name is not None:
            lines.append(line)
    close()
    return threads


def has_android_stream(sink_inputs_text: str) -> bool:
    return f'application.name = "{STREAM_APP}"' in sink_inputs_text


def audio_stuck_signs(threads: list[MixerThread], sink_inputs_text: str) -> AudioSigns:
    return AudioSigns(
        blocked=any(t.blocked for t in threads),
        # Same thread as the blocked sign: an idle offload thread's old write says nothing.
        old_write=any(t.blocked and t.last_write_ms is not None and t.last_write_ms > OLD_WRITE_MS
                      for t in threads),
        no_stream=not has_android_stream(sink_inputs_text),
        readable=bool(threads),
    )


def hal_registered(lshal_text: str) -> bool | None:
    for line in lshal_text.splitlines():
        if "IDevicesFactory" in line:
            columns = line.split()
            # The first column is a flags list like "DM,FC"; the registered marker follows it.
            marker = columns[1] if len(columns) > 1 else ""
            return {"Y": True, "?": False}.get(marker[:1])
    return None


def _first_int(pattern: str, text: str) -> int | None:
    m = re.search(pattern, text, re.M)
    return int(m.group(1)) if m else None


def sink_volume_percent(pactl_text: str) -> int | None:
    """The first channel of `pactl get-sink-volume`, e.g. "Volume: front-left: 42597 /  65% / -11.23 dB"."""
    return _first_int(r"(\d+)%", pactl_text)


def wifi_link(iw_link_text: str) -> WifiLink:
    ssid = re.search(r"^\s*SSID: (.+)$", iw_link_text, re.M)
    signal = _first_int(r"^\s*signal: (-?\d+) dBm", iw_link_text)
    connected = "Connected to" in iw_link_text or signal is not None
    return WifiLink(connected, ssid.group(1).strip() if ssid else None,
                    _first_int(r"^\s*freq: (\d+)", iw_link_text), signal)


_DROP = re.compile(r"device \(wlan0\): state change: activated -> \S+ \(reason '([^']*)'")


def wifi_drops(nm_journal_text: str) -> int:
    # 'unmanaged' and 'sleeping' are shutdown and suspend, not a lost connection.
    return sum(1 for m in _DROP.finditer(nm_journal_text) if m.group(1) not in ("unmanaged", "sleeping"))


def _device_connected(nmcli_device_text: str, kind: str) -> bool:
    for line in nmcli_device_text.splitlines():
        parts = line.split(":")
        if len(parts) >= 3 and parts[1] == kind and parts[2].startswith("connected"):
            return True
    return False


def ethernet_connected(nmcli_device_text: str) -> bool:
    return _device_connected(nmcli_device_text, "ethernet")


def wifi_connected(nmcli_device_text: str) -> bool:
    return _device_connected(nmcli_device_text, "wifi")


def router_answers(ping_code: int | None, neigh_text: str | None) -> bool | None:
    """ping's exit code (0 a reply, 1 none, else its own error) and `ip neigh` for the gateway, read after it.

    A router that ignores ping but answers ARP is answering: fixing it would drop a working link.
    """
    if ping_code == 0:
        return True
    if ping_code != 1 or neigh_text is None:
        return None
    words = neigh_text.split()
    return bool(words) and words[-1] not in ("FAILED", "INCOMPLETE")


def peak_db(raw_s16le: bytes) -> float:
    samples = array("h")
    samples.frombytes(raw_s16le[: len(raw_s16le) // 2 * 2])
    peak = max((abs(s) for s in samples), default=0)
    return 20 * math.log10(peak / 32768) if peak else float("-inf")


def top_package(activities_text: str) -> str | None:
    m = re.search(r"topResumedActivity=ActivityRecord\{\S+ u\d+ ([\w.]+)/", activities_text)
    return m.group(1) if m else None


def front_is_android(kwin_journal_text: str) -> bool | None:
    lines = [line for line in kwin_journal_text.splitlines() if FRONT_MARK in line]
    return lines[-1].split(FRONT_MARK, 1)[1].strip() == "Waydroid" if lines else None


def hdmi_sink_name(sinks_short_text: str) -> str | None:
    hdmi = [cols for cols in (line.split("\t") for line in sinks_short_text.splitlines())
            if len(cols) >= 5 and cols[1].startswith("alsa_output.") and "hdmi" in cols[1]]
    for state in ("RUNNING", "IDLE", "SUSPENDED"):
        for cols in hdmi:
            if cols[4] == state:
                return cols[1]
    return None
