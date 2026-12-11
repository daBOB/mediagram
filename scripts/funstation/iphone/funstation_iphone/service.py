"""One poll of the cable: pair, install or re-sign what is due, and tell Spieltisch."""
import logging
from dataclasses import replace
from pathlib import Path

from .phone import JUST_REGISTERED
from .rules import CLOSED, FREE_DAYS, PAID_DAYS, Heartbeat, Known, Plug, Seen, due, read_heartbeat, to_pair
from .status import guide, status_json
from .store import Store

AUTH_EVERY_S = 600
# How long Apple took to know a phone the first try had just registered (seen on funstation: under 20 s)
REGISTER_WAIT_S = 10
# Spieltisch hears nothing until the next send after it starts (it is not asked while no phone is
# plugged in), so this is how long its settings row may be missing after a night starts.
RESEND_S = 30
log = logging.getLogger("funstation_iphone")


class Service:
    def __init__(self, phone, store: Store, ipa: Path, clock):
        self.phone, self.store, self.ipa, self.clock = phone, store, ipa, clock
        self.known = store.load()
        self.plug = Plug()
        self.names: dict[str, str] = {}
        self.ipads: dict[str, bool] = {}
        self.error: tuple[str, str] | None = None  # (udid, reason) of the last failed install
        self.signed_in = False
        self.auth_at: float | None = None
        self.sent_key: str | None = None
        self.sent_at = 0.0

    def tick(self) -> None:
        now = int(self.clock.now())
        usb = self.phone.usb()
        on = {s.udid for s in usb}
        self.plug.forget_gone(on)
        self.names = {u: n for u, n in self.names.items() if u in on}
        self.ipads = {u: k for u, k in self.ipads.items() if u in on}
        if self.error and self.error[0] not in on:
            self.error = None
        # Spieltisch's heartbeat only decides something while a phone is on the cable; reading it
        # takes sudo, which would log a journal line every poll for nothing
        beat = read_heartbeat(self.phone.heartbeat(), int(self.clock.now() * 1000)) if usb else CLOSED
        if self.auth_at is None or now - self.auth_at >= AUTH_EVERY_S:
            self.signed_in, self.auth_at = self.phone.signed_in(), now
        for udid in to_pair(usb, beat):
            self.phone.pair(udid)
        for udid in due(now, usb, self.known, beat, self.plug):
            self._install(udid, usb, beat)
        self._send(usb, beat, None)

    def _install(self, udid: str, usb: list[Seen], beat: Heartbeat) -> None:
        name = self._name(udid)
        self._send(usb, beat, udid)
        ipa = self._ipa(udid)
        error = self.phone.install(udid, ipa)
        if error == JUST_REGISTERED:
            # once more in this same pass: a new phone must not wait 5 minutes for its first install
            self.clock.sleep(REGISTER_WAIT_S)
            error = self.phone.install(udid, ipa)
        now = int(self.clock.now())
        if error is None:
            # asked at the install, not remembered: the membership may have begun since the last look
            days = PAID_DAYS if self.phone.paid_team() else FREE_DAYS
            log.info("installed on %s for %d days", name, days)
            self.known[udid] = Known(name=name, signed_at=now, failures=0, days=days)
            self.plug.signed.add(udid)
            self.error = None
            self.phone.reveal(udid)
        else:
            log.warning("install on %s failed: %s", name, error)
            self.plug.failed_at[udid] = now
            self.error = (udid, error)
            # a signed-out Apple ID is the likeliest cause: the status sent next must already say so
            self.signed_in, self.auth_at = self.phone.signed_in(), now
            if udid in self.known:
                old = self.known[udid]
                self.known[udid] = replace(old, failures=old.failures + 1)
        self.store.save(self.known)

    def _ipad(self, udid: str) -> bool:
        if udid not in self.ipads:
            self.ipads[udid] = self.phone.is_ipad(udid)
        return self.ipads[udid]

    def _ipa(self, udid: str) -> Path:
        """An iPad gets Zeichenbrett, the drawing board app; an iPhone gets Spieltisch."""
        board = self.ipa.with_name("Zeichenbrett.ipa")
        return board if self._ipad(udid) and board.exists() else self.ipa

    def _name(self, udid: str) -> str:
        if udid not in self.names:
            self.names[udid] = self.phone.name(udid)
        return self.names[udid]

    def _guide(self, usb: list[Seen], installing: str | None) -> dict:
        first = usb[0] if usb else None
        if first is None or not first.paired:
            return guide(first, None, self.plug, installing, None, None)
        error = self.error[1] if self.error and self.error[0] == first.udid else None
        devmode = self.phone.devmode(first.udid) if installing is None else None
        installed = first.udid in self.plug.signed or first.udid in self.known
        if installing is None and installed and first.udid not in self.plug.opened and self.phone.app_running(first.udid):
            self.plug.opened.add(first.udid)
        return guide(first, self._name(first.udid), self.plug, installing, devmode, error)

    def _send(self, usb: list[Seen], beat: Heartbeat, installing: str | None) -> None:
        state = self._guide(usb, installing) if beat.guide_open else None
        # paired or not: the TV asks without a name, and only its OK opens the guide (the consent)
        new = [s.udid for s in usb if s.udid not in self.known]
        # an iPad gets the drawing board app, so the TV offers that instead
        new_ipad = any(self._ipad(u) for u in new)
        now = self.clock.now()
        key = status_json(0, self.signed_in, state, self.known, bool(new), new_ipad)
        # the time stamp changes every poll, so only the rest decides whether anything changed
        if key == self.sent_key and now - self.sent_at < RESEND_S:
            return
        self.phone.broadcast(status_json(int(now), self.signed_in, state, self.known, bool(new), new_ipad))
        self.sent_key, self.sent_at = key, now
