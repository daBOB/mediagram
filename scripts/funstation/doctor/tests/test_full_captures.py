import unittest
from pathlib import Path

from funstation_doctor.readings import (
    audio_stuck_signs,
    ethernet_connected,
    hal_registered,
    mixer_threads,
    wifi_drops,
    wifi_link,
)

FIXTURES = Path(__file__).parent / "fixtures"


def fixture(name):
    return (FIXTURES / name).read_text()


class FullCapturesTest(unittest.TestCase):
    """Complete outputs captured on funstation 1, idle, six minutes after a boot."""

    def test_idle_dumpsys_has_one_output_thread(self):
        threads = mixer_threads(fixture("audio-flinger-full.txt"))
        self.assertEqual(len(threads), 1)
        self.assertEqual(threads[0].name, "AudioOut_D")
        self.assertIs(threads[0].blocked, False)
        self.assertIs(threads[0].standby, True)
        self.assertEqual(threads[0].last_write_ms, 384426)

    def test_idle_box_is_not_stuck(self):
        threads = mixer_threads(fixture("audio-flinger-full.txt"))
        signs = audio_stuck_signs(threads, fixture("sink-inputs-full.txt"))
        self.assertIs(signs.blocked, False)
        self.assertIs(signs.old_write, False)
        self.assertIs(signs.no_stream, True)
        self.assertIs(signs.readable, True)
        self.assertIs(signs.all_three, False)

    def test_hal_registered_in_full_lshal(self):
        self.assertIs(hal_registered(fixture("lshal-full.txt")), True)

    def test_wifi_link_full(self):
        link = wifi_link(fixture("iw-link-full.txt"))
        self.assertIs(link.connected, True)
        self.assertEqual(link.ssid, "HOMELAB")
        self.assertEqual(link.freq_mhz, 5220)
        self.assertEqual(link.signal_dbm, -41)

    def test_ethernet_unavailable_is_not_connected(self):
        self.assertIs(ethernet_connected(fixture("nmcli-devices-full.txt")), False)

    def test_shutdown_and_boot_in_24h_journal_is_not_a_drop(self):
        self.assertEqual(wifi_drops(fixture("nm-journal-24h-full.txt")), 0)
