import json
import tempfile
import unittest
from pathlib import Path

from funstation_doctor.doctor import Doctor
from funstation_doctor.status import History
from tests.fake_box import FakeBox, FakeClock, fixture


class SoundTestTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.state_dir = Path(tmp.name)
        self.box = FakeBox()
        self.clock = FakeClock()
        self.doctor = Doctor(self.box, self.clock, self.state_dir)
        self.test = self.doctor.sound_test

    def phases(self):
        """Phase changes in broadcast order; a fix's own broadcast repeats the phase it runs in."""
        sent = [json.loads(a[0])["sound_test"] for a in self.box.args("broadcast")]
        phases = [s["phase"] for s in sent if s]
        return [p for i, p in enumerate(phases) if i == 0 or p != phases[i - 1]]

    def test_box_ok_asks_if_heard(self):
        self.box.requests["1796500000000-sound-test"] = "k3x9"
        self.doctor.poll()
        state = self.test.state()
        self.assertEqual((state["id"], state["phase"], state["box_ok"]), ("k3x9", "heard?", True))
        self.assertAlmostEqual(state["level_db"], -20, delta=0.5)
        self.assertEqual(self.phases()[:3], ["measuring", "play", "heard?"])

    def test_silent_capture_names_hdmi(self):
        self.box.out["capture_monitor"] = bytes(19200)
        self.test.start("k3x9")
        state = self.test.state()
        self.assertEqual((state["failed_step"], state["phase"]), ("hdmi", "done"))
        self.assertLessEqual(state["level_db"], -60)
        self.assertEqual(self.box.count("suspend_toggle"), 1)
        self.assertEqual(self.phases(), ["measuring", "play", "measuring", "done"])

    def test_not_heard_retries_once_then_blames_tv(self):
        self.test.start("k3x9")
        self.assertTrue(self.test.on_heard("k3x9", False))
        self.assertEqual(self.test.state()["phase"], "heard?")
        self.test.on_heard("k3x9", False)
        state = self.test.state()
        self.assertEqual(self.box.count("suspend_toggle"), 1)
        self.assertIs(state["retried"], True)
        self.assertTrue(state["verdict"].startswith("The box is sending sound"))
        self.assertEqual(self.phases(), ["measuring", "play", "heard?", "measuring", "play", "heard?", "done"])

    def test_stuck_mixer_restarts_android_and_reopens_page(self):
        self.box.out["audio_flinger"] = fixture("audio-flinger-stuck.txt")
        self.test.start("k3x9")
        self.assertEqual(self.test.state()["failed_step"], "android")
        self.assertEqual(self.box.count("session_restart"), 1)
        self.assertEqual(self.box.count("open_troubleshooting"), 1)
        entry = History(self.state_dir / "history.json").entries()[0]
        self.assertEqual((entry.did, entry.auto), ("Restarted Android", False))

    def test_heard_says_sound_works_then_clears(self):
        self.test.start("k3x9")
        self.assertFalse(self.test.on_heard("other", True))
        self.test.on_heard("k3x9", True)
        self.assertEqual(self.test.state()["verdict"], "Sound works")
        self.doctor.tick()
        tv = json.loads(self.box.args("broadcast")[-1][0])["checks"][2]
        self.assertEqual(tv["state"], "ok")
        self.clock.sleep(601)
        self.assertIsNone(self.test.state())


if __name__ == "__main__":
    unittest.main()
