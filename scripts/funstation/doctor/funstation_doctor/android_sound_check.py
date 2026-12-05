"""Android's sound line: reads the three signs, feeds the restart policy, logs near misses."""
from .policies import Decision
from .readings import audio_stuck_signs, hal_registered, mixer_threads
from .status import Check, HistoryEntry

FEED_GAP = 30  # two stuck readings must be 30 s apart, even when the page asks for an extra check
FIX = "Restart Android"
STUCK = "Android's sound was stuck"
NEAR_MISS = "Android's sound looked stuck, but its stream is still connected"
SUMMARY = {
    "ok": "Android's sound is working",
    "broken": "Android's sound is stuck",
    "needs-you": "Restarting Android didn't fix its sound",
    "unknown": "Can't read Android's sound right now",
}


def _ago(ms: int) -> str:
    s = ms // 1000
    if s < 60:
        return f"{s} s"
    if s < 3600:
        return f"{s // 60} min"
    return f"{s // 3600} h" if s < 172800 else f"{s // 86400} days"


class AndroidSoundCheck:
    def __init__(self, box, policy, add_history):
        self.box, self.policy, self.add_history = box, policy, add_history
        self.last_feed = None
        self.near_miss_logged = False
        self.line = Check("android-sound", "unknown", SUMMARY["unknown"], [], FIX)

    def read(self, now: float, feed: bool = True) -> Decision | None:
        """Updates the line; returns the policy's decision, or None when this reading wasn't fed."""
        threads = mixer_threads(self.box.audio_flinger())
        sinks = self.box.sink_inputs()
        # Empty dumpsys or a failed pactl is no reading at all, never a sign.
        signs = audio_stuck_signs(threads, sinks) if threads and sinks is not None else None
        stuck = signs.all_three if signs else None
        if signs:
            self._near_miss(signs.old_write and not signs.no_stream, now)
        decision = None
        if feed and (self.last_feed is None or not 0 <= now - self.last_feed < FEED_GAP):
            self.last_feed = now
            decision = self.policy.observe(stuck, now, self.box.boot_id())
        if stuck is None:
            state = "unknown"
        elif not stuck:
            state = "ok"
        else:
            state = "needs-you" if self.policy.needs_you else "broken"
        details = []
        writes = [t.last_write_ms for t in threads if t.last_write_ms is not None]
        if writes and stuck is not None:
            details.append(f"Last sound written {_ago(min(writes))} ago")
        if stuck and hal_registered(self.box.lshal()) is False:
            details.append("Android's audio service is not registered")
        self.line = Check("android-sound", state, SUMMARY[state], details, FIX)
        return decision

    def _near_miss(self, near: bool, now: float) -> None:
        # Once per episode: playback shows a blocked thread all the time, so every sign alone would flood the history.
        if near and not self.near_miss_logged:
            self.add_history(HistoryEntry(int(now), "android-sound", NEAR_MISS, "no restart", None, True))
        self.near_miss_logged = near
