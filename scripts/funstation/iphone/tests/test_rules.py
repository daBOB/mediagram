"""When the service installs, re-signs or asks for pairing, and how it reads Spieltisch's heartbeat."""
import unittest

from funstation_iphone.rules import FRESH_MS, RETRY_S, Heartbeat, Known, Plug, Seen, due, read_heartbeat, to_pair

NOW = 1_765_000_000
CLOSED = Heartbeat(guide_open=False, night=False)
GUIDE = Heartbeat(guide_open=True, night=True)
NIGHT = Heartbeat(guide_open=False, night=True)
ANNA = {"A": Known(name="Annas iPhone", signed_at=NOW - 86400, failures=0)}


class DueTest(unittest.TestCase):
    def test_unknown_device_without_guide_is_left_alone(self):
        self.assertEqual(due(NOW, [Seen("A", True)], {}, CLOSED, Plug()), [])
        self.assertEqual(due(NOW, [Seen("A", True)], {}, NIGHT, Plug()), [])
        self.assertEqual(to_pair([Seen("A", False)], CLOSED), [])

    def test_unknown_paired_device_with_guide_is_installed(self):
        self.assertEqual(due(NOW, [Seen("A", True)], {}, GUIDE, Plug()), ["A"])

    def test_unpaired_device_is_asked_to_pair_not_installed(self):
        self.assertEqual(due(NOW, [Seen("A", False)], {}, GUIDE, Plug()), [])
        self.assertEqual(to_pair([Seen("A", False), Seen("B", True)], GUIDE), ["A"])

    def test_known_device_is_resigned_once_per_plug_in(self):
        plug = Plug()
        self.assertEqual(due(NOW, [Seen("A", True)], ANNA, CLOSED, plug), ["A"])
        plug.signed.add("A")
        self.assertEqual(due(NOW, [Seen("A", True)], ANNA, CLOSED, plug), [])
        plug.forget_gone(set())
        self.assertEqual(due(NOW, [Seen("A", True)], ANNA, CLOSED, plug), ["A"])

    def test_resign_waits_while_night_runs(self):
        self.assertEqual(due(NOW, [Seen("A", True)], ANNA, NIGHT, Plug()), [])
        self.assertEqual(due(NOW, [Seen("A", True)], ANNA, GUIDE, Plug()), ["A"])

    def test_failed_install_waits_before_retry(self):
        plug = Plug(failed_at={"A": NOW - (RETRY_S - 1)})
        self.assertEqual(due(NOW, [Seen("A", True)], ANNA, CLOSED, plug), [])
        plug.failed_at["A"] = NOW - RETRY_S
        self.assertEqual(due(NOW, [Seen("A", True)], ANNA, CLOSED, plug), ["A"])

    def test_unplugging_forgets_a_failure(self):
        plug = Plug(failed_at={"A": NOW - 1}, signed={"B"}, opened={"A", "B"})
        plug.forget_gone({"B"})
        self.assertEqual(plug.failed_at, {})
        self.assertEqual(plug.signed, {"B"})
        self.assertEqual(plug.opened, {"B"})

    def test_several_devices_keep_cable_order(self):
        usb = [Seen("B", True), Seen("A", True)]
        self.assertEqual(due(NOW, usb, ANNA, GUIDE, Plug()), ["B", "A"])


class HeartbeatTest(unittest.TestCase):
    def test_fresh_heartbeat_reads_guide_and_night(self):
        self.assertEqual(read_heartbeat(b'{"at": 1000, "guide": true}', 1000 + FRESH_MS - 1), GUIDE)
        self.assertEqual(read_heartbeat(b'{"at": 1000, "guide": false}', 1000), NIGHT)

    def test_stale_heartbeat_closes_guide_and_ends_night(self):
        self.assertEqual(read_heartbeat(b'{"at": 1000, "guide": true}', 1000 + FRESH_MS + 1), CLOSED)
        # a time far ahead of the clock must not keep a night running forever
        self.assertEqual(read_heartbeat(b'{"at": 9999999999999, "guide": true}', 1000), CLOSED)

    def test_bad_heartbeats_read_as_closed(self):
        for raw in (None, b"x" * 300, b"{", b'{"at":"1","guide":1}', b"[1, 2]", b"\xff\xfe\x00",
                    b'{"at": true, "guide": true}', b'{"at": 1000}'):
            with self.subTest(raw=raw):
                self.assertEqual(read_heartbeat(raw, 1000), CLOSED)


if __name__ == "__main__":
    unittest.main()
