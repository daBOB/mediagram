import unittest
from array import array
from pathlib import Path

from funstation_doctor.readings import (
    audio_stuck_signs,
    ethernet_connected,
    hal_registered,
    mixer_threads,
    peak_db,
    wifi_drops,
    wifi_link,
)

FIXTURES = Path(__file__).parent / "fixtures"


def fixture(name):
    return (FIXTURES / name).read_text()


class ReadingsTest(unittest.TestCase):
    def test_stuck_is_stuck(self):
        threads = mixer_threads(fixture("audio-flinger-stuck.txt"))
        self.assertEqual(threads[0].last_write_ms, 79604470)
        signs = audio_stuck_signs(threads, fixture("sink-inputs-none.txt"))
        self.assertIs(signs.all_three, True)

    def test_playing_is_not_stuck(self):
        threads = mixer_threads(fixture("audio-flinger-playing.txt"))
        signs = audio_stuck_signs(threads, fixture("sink-inputs-waydroid.txt"))
        self.assertTrue(signs.blocked)
        self.assertFalse(signs.old_write)
        self.assertFalse(signs.no_stream)
        self.assertFalse(signs.all_three)

    def test_idle_is_not_stuck(self):
        threads = mixer_threads(fixture("audio-flinger-idle.txt"))
        self.assertTrue(threads[0].standby)
        signs = audio_stuck_signs(threads, "")
        self.assertFalse(signs.blocked)
        self.assertFalse(signs.all_three)

    def test_empty_dumpsys_is_unknown(self):
        self.assertEqual(mixer_threads(""), [])
        signs = audio_stuck_signs([], "")
        self.assertFalse(signs.readable)
        self.assertFalse(signs.all_three)

    def test_hal_registration(self):
        self.assertIs(hal_registered(fixture("lshal-registered.txt")), True)
        self.assertIs(hal_registered(fixture("lshal-hung.txt")), False)
        self.assertIsNone(hal_registered(""))

    def test_wifi_signal(self):
        link = wifi_link(fixture("iw-link-signal.txt"))
        self.assertEqual(link.signal_dbm, -56)
        self.assertTrue(link.connected)
        self.assertIsNone(link.ssid)

    def test_wifi_full_and_disconnected(self):
        text = "Connected to aa:bb:cc:dd:ee:ff (on wlan0)\n\tSSID: Home\n\tfreq: 5180\n\tsignal: -60 dBm\n"
        link = wifi_link(text)
        self.assertEqual((link.ssid, link.freq_mhz, link.signal_dbm), ("Home", 5180, -60))
        off = wifi_link("Not connected.\n")
        self.assertFalse(off.connected)
        self.assertIsNone(off.signal_dbm)

    def test_shutdown_is_not_a_drop(self):
        text = fixture("nm-journal-shutdown-and-boot.txt")
        self.assertEqual(wifi_drops(text), 0)
        drop = (
            "Dec 03 04:00:00 funstation NetworkManager[543]: <info>  [1.0] device (wlan0): "
            "state change: activated -> disconnected (reason 'supplicant-disconnect', managed-type: 'full')\n"
        )
        self.assertEqual(wifi_drops(text + drop), 1)

    def test_suspend_is_not_a_drop(self):
        line = "device (wlan0): state change: activated -> deactivating (reason 'sleeping', managed-type: 'full')"
        self.assertEqual(wifi_drops(line), 0)

    def test_ethernet(self):
        self.assertTrue(ethernet_connected("wlan0:wifi:connected\nenp3s0:ethernet:connected\n"))
        self.assertFalse(ethernet_connected("wlan0:wifi:connected\nenp3s0:ethernet:unavailable\n"))
        self.assertFalse(ethernet_connected("enp3s0:ethernet:disconnected\n"))

    def test_peak_db(self):
        self.assertAlmostEqual(peak_db(array("h", [0, 16384, -8192, 0]).tobytes()), -6.02, delta=0.01)
        self.assertEqual(peak_db(bytes(8)), float("-inf"))


if __name__ == "__main__":
    unittest.main()
