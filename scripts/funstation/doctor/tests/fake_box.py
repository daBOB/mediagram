"""A box that answers from fixture texts and records every command it was asked to run."""
from array import array
from pathlib import Path

from funstation_doctor.box import Box

FIXTURES = Path(__file__).parent / "fixtures"
LOUD = array("h", [0, 3277, -3277, 0] * 1200).tobytes()  # peak about -20 dBFS
WIFI_LINK = "Connected to aa:bb:cc:dd:ee:ff (on wlan0)\n\tSSID: HOMELAB\n\tfreq: 5220\n\tsignal: -56 dBm\n"


def fixture(name):
    return (FIXTURES / name).read_text()


class FakeClock:
    """Time moves only when the code under test sleeps or the test says so."""

    def __init__(self, t=1796500000.0):
        self.t = t

    def now(self):
        return self.t

    def sleep(self, seconds):
        self.t += seconds


class FakeBox:
    request_folder = Path("/requests")

    def __init__(self):
        # A healthy box playing a film over Wi-Fi.
        self.out = {
            "audio_flinger": fixture("audio-flinger-playing.txt"),
            "sink_inputs": fixture("sink-inputs-waydroid.txt"),
            "lshal": fixture("lshal-registered.txt"),
            "iw_link": WIFI_LINK,
            "nmcli_devices": "wlan0:wifi:connected\n",
            "nm_journal_24h": fixture("nm-journal-shutdown-and-boot.txt"),
            "gateway_answers": True,
            "top_app": "com.mediagram.android",
            "android_in_front": True,
            "boot_completed": True,
            "hdmi_sink": "alsa_output.pci-0000_00_1f.3.hdmi-stereo",
            "sink_muted": False,
            "capture_monitor": LOUD,
            "boot_id": "boot-1",
        }
        self.calls = []
        self.requests = {}
        self.undeletable = set()

    def __getattr__(self, name):
        # Only the real Box's commands exist, so a misspelt call fails the test.
        if name.startswith("_") or not callable(getattr(Box, name, None)):
            raise AttributeError(name)

        def command(*args):
            self.calls.append((name, *args))
            return self.out.get(name)
        return command

    def count(self, name):
        return sum(1 for c in self.calls if c[0] == name)

    def args(self, name):
        return [c[1:] for c in self.calls if c[0] == name]

    def names(self, _folder):
        return list(self.requests)

    def read(self, path):
        return self.requests[path.name]

    def delete(self, path):
        if path.name in self.undeletable:
            raise OSError("read-only")
        self.requests.pop(path.name, None)
