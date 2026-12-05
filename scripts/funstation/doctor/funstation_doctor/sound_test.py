"""The page's sound test: measure while the app plays its tone, then name the first step that failed."""
import logging
import threading

from .readings import audio_stuck_signs, has_android_stream, mixer_threads, peak_db
from .status import Check

CAPTURE_SECONDS = 6  # covers the broadcast's delay plus the app's 2-second tone
MIXER_FRESH_MS = 1000
SILENT_DB = -60
FLOOR_DB = -96.0     # 16-bit digital silence; JSON has no -Infinity
KEEP_DONE = 600      # a finished test stays in the status for 10 minutes

WORKS = "Sound works"
TV_SILENT = "The box is sending sound. Check the TV's volume, mute and sound output."
CANT_READ = "Can't read Android's sound right now. Try the sound test again in a minute."
NOT_REACHED = "The tone didn't reach Android's sound mixer. Try the sound test again from this page."
COULDNT_FINISH = "The sound test couldn't finish. Try it again in a minute."
INCONCLUSIVE = (CANT_READ, NOT_REACHED, COULDNT_FINISH)  # say nothing about the TV's sound
FOUND = {  # the history's "what" for the fix each failed step runs, and the TV line after it
    "android": "The sound test found Android's sound stuck",
    "pipewire": "The sound test found no Android stream on the box",
    "hdmi": "The sound test found no sound on the HDMI output",
}
TV_FIX = "Send the TV a fresh audio signal"
log = logging.getLogger(__name__)


def _verdict(step: str, worked: bool | None, muted: bool, sink: str | None) -> str:
    if step == "android":
        # Unknown after the restart (no reading yet) is not a failure: the test again will tell.
        return ("Android's sound was stuck, so the box restarted Android. Run the test again." if worked is not False
                else "Android's sound is stuck, and restarting Android didn't fix it.")
    if step == "hdmi" and sink is None:
        return "The box found no HDMI sound output."
    if step == "hdmi" and muted:
        return "The box's HDMI sound output is muted."
    where = "the box's sound system" if step == "pipewire" else "the HDMI output"
    return f"Android's sound didn't reach {where}, so the box sent the TV a fresh audio signal. Run the test again."


def tv_sound_line(test: dict | None, volume: int | None = None) -> Check:
    if not test or test["phase"] != "done" or test["verdict"] in INCONCLUSIVE:
        return Check("tv-sound", "unknown", "Run the sound test to check", [], TV_FIX)
    if test["verdict"] == WORKS:
        state, summary = "ok", "The TV played the test tone"
    elif test["verdict"] == TV_SILENT:
        state, summary = "needs-you", "The box sends sound, but the TV stays silent"
    else:
        state, summary = "broken", FOUND[test["failed_step"]]
    level = test["level_db"]
    details = [] if level is None else [f"Peak level {level:.0f} dB"]
    return Check("tv-sound", state, summary, details + ([] if volume is None else [f"HDMI volume {volume} %"]), TV_FIX)


