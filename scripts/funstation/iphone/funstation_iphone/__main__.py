"""Runs the iPhone service: the cable and Spieltisch's heartbeat every 3 seconds."""
import logging
import time
from pathlib import Path

from .phone import Phone
from .service import Service
from .store import Store

POLL_SECONDS = 3
# The Spieltisch release copies the controller app here (scripts/funstation/push-ios-controller.sh).
IPA = Path.home() / ".local/share/funstation-iphone/Spieltisch.ipa"
STORE = Path.home() / ".local/state/funstation-iphone/devices.json"
log = logging.getLogger("funstation_iphone")


class WallClock:
    """Wall-clock time: the stored signing times must still mean the same after a restart."""

    now = staticmethod(time.time)
    sleep = staticmethod(time.sleep)


def main() -> None:
    # stderr goes to the journal: every install and failure is kept there.
    logging.basicConfig(level=logging.INFO, format="%(name)s: %(message)s")
    clock = WallClock()
    service = Service(Phone(), Store(STORE), IPA, clock)
    while True:
        try:
            service.tick()
        except Exception:
            log.exception("poll failed, trying again")
        clock.sleep(POLL_SECONDS)


if __name__ == "__main__":
    main()
