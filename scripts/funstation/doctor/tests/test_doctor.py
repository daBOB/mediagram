import json
import tempfile
import unittest
from pathlib import Path

from funstation_doctor.doctor import Doctor
from funstation_doctor.status import History
from tests.fake_box import FakeBox, FakeClock, fixture

NEAR_MISS = "Android's sound looked stuck, but its stream is still connected"
WIFI_FIXES = ("nmcli_connect", "radio_cycle", "reload_driver")


class DoctorTest(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.state_dir = Path(tmp.name)
        self.box = FakeBox()
        self.clock = FakeClock()
        self.doctor = Doctor(self.box, self.clock, self.state_dir)

    def ticks(self, n):
        for _ in range(n):
            self.doctor.tick()
            self.clock.sleep(30)

    def stuck(self):
        self.box.out.update(audio_flinger=fixture("audio-flinger-stuck.txt"), sink_inputs="")

    def status(self):
        return json.loads(self.box.args("broadcast")[-1][0])

    def line(self, check_id):
        return next(c for c in self.status()["checks"] if c["id"] == check_id)

    def history(self):
        return History(self.state_dir / "history.json").entries()

    def test_deadlock_restarts_once(self):
        self.stuck()
        self.ticks(2)
        self.assertEqual(self.box.count("session_stop"), 1)
        self.assertEqual(self.box.count("session_restart"), 1)
        self.assertTrue(any(e.auto and e.did == "Restarted Android" for e in self.history()))
        self.assertEqual(self.box.args("bring_android"), [("com.mediagram.android",)])
        # An automatic restart never takes over the screen.
        self.assertEqual(self.box.count("open_troubleshooting"), 0)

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
        self.assertEqual(sum(e.what.startswith(NEAR_MISS) for e in self.history()), 1)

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

    def test_router_silent_says_so(self):
        self.box.out["gateway_answers"] = False
        self.doctor.tick()
        self.assertEqual(self.line("wifi")["summary"], "Connected, but the router is not answering")

    def test_good_wifi_says_signal_and_drops(self):
        self.doctor.tick()
        wifi = self.line("wifi")
        self.assertEqual((wifi["state"], wifi["summary"]), ("ok", "Good signal (-56 dBm), no drops today"))
        self.assertEqual(wifi["details"], ["HOMELAB · 5220 MHz"])

    def test_cable_skips_wifi(self):
        self.box.out["nmcli_devices"] = "eth0:ethernet:connected\n"
        self.ticks(10)
        self.assertEqual(self.line("wifi")["state"], "skipped")
        self.assertEqual(sum(self.box.count(f) for f in WIFI_FIXES), 0)

    def test_wifi_outage_logs_two_entries(self):
        self.box.out["nmcli_devices"] = "wlan0:wifi:disconnected\n"
        self.ticks(240)  # two hours
        self.assertGreaterEqual(sum(self.box.count(f) for f in WIFI_FIXES), 5)
        wifi = [e for e in self.history() if e.check == "wifi"]
        self.assertEqual([(e.did, e.worked) for e in wifi], [("Reconnected Wi-Fi", None)])
        self.box.out["nmcli_devices"] = "wlan0:wifi:connected\n"
        self.doctor.tick()
        wifi = [e for e in self.history() if e.check == "wifi"]
        self.assertEqual(len(wifi), 2)
        self.assertIs(wifi[0].worked, True)
        self.assertNotEqual(wifi[0].did, "Reconnected Wi-Fi")  # the last step tried, a later one

    def test_next_outage_starts_again_with_reconnect(self):
        self.box.out["nmcli_devices"] = "wlan0:wifi:disconnected\n"
        self.ticks(40)
        self.box.out["nmcli_devices"] = "wlan0:wifi:connected\n"
        self.ticks(2)
        self.box.calls.clear()
        self.box.out["nmcli_devices"] = "wlan0:wifi:disconnected\n"
        self.ticks(3)  # 0, 30, 60 seconds down
        self.assertEqual([c[0] for c in self.box.calls if c[0] in WIFI_FIXES], ["nmcli_connect"])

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

    def test_undeletable_request_runs_once(self):
        name = "1796500000000-fix-android-sound"
        self.box.requests[name] = ""
        self.box.undeletable.add(name)
        for _ in range(5):
            self.doctor.poll()
            self.clock.sleep(2)
        self.assertEqual(self.box.count("session_restart"), 1)

    def test_broadcast_carries_contract_json(self):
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
