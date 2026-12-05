import json
import unittest

from funstation_doctor.doctor import Doctor
from tests.doctor_test_case import DoctorCase
from tests.fake_box import fixture

NEAR_MISS = "Android's sound looked stuck, but its stream is still connected"


class DoctorTest(DoctorCase):
    def test_deadlock_restarts_once(self):
        self.stuck()
        self.ticks(2)
        self.assertEqual(self.box.count("session_stop"), 1)
        self.assertEqual(self.box.count("session_restart"), 1)
        self.assertTrue(any(e.auto and e.did == "Restarted Android" for e in self.history()))
        self.assertEqual(self.box.args("bring_android"), [("com.mediagram.android",)])
        # An automatic restart never takes over the screen.
        self.assertEqual(self.box.count("open_troubleshooting"), 0)

    def test_three_failed_restarts_then_needs_you(self):
        self.stuck()
        self.ticks(90)  # about 45 minutes, stuck all along
        restarts = sorted(e.at for e in self.history() if e.did == "Restarted Android")
        self.assertEqual(self.box.count("session_stop"), 3)
        self.assertEqual(len(restarts), 3)
        self.assertTrue(all(b - a >= 600 for a, b in zip(restarts, restarts[1:])))
        self.assertEqual(self.line("android-sound")["state"], "needs-you")

    def test_restart_is_recorded_before_it_runs(self):
        saved = []
        self.box.session_stop = lambda: saved.append(json.loads((self.state_dir / "policies.json").read_text()))
        self.stuck()
        self.ticks(2)
        self.assertEqual(len(saved), 1)
        self.assertIsNotNone(saved[0]["android"]["last_restart"])
        self.assertIs(saved[0]["android"]["awaiting_result"], True)

    def test_empty_reading_never_restarts(self):
        self.box.out.update(audio_flinger="", sink_inputs="")
        self.ticks(10)
        self.assertEqual(self.box.count("session_stop"), 0)
        self.assertEqual(self.line("android-sound")["state"], "unknown")

    def test_failed_pactl_is_unknown(self):
        self.box.out.update(audio_flinger=fixture("audio-flinger-stuck.txt"), sink_inputs=None)
        self.ticks(10)
        self.assertEqual(self.box.count("session_stop"), 0)
        self.assertEqual(self.line("android-sound")["state"], "unknown")

    def test_playing_never_restarts(self):
        self.ticks(10)
        self.assertEqual(self.box.count("session_stop"), 0)
        self.assertEqual(self.line("android-sound")["state"], "ok")

    def test_near_miss_logged_once(self):
        self.box.out["audio_flinger"] = fixture("audio-flinger-stuck.txt")
        self.ticks(5)
        self.assertEqual(self.box.count("session_stop"), 0)
        # The page shows "what — did", so the outcome reads on from the sentence before it.
        self.assertEqual([e.did for e in self.history() if e.what == NEAR_MISS], ["no restart"])

    def test_extra_check_does_not_count_as_second_reading(self):
        self.stuck()
        self.doctor.tick()
        self.clock.sleep(5)
        self.box.requests["1796500000005-check"] = ""
        self.doctor.poll()
        self.assertEqual(self.box.count("session_stop"), 0)
        self.clock.sleep(25)
        self.doctor.tick()
        self.assertEqual(self.box.count("session_stop"), 1)

    def test_restart_limits_survive_a_doctor_restart(self):
        self.stuck()
        self.doctor.tick()
        self.clock.sleep(30)
        Doctor(self.box, self.clock, self.state_dir).tick()
        self.assertEqual(self.box.count("session_stop"), 1)

    def test_manual_restart_reopens_page(self):
        self.box.requests["1796500000000-fix-android-sound"] = ""
        self.doctor.poll()
        self.assertEqual(self.box.count("session_restart"), 1)
        self.assertEqual(self.box.count("open_troubleshooting"), 1)
        names = [c[0] for c in self.box.calls]
        self.assertLess(names.index("session_restart"), names.index("open_troubleshooting"))
        self.assertEqual([(e.did, e.auto) for e in self.history()], [("Restarted Android", False)])
        fixing = json.loads(self.box.args("broadcast")[0][0])["checks"][0]
        self.assertEqual((fixing["state"], fixing["summary"], fixing["fix"]), ("fixing", "Restarting Android", None))

    def test_second_restart_press_during_the_first_runs_no_second_restart(self):
        def pressed_again():
            self.clock.sleep(0.4)
            self.box.requests[f"{int(self.clock.now() * 1000)}-fix-android-sound"] = ""
        self.box.requests["1796500000000-fix-android-sound"] = ""
        self.box.session_stop = pressed_again
        self.doctor.poll()
        self.clock.sleep(2)
        self.doctor.poll()
        self.assertEqual(self.box.count("session_restart"), 1)
        self.assertEqual(self.box.requests, {})

    def test_clock_set_back_after_a_restart_still_takes_the_next_press(self):
        self.box.requests["1796500000000-fix-android-sound"] = ""
        self.doctor.poll()
        self.clock.t -= 3600
        self.box.requests[f"{int(self.clock.now() * 1000)}-fix-android-sound"] = ""
        self.doctor.poll()
        self.assertEqual(self.box.count("session_restart"), 2)

    def test_restart_with_no_reading_afterwards_has_no_outcome(self):
        # Empty dumpsys, then a failed pactl: neither says the restart worked.
        self.box.out["audio_flinger"] = ""
        self.box.requests["1796500000000-fix-android-sound"] = ""
        self.doctor.poll()
        self.box.out.update(audio_flinger=fixture("audio-flinger-playing.txt"), sink_inputs=None)
        self.clock.sleep(30)
        self.box.requests[f"{int(self.clock.now() * 1000)}-fix-android-sound"] = ""
        self.doctor.poll()
        self.assertEqual([e.worked for e in self.history()], [None, None])

    def test_request_older_than_a_minute_is_dropped(self):
        # Left over from before a reboot: must not restart Android or start a test out of nowhere.
        self.box.requests.update({"1796499939000-fix-android-sound": "", "1796499939001-sound-test": "k3x9"})
        self.doctor.poll()
        self.assertEqual(self.box.requests, {})
        self.assertEqual((self.box.count("session_restart"), self.box.count("capture_monitor")), (0, 0))
        self.assertEqual(self.history(), [])
        self.box.requests.update({"1796499939000-fix-android-sound": "", "1796500000000-fix-android-sound": ""})
        self.doctor.poll()
        self.assertEqual(self.box.count("session_restart"), 1)

    def test_undeletable_request_runs_once(self):
        name = "1796500000000-fix-android-sound"
        self.box.requests[name] = ""
        self.box.undeletable.add(name)
        for _ in range(5):
            self.doctor.poll()
            self.clock.sleep(2)
        self.assertEqual(self.box.count("session_restart"), 1)

    def test_broadcast_carries_the_three_checks_in_order(self):
        self.doctor.tick()
        status = self.status()
        self.assertEqual([c["id"] for c in status["checks"]], ["android-sound", "wifi", "tv-sound"])
        self.assertEqual(status["version"], 1)

    def test_broadcasts_only_on_change_or_every_ten_minutes(self):
        self.ticks(3)
        self.assertEqual(self.box.count("broadcast"), 1)
        self.clock.sleep(600)
        self.doctor.tick()
        self.assertEqual(self.box.count("broadcast"), 2)
        self.stuck()
        self.doctor.tick()
        self.assertEqual(self.box.count("broadcast"), 3)


if __name__ == "__main__":
    unittest.main()
