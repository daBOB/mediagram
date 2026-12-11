"""Days left, the lobby line, the guide's steps, the status JSON and the device store."""
import json
import tempfile
import unittest
from pathlib import Path

from funstation_iphone.rules import Known, Plug, Seen
from funstation_iphone.status import days_left, guide, problem, status_json
from funstation_iphone.store import Store

DAY = 86400
NOW = 1_765_000_000


def anna(days_ago: float, failures: int = 0) -> dict[str, Known]:
    return {"A": Known(name="Annas iPhone", signed_at=int(NOW - days_ago * DAY), failures=failures)}


class DaysTest(unittest.TestCase):
    def test_a_years_install_is_not_asked_to_plug_in_after_a_week(self):
        known = {"A": Known(name="Annas iPhone", signed_at=int(NOW - 8 * DAY), failures=0, days=365)}
        self.assertIsNone(problem(True, known, NOW))
        status = json.loads(status_json(NOW, True, None, known))
        self.assertEqual(status["devices"], [{"name": "Annas iPhone", "days_left": 357, "plug_in": False}])
        # the same phone under the free Apple ID's seven days has run out
        week = {"A": Known(name="Annas iPhone", signed_at=int(NOW - 8 * DAY), failures=0)}
        self.assertEqual(problem(True, week, NOW), "Annas iPhone ist abgelaufen – einstecken")

    def test_days_left(self):
        self.assertEqual(days_left(NOW, NOW), 7)
        self.assertEqual(days_left(NOW - 5 * DAY, NOW), 2)
        self.assertEqual(days_left(NOW - 8 * DAY, NOW), -1)
        # under a day left is still a day, not "expired"
        self.assertEqual(days_left(NOW - 6 * DAY - 1, NOW), 1)
        self.assertEqual(days_left(NOW - 7 * DAY, NOW), 0)
        # an install under the paid developer membership lasts a year
        self.assertEqual(days_left(NOW - 7 * DAY, NOW, 365), 358)
        self.assertEqual(days_left(NOW - 364 * DAY, NOW, 365), 1)


class ProblemTest(unittest.TestCase):
    def test_signed_out_wins(self):
        self.assertEqual(problem(False, anna(6.5), NOW), "Apple-ID abgemeldet")

    def test_signed_out_without_devices_stays_out_of_the_lobby(self):
        self.assertIsNone(problem(False, {}, NOW))

    def test_signed_out_with_only_retired_devices_stays_out_of_the_lobby(self):
        self.assertIsNone(problem(False, anna(15), NOW))
        self.assertEqual(problem(False, anna(13), NOW), "Apple-ID abgemeldet")

    def test_running_out(self):
        self.assertEqual(problem(True, anna(6.5), NOW), "Annas iPhone läuft morgen ab – einstecken")
        self.assertEqual(problem(True, anna(7.5), NOW), "Annas iPhone ist abgelaufen – einstecken")
        self.assertIsNone(problem(True, anna(1), NOW))

    def test_long_expired_device_stops_nagging(self):
        self.assertIsNone(problem(True, anna(15), NOW))

    def test_three_failures_reach_the_lobby(self):
        self.assertEqual(problem(True, anna(1, failures=3), NOW), "Annas iPhone lässt sich nicht aktualisieren")
        self.assertIsNone(problem(True, anna(1, failures=2), NOW))


class GuideTest(unittest.TestCase):
    def test_guide_steps(self):
        self.assertEqual(guide(None, None, Plug(), None, None, None)["steps"], ["working", "todo", "todo", "todo"])
        self.assertEqual(guide(Seen("A", False), None, Plug(), None, None, None)["steps"],
                         ["working", "todo", "todo", "todo"])
        self.assertEqual(guide(Seen("A", True), "Annas iPhone", Plug(), "A", None, None)["steps"],
                         ["done", "working", "todo", "todo"])
        signed = Plug(signed={"A"})
        self.assertEqual(guide(Seen("A", True), "Annas iPhone", signed, None, True, None)["steps"],
                         ["done", "done", "done", "todo"])
        self.assertEqual(guide(Seen("A", True), "Annas iPhone", signed, None, False, None)["steps"],
                         ["done", "done", "todo", "todo"])
        # Spieltisch running on the phone: iOS starts it only once the developer is trusted
        opened = Plug(signed={"A"}, opened={"A"})
        self.assertEqual(guide(Seen("A", True), "Annas iPhone", opened, None, True, None)["steps"],
                         ["done", "done", "done", "done"])

    def test_guide_carries_name_and_error(self):
        g = guide(Seen("A", True), "Annas iPhone", Plug(), None, None, "Kein iPhone gefunden")
        self.assertEqual(g, {"name": "Annas iPhone", "steps": ["done", "todo", "todo", "todo"],
                             "error": "Kein iPhone gefunden"})


class StatusJsonTest(unittest.TestCase):
    def test_status_json_shape(self):
        known = {**anna(5), "B": Known(name="iPad (Malen)", signed_at=NOW, failures=0)}
        out = json.loads(status_json(NOW, True, None, known))
        self.assertEqual(list(out), ["version", "at", "signed_in", "new_device", "new_ipad", "guide", "devices", "problem"])
        self.assertFalse(out["new_device"])
        self.assertFalse(out["new_ipad"])
        self.assertTrue(json.loads(status_json(NOW, True, None, known, True, True))["new_ipad"])
        self.assertTrue(json.loads(status_json(NOW, True, None, known, new_device=True))["new_device"])
        self.assertEqual(out["version"], 1)
        self.assertEqual(out["at"], NOW)
        self.assertEqual(out["devices"], [
            {"name": "Annas iPhone", "days_left": 2, "plug_in": True},
            {"name": "iPad (Malen)", "days_left": 7, "plug_in": False},
        ])
        self.assertIsNone(out["problem"])

    def test_umlauts_stay_readable(self):
        self.assertIn("läuft", status_json(NOW, True, None, anna(6.5)))


class StoreTest(unittest.TestCase):
    def test_store_round_trip_and_broken_file(self):
        with tempfile.TemporaryDirectory() as d:
            store = Store(Path(d) / "state" / "devices.json")
            self.assertEqual(store.load(), {})
            store.save(anna(1, failures=2))
            self.assertEqual(store.load(), anna(1, failures=2))
            store.path.write_text("{broken", encoding="utf-8")
            self.assertEqual(store.load(), {})
            store.path.write_text('{"A": {"name": 1}}', encoding="utf-8")
            self.assertEqual(store.load(), {})


if __name__ == "__main__":
    unittest.main()
