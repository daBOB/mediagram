import unittest
from array import array
from pathlib import Path

from funstation_doctor.readings import (
    audio_stuck_signs,
    ethernet_connected,
    front_is_android,
    has_android_stream,
    hal_registered,
    hdmi_sink_name,
    mixer_threads,
    peak_db,
    router_answers,
    top_package,
    wifi_drops,
    wifi_connected,
    wifi_link,
)

FIXTURES = Path(__file__).parent / "fixtures"
SINKS = ("50\talsa_output.pci-0000_00_1f.3.analog-stereo\tPipeWire\ts32le 2ch 48000Hz\tRUNNING\n"
         "51\talsa_output.pci-0000_01_00.1.hdmi-stereo-extra1\tPipeWire\ts32le 2ch 48000Hz\tSUSPENDED\n"
         "52\talsa_output.pci-0000_01_00.1.hdmi-stereo\tPipeWire\ts32le 2ch 48000Hz\tRUNNING\n")


def fixture(name):
    return (FIXTURES / name).read_text()


def thread(name, standby, last_write_ms, blocked):
    return (f"Output thread 0x7f, name {name}, tid 1, type 0 (MIXER):\n  Standby: {standby}\n"
            f"  Last write occurred (msecs): {last_write_ms}\n  Blocked in write: {blocked}\n")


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

    def test_old_write_on_another_thread_is_not_stuck(self):
        text = thread("AudioOut_D", "no", 20, "yes") + thread("AudioOut_1", "no", 99999, "no")
        signs = audio_stuck_signs(mixer_threads(text), "")
        self.assertTrue(signs.blocked)
        self.assertFalse(signs.old_write)
        self.assertFalse(signs.all_three)

    def test_blocked_thread_with_old_write_among_many_is_stuck(self):
        text = thread("AudioOut_1", "yes", 5, "no") + thread("AudioOut_D", "yes", 79604470, "yes")
        self.assertTrue(audio_stuck_signs(mixer_threads(text), "").all_three)

    def test_other_sections_do_not_corrupt_threads(self):
        text = (
            thread("AudioOut_D", "yes", 40000, "yes")
            + "Input thread 0x7f, name AudioIn_D, tid 9, type 1 (RECORD):\n"
            + "  Standby: no\n  Last write occurred (msecs): 1\n  Blocked in write: no\n"
            + "Clients:\n  Standby: no\n"
        )
        threads = mixer_threads(text)
        self.assertEqual([t.name for t in threads], ["AudioOut_D"])
        self.assertEqual((threads[0].blocked, threads[0].last_write_ms, threads[0].standby), (True, 40000, True))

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

    def test_wifi_connected(self):
        self.assertTrue(wifi_connected("p2p-dev-wlan0:wifi-p2p:disconnected\nwlan0:wifi:connected\n"))
        self.assertFalse(wifi_connected("wlan0:wifi:connecting (getting IP configuration)\n"))
        self.assertFalse(wifi_connected("enp3s0:ethernet:connected\n"))

    def test_android_stream(self):
        self.assertTrue(has_android_stream(fixture("sink-inputs-waydroid.txt")))
        self.assertFalse(has_android_stream(""))

    def test_router_ignoring_ping_but_answering_arp_answers(self):
        self.assertIs(router_answers(1, "192.168.0.1 lladdr 86:8a:20:b8:fe:74 router REACHABLE\n"), True)
        self.assertIs(router_answers(1, "192.168.0.1 lladdr 86:8a:20:b8:fe:74 STALE\n"), True)

    def test_router_silent_on_ping_and_arp(self):
        self.assertIs(router_answers(1, "192.168.0.1 FAILED\n"), False)
        self.assertIs(router_answers(1, "192.168.0.1 INCOMPLETE\n"), False)
        self.assertIs(router_answers(1, ""), False)  # no neighbour entry at all

    def test_router_check_that_failed_is_unknown(self):
        self.assertIs(router_answers(0, None), True)
        self.assertIsNone(router_answers(2, "192.168.0.1 FAILED\n"))  # ping's own error
        self.assertIsNone(router_answers(None, "192.168.0.1 FAILED\n"))  # ping missing or hung
        self.assertIsNone(router_answers(1, None))  # ip neigh failed

    def test_peak_db(self):
        self.assertAlmostEqual(peak_db(array("h", [0, 16384, -8192, 0]).tobytes()), -6.02, delta=0.01)
        self.assertEqual(peak_db(bytes(8)), float("-inf"))


    def test_top_package(self):
        text = "  topResumedActivity=ActivityRecord{6c1f2a0 u0 com.mediagram.android/.MainActivity t14}\n"
        self.assertEqual(top_package(text), "com.mediagram.android")
        self.assertIsNone(top_package(""))

    def test_hdmi_sink_prefers_the_running_one(self):
        self.assertEqual(hdmi_sink_name(SINKS), "alsa_output.pci-0000_01_00.1.hdmi-stereo")
        self.assertEqual(hdmi_sink_name(SINKS.splitlines()[1]), "alsa_output.pci-0000_01_00.1.hdmi-stereo-extra1")
        self.assertIsNone(hdmi_sink_name(SINKS.splitlines()[0]))

    def test_front_window(self):
        self.assertIs(front_is_android("js: funstation-doctor-front: Waydroid\n"), True)
        self.assertIs(front_is_android("js: funstation-doctor-front: org.kde.plasmashell\n"), False)
        self.assertIsNone(front_is_android("kwin: something else\n"))


if __name__ == "__main__":
    unittest.main()