class SoundTest:
    def __init__(self, box, clock, changed, run_fix):
        """`changed()` broadcasts the status; `run_fix(check_id, what)` runs a fix pressed by hand."""
        self.box, self.clock, self.changed, self.run_fix = box, clock, changed, run_fix
        self._test = None
        self._done_at = None
        self._asked_ms = 0  # when the current "heard?" was asked
        self._volume = None

    def state(self) -> dict | None:
        if self._done_at is not None and not 0 <= self.clock.now() - self._done_at <= KEEP_DONE:
            self._test = self._done_at = None
        return dict(self._test) if self._test else None

    def line(self) -> Check:
        return tv_sound_line(self.state(), self._volume)

    def start(self, test_id: str) -> None:
        self._test = {"id": test_id, "phase": "measuring", "box_ok": None, "failed_step": None,
                      "level_db": None, "retried": False, "verdict": None}
        self._done_at = None
        self._safely(self._measure)

    def on_heard(self, test_id: str, yes: bool, at_ms: int) -> bool:
        """Returns False when the answer belongs to no question waiting for one.

        An answer stamped before the question was asked is a second press on the last one:
        the buttons stay up until the next status, and it must not answer the replayed tone.
        """
        test = self._test
        if not test or test["id"] != test_id or test["phase"] != "heard?" or at_ms < self._asked_ms:
            return False
        if yes:
            self._finish(WORKS)
        elif test["retried"]:
            self._finish(TV_SILENT)
        else:
            # Back to "checking" first: the fix's own broadcast must not ask again or replay the tone.
            test.update(retried=True, phase="measuring")
            self._safely(self._retry)
        return True

    def _retry(self) -> None:
        self.run_fix("tv-sound", "The test tone wasn't heard on the TV")
        self._measure()

    def _safely(self, run) -> None:
        """Any failure ends the test: the page must never wait on a phase that will not move."""
        try:
            run()
        except Exception:
            log.exception("sound test failed")
            self._finish(COULDNT_FINISH)

    def _phase(self, phase: str) -> None:
        self._test["phase"] = phase
        self.changed()

    def _finish(self, verdict: str) -> None:
        self._test["verdict"] = verdict
        self._done_at = self.clock.now()
        self._phase("done")

    def _measure(self) -> None:
        self._test.update(box_ok=None, failed_step=None, level_db=None)
        self._phase("measuring")
        sink = self.box.hdmi_sink()
        got = {}
        capture = threading.Thread(target=lambda: got.update(raw=self.box.capture_monitor(sink, CAPTURE_SECONDS)))
        if sink:
            capture.start()
        self._phase("play")
        seen = self._sample_while(capture)
        if sink:
            capture.join()
        peak = peak_db(got.get("raw", b""))
        muted = sink is not None and self.box.sink_muted(sink) is True
        self._volume = self.box.sink_volume(sink) if sink else None
        self._test["level_db"] = round(max(peak, FLOOR_DB), 1) if sink else None
        log.info("sound test: saw %s, peak %s dB, HDMI volume %s", sorted(seen), self._test["level_db"],
                 "unknown" if self._volume is None else f"{self._volume} %")
        self._judge(seen, sink, muted, silent=sink is None or muted or peak <= SILENT_DB)

    def _sample_while(self, capture) -> set[str]:
        """What Android and PipeWire showed while the tone played: by the end of the capture it is over."""
        seen = set()
        end = self.clock.now() + CAPTURE_SECONDS
        while True:
            threads = mixer_threads(self.box.audio_flinger())
            sinks = self.box.sink_inputs()
            if threads:
                seen.add("readable")
            if any(t.last_write_ms is not None and t.last_write_ms <= MIXER_FRESH_MS for t in threads):
                seen.add("mixer")
            if sinks is not None:  # a failed pactl says nothing about Android's stream
                signs = audio_stuck_signs(threads, sinks)
                if signs.all_three:
                    seen.add("stuck")
                elif signs.old_write:  # blocked with an old write, yet its stream is still connected
                    seen.add("held")
                if has_android_stream(sinks):
                    seen.add("stream")
            if self.clock.now() >= end and not capture.is_alive():
                return seen
            self.clock.sleep(1)

    def _judge(self, seen: set[str], sink: str | None, muted: bool, silent: bool) -> None:
        if "readable" not in seen:
            self._finish(CANT_READ)  # empty dumpsys is unknown, never a reason to fix
            return
        step = "android" if "mixer" not in seen else "pipewire" if "stream" not in seen else "hdmi" if silent else None
        self._test["box_ok"] = step is None
        if step is None:
            self._asked_ms = int(self.clock.now() * 1000)
            self._phase("heard?")
            return
        self._test["failed_step"] = step
        if step == "android" and "stuck" not in seen:
            if "held" not in seen:
                # The page plays the tone itself: if the person left it or the play broadcast came late,
                # Android never wrote, and a restart would fix nothing.
                self._finish(NOT_REACHED)
                return
            # Only all three signs restart Android; a connected stream points past it, to the HDMI output.
            step = self._test["failed_step"] = "hdmi"
        # Not "play" while the fix runs and broadcasts: the app would play its tone again.
        self._test["phase"] = "measuring"
        worked = self.run_fix("android-sound" if step == "android" else "tv-sound", FOUND[step])
        self._finish(_verdict(step, worked, muted, sink))
