"""The status JSON Spieltisch receives: the guide's steps, the device list and the lobby line."""
import json

from .rules import FREE_DAYS, Known, Plug, Seen

DAY = 86400
# The device list says "einstecken" this early; the lobby only from the last day on.
PLUG_IN_DAYS = 2
# A device expired this long is probably not used any more: the lobby stops naming it.
NAG_DAYS = 7


def days_left(signed_at: int, now: int, days: int = FREE_DAYS) -> int:
    """Whole days of an install that lasts `days`, rounded up: 23 hours left is still a day, 0 or less is expired."""
    return -((now - signed_at - days * DAY) // DAY)


def left(k: Known, now: int) -> int:
    return days_left(k.signed_at, now, k.days)


def problem(signed_in: bool, known: dict[str, Known], now: int) -> str | None:
    """The one line the lobby shows, most urgent first, or None."""
    in_use = [k for k in known.values() if left(k, now) >= -NAG_DAYS]
    if not in_use:
        return None  # nobody uses the iPhone controller here (any more): nothing to warn about
    if not signed_in:
        return "Apple-ID abgemeldet"
    for k in sorted(known.values(), key=lambda k: left(k, now)):
        days = left(k, now)
        if -NAG_DAYS <= days <= 0:
            return f"{k.name} ist abgelaufen – einstecken"
        if days == 1:
            return f"{k.name} läuft morgen ab – einstecken"
    for k in sorted(known.values(), key=lambda k: k.name):
        if k.failures >= 3:
            return f"{k.name} lässt sich nicht aktualisieren"
    return None


def guide(first: Seen | None, name: str | None, plug: Plug, installing: str | None,
          devmode: bool | None, error: str | None) -> dict:
    """The guide's four steps for the first device on the cable. Step 4 is seen only indirectly: iOS
    starts Spieltisch once the developer is trusted, so the app running on the phone ticks it."""
    if first is None:
        steps = ["working", "todo", "todo", "todo"]
    else:
        install = "working" if installing == first.udid else "done" if first.udid in plug.signed else "todo"
        opened = "done" if first.udid in plug.opened else "todo"
        steps = ["done" if first.paired else "working", install, "done" if devmode else "todo", opened]
    return {"name": name, "steps": steps, "error": error}


def status_json(now: int, signed_in: bool, guide_state: dict | None, known: dict[str, Known],
                new_device: bool = False, new_ipad: bool = False) -> str:
    """`new_device`: a phone funstation has never installed on is on the cable; the TV lobby asks.
    `new_ipad`: one of those is an iPad, which the TV offers as Kritzelei's drawing board."""
    devices = [
        {"name": k.name, "days_left": days, "plug_in": days <= PLUG_IN_DAYS}
        for k in sorted(known.values(), key=lambda k: k.name)
        for days in [left(k, now)]
    ]
    return json.dumps({
        "version": 1,
        "at": now,
        "signed_in": signed_in,
        "new_device": new_device,
        "new_ipad": new_ipad,
        "guide": guide_state,
        "devices": devices,
        "problem": problem(signed_in, known, now),
    }, ensure_ascii=False)
