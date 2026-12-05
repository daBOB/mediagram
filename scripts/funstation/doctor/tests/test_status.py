import json
import tempfile
import unittest
from pathlib import Path

from funstation_doctor.status import Check, History, HistoryEntry, status_json

FIXTURE = Path(__file__).parent / "fixtures" / "status-example.json"


def entry(at):
    return HistoryEntry(at, "android-sound", "Android's sound was stuck",
                        "Restarted Android", True, True)


class StatusJsonTest(unittest.TestCase):
    def test_example_status_matches_fixture(self):
        checks = [
            Check("android-sound", "ok", "Android's sound is working",
                  ["Last sound written 3 s ago"], "Restart Android"),
            Check("wifi", "ok", "Good signal (-56 dBm), no drops today",
                  ["HOMELAB · 5220 MHz"], "Reconnect Wi-Fi"),
            Check("tv-sound", "unknown", "Run the sound test to check", [],
                  "Send the TV a fresh audio signal"),
        ]
        out = status_json(1796500000, checks, [entry(1796265704)], None)
        expected = json.loads(FIXTURE.read_text(encoding="utf-8"))
        self.assertEqual(json.loads(out), expected)
        self.assertEqual(list(json.loads(out)), list(expected))
        self.assertEqual(list(json.loads(out)["checks"][0]),
                         list(expected["checks"][0]))
        self.assertEqual(list(json.loads(out)["history"][0]),
                         list(expected["history"][0]))


class HistoryTest(unittest.TestCase):
    def setUp(self):
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.path = Path(self.dir.name) / "nested" / "history.json"

    def test_history_caps_at_20(self):
        h = History(self.path)
        for i in range(25):
            h.add(entry(i))
        got = h.entries()
        self.assertEqual(len(got), 20)
        self.assertEqual([e.at for e in got], list(range(24, 4, -1)))
        self.assertFalse(self.path.with_name("history.json.tmp").exists())

    def test_broken_history_is_empty(self):
        self.path.parent.mkdir()
        self.path.write_text("{", encoding="utf-8")
        self.assertEqual(History(self.path).entries(), [])

    def test_missing_history_is_empty(self):
        self.assertEqual(History(self.path).entries(), [])
