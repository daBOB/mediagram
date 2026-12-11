"""A phone side that answers from test settings and records every command it was asked to run."""
import json

from funstation_iphone.rules import Seen


class FakeClock:
    """Time moves only when the test says so."""

    def __init__(self, t=1_765_000_000.0):
        self.t = t

    def now(self):
        return self.t

    def sleep(self, seconds):
        self.t += seconds


class FakePhone:
    def __init__(self):
        self.devices: list[Seen] = []
        self.beat: bytes | None = None
        self.install_result: str | None = None
        self.signed = True
        self.paid = False
        self.devmode_on: bool | None = None
        self.app_open = False
        self.calls: list[tuple] = []
        self.sent: list[dict] = []
        self.installed: list[tuple[str, str]] = []

    def usb(self):
        return list(self.devices)

    def pair(self, udid):
        self.calls.append(("pair", udid))

    def name(self, udid):
        return {"A": "Annas iPhone", "B": "iPad (Malen)"}.get(udid, udid)

    def is_ipad(self, udid):
        return udid == "B"

    def devmode(self, udid):
        return self.devmode_on

    def app_running(self, udid):
        self.calls.append(("app_running", udid))
        return self.app_open

    def reveal(self, udid):
        self.calls.append(("reveal", udid))

    def install(self, udid, ipa):
        self.calls.append(("install", udid))
        self.installed.append((udid, ipa.name))
        return self.install_result

    def paid_team(self):
        return self.paid

    def signed_in(self):
        self.calls.append(("auth",))
        return self.signed

    def heartbeat(self):
        return self.beat

    def broadcast(self, status):
        self.sent.append(json.loads(status))

    def count(self, kind):
        return sum(1 for c in self.calls if c[0] == kind)

    def guide_open(self, clock: FakeClock):
        """Spieltisch's heartbeat as written now, guide open."""
        self.beat = json.dumps({"at": int(clock.now() * 1000), "guide": True}).encode()
