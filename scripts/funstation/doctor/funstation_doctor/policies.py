"""Decision logic for the doctor: pure, no I/O, the caller passes `now`.

State is plain data (`to_dict`/`from_dict`) so the loop can save it as JSON
between process restarts; a missing or empty dict starts fresh.
"""
from enum import Enum

RESTART_GAP = 600       # seconds between automatic Android restarts
STUCK_READINGS = 2      # a restart during a game night is costly: never act on one reading
MAX_FAILED_RESTARTS = 3
WIFI_OFFSETS = (0, 60, 120, 300, 600)   # attempt times after the first broken reading
WIFI_PERIOD = 1800      # afterwards, one attempt per period; also the driver reload spacing


class Decision(Enum):
    WAIT = "wait"
    RESTART = "restart"
    NEEDS_YOU = "needs_you"
    OK = "ok"


class WifiStep(Enum):
    NONE = "none"
    RECONNECT = "reconnect"
    RADIO_CYCLE = "radio_cycle"
    RELOAD_DRIVER = "reload_driver"


class AndroidRestartPolicy:
    def __init__(self):
        self.boot_id = None
        self._reset()
        self.last_restart = None

    def _reset(self):
        self.streak = 0
        self.failures = 0
        self.needs_you = False
        self.awaiting_result = False  # a restart ran and no reading has judged it yet

    def observe(self, stuck, now, boot_id):
        if boot_id != self.boot_id:
            self.boot_id = boot_id
            self._reset()
            self.last_restart = None
        if stuck is None:
            return Decision.WAIT
        if not stuck:
            self._reset()
            return Decision.OK
        if self.needs_you:
            return Decision.NEEDS_YOU
        if self.awaiting_result:
            self.awaiting_result = False
            self.failures += 1
            if self.failures >= MAX_FAILED_RESTARTS:
                self.needs_you = True
                return Decision.NEEDS_YOU
        self.streak += 1
        if self.streak < STUCK_READINGS:
            return Decision.WAIT
        if self.last_restart is not None and now - self.last_restart < RESTART_GAP:
            return Decision.WAIT
        return Decision.RESTART

    def restart_done(self, now):
        self.last_restart = now
        self.streak = 0
        self.awaiting_result = True

    def manual_pressed(self):
        self._reset()

    def to_dict(self):
        return dict(vars(self))

    @classmethod
    def from_dict(cls, d):
        p = cls()
        for key in vars(p):
            if d and key in d:
                setattr(p, key, d[key])
        return p


class WifiPolicy:
    """Never gives up: the last step repeats every WIFI_PERIOD for as long as it is broken."""

    def __init__(self):
        self.first_broken = None
        self.attempts = 0
        self.last_reload = None

    def _due(self):
        if self.attempts < len(WIFI_OFFSETS):
            return self.first_broken + WIFI_OFFSETS[self.attempts]
        return self.first_broken + WIFI_OFFSETS[-1] + WIFI_PERIOD * (self.attempts - len(WIFI_OFFSETS) + 1)

    def observe(self, broken, now):
        if broken is None:
            return WifiStep.NONE
        if not broken:
            # Only the episode ends; last_reload stays so flapping cannot beat the reload spacing.
            self.first_broken = None
            self.attempts = 0
            return WifiStep.NONE
        if self.first_broken is None:
            self.first_broken = now
        due = self._due()
        if now < due:
            return WifiStep.NONE
        # A late observation (stalled loop, old saved state) shifts the schedule instead of
        # replaying the missed slots one reading apart.
        self.first_broken += now - due
        self.attempts += 1
        if self.attempts == 1:
            return WifiStep.RECONNECT
        reload_ok = self.last_reload is None or now - self.last_reload >= WIFI_PERIOD
        if self.attempts >= 3 and reload_ok:
            self.last_reload = now
            return WifiStep.RELOAD_DRIVER
        return WifiStep.RADIO_CYCLE

    def to_dict(self):
        return dict(vars(self))

    @classmethod
    def from_dict(cls, d):
        p = cls()
        for key in vars(p):
            if d and key in d:
                setattr(p, key, d[key])
        return p
