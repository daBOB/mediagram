import json
import unittest

from tests.doctor_test_case import DoctorCase
from tests.fake_box import fixture


class SoundTestTest(DoctorCase):
    def setUp(self):
        super().setUp()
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
        entry = self.history()[0]
        self.assertEqual((entry.did, entry.auto), ("Restarted Android", False))

    def test_empty_dumpsys_runs_no_fix(self):
        self.box.out["audio_flinger"] = ""
        self.test.start("k3x9")
        state = self.test.state()
        self.assertEqual((state["phase"], state["failed_step"], state["box_ok"]), ("done", None, None))
        self.assertTrue(state["verdict"].startswith("Can't read Android's sound right now"))
        self.assertEqual((self.box.count("session_stop"), self.box.count("suspend_toggle")), (0, 0))
        self.assertEqual(self.line("tv-sound")["state"], "unknown")

    def test_idle_mixer_without_stuck_signs_restarts_nothing(self):
        # The page plays the tone itself: a person who left it leaves Android's mixer idle.
        self.box.out["audio_flinger"] = fixture("audio-flinger-idle.txt")
        self.test.start("k3x9")
        state = self.test.state()
        self.assertEqual((state["phase"], state["failed_step"]), ("done", "android"))
        self.assertTrue(state["verdict"].startswith("The tone didn't reach Android's sound mixer"))
        self.assertEqual((self.box.count("session_stop"), self.box.count("suspend_toggle")), (0, 0))

    def test_heard_says_sound_works_then_clears(self):
        self.test.start("k3x9")
        self.assertFalse(self.test.on_heard("other", True))
        self.test.on_heard("k3x9", True)
        self.assertEqual(self.test.state()["verdict"], "Sound works")
        self.doctor.tick()
        tv = self.line("tv-sound")
        self.assertEqual(tv["state"], "ok")
        self.clock.sleep(601)
        self.assertIsNone(self.test.state())


if __name__ == "__main__":
    unittest.main()
