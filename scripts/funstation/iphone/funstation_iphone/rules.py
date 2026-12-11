"""When the service installs, re-signs or asks for pairing. Pure: no command runs here."""
import json
from dataclasses import dataclass, field

# A failed install is tried again after this long, not on every poll.
RETRY_S = 300
# Spieltisch rewrites its heartbeat every 30 s; older than this means it is gone.
FRESH_MS = 90_000
# The heartbeat is a file another program writes: anything bigger is not ours.
HEARTBEAT_MAX = 256


@dataclass(frozen=True)
class Seen:
    """A device on the USB cable, and whether it trusts this computer."""
    udid: str
    paired: bool


# How long an install lasts: a week on a free Apple ID, a year under the paid developer membership.
FREE_DAYS = 7
PAID_DAYS = 365


@dataclass
class Known:
    """A device funstation has installed on, as the store keeps it."""
    name: str
    signed_at: int
    failures: int = 0
    # how long this install lasts, as the team was when it was made; lists written before knew a week only
    days: int = FREE_DAYS


@dataclass
class Plug:
    """What happened during each device's current plug-in; forgotten when it is unplugged."""
    signed: set[str] = field(default_factory=set)
    failed_at: dict[str, int] = field(default_factory=dict)
    opened: set[str] = field(default_factory=set)  # Spieltisch seen running: the developer is trusted

    def forget_gone(self, on_usb: set[str]) -> None:
        self.signed &= on_usb
        self.opened &= on_usb
        self.failed_at = {u: t for u, t in self.failed_at.items() if u in on_usb}


@dataclass(frozen=True)
class Heartbeat:
    guide_open: bool
    night: bool


CLOSED = Heartbeat(guide_open=False, night=False)


def read_heartbeat(raw: bytes | None, now_ms: int) -> Heartbeat:
    """Spieltisch's file `{"at": <ms>, "guide": <bool>}`. Missing, stale or malformed reads as closed."""
    if raw is None or len(raw) > HEARTBEAT_MAX:
        return CLOSED
    try:
        data = json.loads(raw)
    except ValueError:  # covers bad UTF-8 too
        return CLOSED
    if not isinstance(data, dict):
        return CLOSED
    at, guide = data.get("at"), data.get("guide")
    # bool is an int in Python, so the types are checked exactly
    if type(at) is not int or type(guide) is not bool:
        return CLOSED
    # both ways: a time far ahead must not keep a night running forever
    if abs(now_ms - at) > FRESH_MS:
        return CLOSED
    return Heartbeat(guide_open=guide, night=True)


def due(now: int, usb: list[Seen], known: dict[str, Known], beat: Heartbeat, plug: Plug) -> list[str]:
    """Devices to install on now, in cable order.

    A device never installed before only while the guide is open: that is the consent, so a phone
    plugged in to charge is left alone. A known one once per plug-in, but not while a night runs
    (iOS closes the app while it is reinstalled), unless the guide is open.
    """
    out = []
    for s in usb:
        failed = plug.failed_at.get(s.udid)
        if not s.paired or (failed is not None and now - failed < RETRY_S):
            continue
        if s.udid in known:
            if s.udid not in plug.signed and (beat.guide_open or not beat.night):
                out.append(s.udid)
        elif beat.guide_open:
            out.append(s.udid)
    return out


def to_pair(usb: list[Seen], beat: Heartbeat) -> list[str]:
    """Devices to ask for „Vertrauen“; only while the guide is open."""
    return [s.udid for s in usb if not s.paired] if beat.guide_open else []
