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

    def answer(self, yes, test_id="k3x9"):
        """An answer pressed now, after the question it answers was asked."""
        return self.test.on_heard(test_id, yes, int(self.clock.now() * 1000))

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
        self.assertTrue(self.answer(False))
        self.assertEqual(self.test.state()["phase"], "heard?")
        self.answer(False)
        state = self.test.state()
        self.assertEqual(self.box.count("suspend_toggle"), 1)
        self.assertIs(state["retried"], True)
        self.assertTrue(state["verdict"].startswith("The box is sending sound"))
        self.assertEqual(self.phases(), ["measuring", "play", "heard?", "measuring", "play", "heard?", "done"])

    def test_a_second_no_sound_press_waits_for_the_question_again(self):
        # Pressed twice 0.4 s apart: the second press was made before the question was asked again.
        self.test.start("k3x9")
        at = int(self.clock.now() * 1000) + 1000
        self.box.requests.update({f"{at}-heard-no": "k3x9", f"{at + 400}-heard-no": "k3x9"})
        self.clock.sleep(1.5)
        self.doctor.poll()
        state = self.test.state()
        self.assertEqual((state["phase"], state["retried"], state["verdict"]), ("heard?", True, None))
        self.assertEqual(self.box.count("suspend_toggle"), 1)
        self.clock.sleep(1)
        self.box.requests[f"{int(self.clock.now() * 1000)}-heard-yes"] = "k3x9"
        self.doctor.poll()
        self.assertEqual(self.test.state()["verdict"], "Sound works")

    def test_stuck_mixer_restarts_android_and_reopens_page(self):
        self.box.out.update(audio_flinger=fixture("audio-flinger-stuck.txt"),
                            sink_inputs=fixture("sink-inputs-none.txt"))
        self.test.start("k3x9")
        self.assertEqual(self.test.state()["failed_step"], "android")
        self.assertEqual(self.box.count("session_restart"), 1)
        self.assertEqual(self.box.count("open_troubleshooting"), 1)
        entry = self.history()[0]
        self.assertEqual((entry.did, entry.auto), ("Restarted Android", False))

    def test_stuck_mixer_with_its_stream_connected_sends_a_fresh_signal(self):
        # Blocked with an old write, but Android's stream is still in PipeWire: not the deadlock a restart fixes.
        self.box.out["audio_flinger"] = fixture("audio-flinger-stuck.txt")
        self.test.start("k3x9")
        state = self.test.state()
        self.assertEqual((state["failed_step"], state["phase"]), ("hdmi", "done"))
        self.assertEqual((self.box.count("session_restart"), self.box.count("suspend_toggle")), (0, 1))
        self.assertTrue(state["verdict"].startswith("Android's sound didn't reach the HDMI output"))

    def test_hdmi_volume_is_recorded_with_the_level(self):
        self.box.out["sink_volume"] = 65
        with self.assertLogs("funstation_doctor.sound_test", "INFO") as logs:
            self.test.start("k3x9")
        self.answer(True)
        self.doctor.tick()
        self.assertEqual(self.line("tv-sound")["details"], ["Peak level -20 dB", "HDMI volume 65 %"])
        self.assertTrue(any("HDMI volume 65 %" in m for m in logs.output), logs.output)

    def test_a_failure_mid_test_ends_it_unknown(self):
        def hung():
            raise RuntimeError("dumpsys hung")
        self.box.audio_flinger = hung
        with self.assertLogs("funstation_doctor.sound_test", "ERROR"):
            self.test.start("k3x9")
        state = self.test.state()
        self.assertEqual(state["phase"], "done")
        self.assertTrue(state["verdict"].startswith("The sound test couldn't finish"))
        self.assertEqual(self.line("tv-sound")["state"], "unknown")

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
        self.assertFalse(self.answer(True, "other"))
        self.answer(True)
        self.assertEqual(self.test.state()["verdict"], "Sound works")
        self.doctor.tick()
        tv = self.line("tv-sound")
        self.assertEqual(tv["state"], "ok")
        self.clock.sleep(601)
        self.assertIsNone(self.test.state())


if __name__ == "__main__":
    unittest.main()
