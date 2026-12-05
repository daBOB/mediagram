"""The Wi-Fi line: never gives up, skipped while a cable is connected, at most two history entries per outage."""
import logging

from .fixes import WIFI, wifi_step
from .policies import WifiStep
from .readings import ethernet_connected, wifi_connected, wifi_drops, wifi_link
from .status import Check, HistoryEntry

BAD_FOR = 60  # seconds down (or the router silent) before it counts as broken
FIX = "Reconnect Wi-Fi"
ROUTER_SILENT = "Connected, but the router is not answering"
log = logging.getLogger(__name__)


def _drops(n: int) -> str:
    return "no drops today" if n == 0 else "1 drop today" if n == 1 else f"{n} drops today"


def _quality(dbm: int) -> str:
    return "Good" if dbm >= -65 else "Fair" if dbm >= -75 else "Weak"


class WifiCheck:
    def __init__(self, box, policy, add_history, fixing):
        self.box, self.policy, self.add_history, self.fixing = box, policy, add_history, fixing
        self.bad_since = None
        # Set once an outage's first attempt is in the history: {"what": ..., "did": last step}.
        self.episode = None
        self.line = self._line("unknown", "Can't read the network state")

    def _line(self, state, summary, link=None):
        where = [x for x in (link.ssid, link.freq_mhz and f"{link.freq_mhz} MHz") if x] if link else []
        return Check("wifi", state, summary, [" · ".join(where)] if where else [],
                     None if state == "skipped" else FIX)

    def read(self, now: float) -> bool:
        """Updates the line and runs the step the policy picks; returns whether a step ran."""
        devices = self.box.nmcli_devices()
        if devices is None:
            self.policy.observe(None, now)
            self.line = self._line("unknown", "Can't read the network state")
            return False
        if ethernet_connected(devices):
            self.bad_since = self.episode = None
            self.policy.observe(False, now)
            self.line = self._line("skipped", "The network cable is in use, so Wi-Fi isn't checked")
            return False
        connected = wifi_connected(devices)
        good = self.box.gateway_answers() if connected else False
        link = wifi_link(self.box.iw_link())
        if good is None:
            # Can't tell whether the router answers: neither a fix nor the end of an outage.
            self.policy.observe(None, now)
            self.line = self._line("unknown", "Connected, but the router can't be checked right now", link)
            return False
        if good:
            self.bad_since = None
        elif self.bad_since is None or now < self.bad_since:
            self.bad_since = now
        step = self.policy.observe(not good and now - self.bad_since >= BAD_FOR, now)
        if good:
            if self.episode:
                self.add_history(HistoryEntry(int(now), "wifi", self.episode["what"],
                                              self.episode["did"], True, True))
                self.episode = None
            n = wifi_drops(self.box.nm_journal_24h())
            dbm = link.signal_dbm
            summary = f"{_quality(dbm)} signal ({dbm} dBm), {_drops(n)}" if dbm is not None else f"Connected, {_drops(n)}"
            self.line = self._line("ok", summary, link)
            return False
        self.line = self._line("broken", ROUTER_SILENT if connected else "Not connected", link)
        if step is WifiStep.NONE:
            return False
        with self.fixing("wifi", WIFI[step][0]):
            did, ok = wifi_step(self.box, step)
        log.info("wifi: %s (command %s)", did, "succeeded" if ok else "failed")
        if self.episode is None:
            what = "The router was not answering" if connected else "Wi-Fi was down"
            self.episode = {"what": what}
            self.add_history(HistoryEntry(int(now), "wifi", what, did, None, True))
        self.episode["did"] = did
        return True
