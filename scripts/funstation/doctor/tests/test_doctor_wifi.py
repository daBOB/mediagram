import unittest

from tests.doctor_test_case import DoctorCase

WIFI_FIXES = ("nmcli_connect", "radio_cycle", "reload_driver")


class DoctorWifiTest(DoctorCase):
    def test_router_silent_says_so(self):
        self.box.out["gateway_answers"] = False
        self.doctor.tick()
        self.assertEqual(self.line("wifi")["summary"], "Connected, but the router is not answering")

    def test_router_check_failing_runs_no_wifi_fix(self):
        self.box.out["gateway_answers"] = None
        self.ticks(40)  # 20 minutes
        self.assertEqual(sum(self.box.count(f) for f in WIFI_FIXES), 0)
        self.assertEqual(self.line("wifi")["state"], "unknown")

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


if __name__ == "__main__":
    unittest.main()
