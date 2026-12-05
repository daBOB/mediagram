"""Runs the doctor: the page's requests every 2 seconds, a full check every 30."""
import logging
import time
from pathlib import Path

from .box import Box
from .doctor import Doctor

POLL_SECONDS = 2
TICK_SECONDS = 30
STATE_DIR = Path.home() / ".local/state/funstation-doctor"
log = logging.getLogger("funstation_doctor")


class WallClock:
    """Wall-clock time: the saved policy timestamps must still mean the same after a restart."""

    now = staticmethod(time.time)
    sleep = staticmethod(time.sleep)


def main() -> None:
    # stderr goes to the journal, which keeps every attempt the short history leaves out.
    logging.basicConfig(level=logging.INFO, format="%(name)s: %(message)s")
    clock = WallClock()
    doctor = Doctor(Box(), clock, STATE_DIR)
    while True:
        try:
            last, now = doctor.last_tick, clock.now()
            # A clock that jumped back must not stop the checks until it catches up.
            if last is None or not 0 <= now - last < TICK_SECONDS:
                doctor.tick()
            doctor.poll()
        except Exception:
            log.exception("check failed, trying again")
        clock.sleep(POLL_SECONDS)


if __name__ == "__main__":
    main()
