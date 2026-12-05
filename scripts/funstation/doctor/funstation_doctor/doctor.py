"""The doctor: checks the box every 30 seconds, runs the fixes, answers the page's requests."""
import json
import logging
import os
import re
from contextlib import contextmanager
from dataclasses import asdict, replace
from pathlib import Path

from .android_sound_check import STUCK, AndroidSoundCheck
from .fixes import DOING, FRESH_SIGNAL, RESTARTED, WIFI, fresh_tv_signal, restart_android, wifi_step
from .policies import AndroidRestartPolicy, Decision, WifiPolicy, WifiStep
from .requests import take_requests
from .sound_test import SoundTest
from .status import History, HistoryEntry, status_json
from .wifi_check import WifiCheck

RESEND = 600  # seconds: an unchanged status still goes out every 10 minutes
STALE_MS = 60000
FROM_PAGE = "Asked from the Troubleshooting page"
# The signal's dBm wobbles from reading to reading; only its word counts as a change.
DBM = re.compile(r"-?\d+ dBm")
log = logging.getLogger(__name__)


def _load(path: Path) -> dict:
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError):
        return {}
    return data if isinstance(data, dict) else {}


class Doctor:
    def __init__(self, box, clock, state_dir: Path):
        self.box, self.clock = box, clock
        self.policy_path = Path(state_dir) / "policies.json"
        self.history = History(Path(state_dir) / "history.json")
        saved = _load(self.policy_path)
        self.android = AndroidSoundCheck(box, AndroidRestartPolicy.from_dict(saved.get("android")),
                                         self.history.add)
        self.wifi = WifiCheck(box, WifiPolicy.from_dict(saved.get("wifi")), self.history.add, self.fixing)
        self.sound_test = SoundTest(box, clock, lambda: self.broadcast(force=True), self.run_fix)
        self.last_tick = None
        self._handled = set()
        self._fix_done_ms = {}  # request kind ("fix-wifi") -> when its last run finished
        self._fixing = None
        self._sent_key = self._sent_at = self._saved = None

    def tick(self, force: bool = False) -> None:
        now = self.last_tick = self.clock.now()
        ran = False
        if self.android.read(now) is Decision.RESTART:
            log.info("android: sound stuck on two readings, restarting")
            self.run_fix("android-sound", STUCK, auto=True)
            self.android.read(self.clock.now(), feed=False)
            ran = True
        ran = self.wifi.read(self.clock.now()) or ran
        self._save_policies()
        self.broadcast(force or ran)

    def poll(self) -> None:
        now_ms = int(self.clock.now() * 1000)
        # Older than a minute (e.g. left from before a reboot): deleted without action.
        requests = take_requests(self.box.request_folder, self.box.read, self.box.delete, self.box.names,
                                 now_ms - STALE_MS)
        keys = {(r.at_ms, r.kind) for r in requests}
        # A request whose file could not be deleted comes back every poll; it still runs once.
        fresh = [r for r in requests if (r.at_ms, r.kind) not in self._handled]
        self._handled = keys
        for r in fresh:
            # Pressed again while that fix ran: it already ran. A last run "after now" means the clock
            # was set back since, and says nothing about this press.
            if r.at_ms < self._fix_done_ms.get(r.kind, 0) <= now_ms:
                log.info("request: %s pressed before its last run finished, dropped", r.kind)
                continue
            log.info("request: %s", r.kind)
            if r.kind == "sound-test":
                self.sound_test.start(r.test_id)
            elif r.kind in ("heard-yes", "heard-no"):
                if not self.sound_test.on_heard(r.test_id, r.kind == "heard-yes", r.at_ms):
                    self.broadcast(force=True)
            else:
                if r.kind != "check":
                    check = r.kind.removeprefix("fix-")
                    self.run_fix(check, self._what_now(check))
                self.tick(force=True)

    def _what_now(self, check: str) -> str:
        line = next(c for c in self.lines() if c.id == check)
        return line.summary if line.state in ("broken", "needs-you") else FROM_PAGE

    def run_fix(self, check: str, what: str, auto: bool = False) -> bool | None:
        """Fixes pressed by hand (auto=False) always run and count toward no limit."""
        doing = WIFI[WifiStep.RECONNECT][0] if check == "wifi" else DOING[check]
        if check == "android-sound":
            # Recorded and saved first: a doctor stopped mid-restart must still keep the 10-minute gap.
            if auto:
                self.android.policy.restart_done(self.clock.now())
            else:
                self.android.policy.manual_pressed()
            self._save_policies()
        with self.fixing(check, doing):
            if check == "android-sound":
                did, worked = RESTARTED, restart_android(self.box, self.clock)
            elif check == "wifi":
                did, worked = wifi_step(self.box, WifiStep.RECONNECT)
            else:
                did, worked = FRESH_SIGNAL, fresh_tv_signal(self.box)
        self._fix_done_ms[f"fix-{check}"] = int(self.clock.now() * 1000)
        if check == "android-sound" and not auto:
            self.box.open_troubleshooting()
        log.info("%s: %s, worked=%s, auto=%s", check, did, worked, auto)
        self.history.add(HistoryEntry(int(self.clock.now()), check, what, did, worked, auto))
        return worked

    @contextmanager
    def fixing(self, check: str, doing: str):
        """Shows the line as fixing while the fix runs, so the page sees an answer at once."""
        self._fixing = (check, doing)
        self.broadcast(force=True)
        try:
            yield
        finally:
            self._fixing = None

    def lines(self):
        lines = [self.android.line, self.wifi.line, self.sound_test.line()]
        if self._fixing:
            check, doing = self._fixing
            # No button while it runs: a press now would queue a second restart right after this one.
            lines = [replace(c, state="fixing", summary=doing, fix=None) if c.id == check else c for c in lines]
        return lines

    def broadcast(self, force: bool = False) -> None:
        now = self.clock.now()
        lines, history, test = self.lines(), self.history.entries(), self.sound_test.state()
        key = json.dumps([[(c.state, DBM.sub("", c.summary)) for c in lines],
                          [asdict(h) for h in history], test])
        if not force and key == self._sent_key and 0 <= now - self._sent_at < RESEND:
            return
        self.box.broadcast(status_json(int(now), lines, history, test))
        self._sent_key, self._sent_at = key, now

    def _save_policies(self) -> None:
        data = json.dumps({"android": self.android.policy.to_dict(), "wifi": self.wifi.policy.to_dict()})
        if data == self._saved:
            return
        self.policy_path.parent.mkdir(parents=True, exist_ok=True)
        tmp = self.policy_path.with_name(self.policy_path.name + ".tmp")
        tmp.write_text(data, encoding="utf-8")
        os.replace(tmp, self.policy_path)  # atomic: a crash never leaves half a file
        self._saved = data
