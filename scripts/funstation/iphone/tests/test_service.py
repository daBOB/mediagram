"""The service's poll on a fake phone: pairing, installing, re-signing and what it broadcasts."""
import tempfile
import unittest
from pathlib import Path

from funstation_iphone.phone import JUST_REGISTERED, app_in_pidlist, install_error, parse_devmode
from funstation_iphone.rules import Known, Seen
from funstation_iphone.service import Service
from funstation_iphone.store import Store
from tests.fake_phone import FakeClock, FakePhone


class ServiceCase(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.store = Store(Path(tmp.name) / "devices.json")
        self.phone, self.clock = FakePhone(), FakeClock()

    def service(self):
        return Service(self.phone, self.store, Path("/ipa/Spieltisch.ipa"), self.clock)

    def tick(self, svc, seconds=3):
        svc.tick()
        self.clock.sleep(seconds)

    def know_anna(self):
        self.store.save({"A": Known(name="Annas iPhone", signed_at=int(self.clock.now()) - 86400)})


class ServiceTest(ServiceCase):
    def test_charging_phone_is_never_touched(self):
        self.phone.devices = [Seen("A", True)]
        svc = self.service()
        for _ in range(100):
            self.tick(svc)
        self.assertEqual(self.phone.count("install") + self.phone.count("pair"), 0)

    def test_new_phone_is_announced_without_touching_it(self):
        svc = self.service()
        self.phone.devices = [Seen("A", False)]
        self.tick(svc)
        self.assertTrue(self.phone.sent[-1]["new_device"])  # the TV asks; nothing happens until OK
        self.phone.devices = [Seen("A", True)]
        self.tick(svc)
        self.assertTrue(self.phone.sent[-1]["new_device"])
        self.assertEqual(self.phone.count("install") + self.phone.count("pair"), 0)
        self.phone.devices = []
        self.tick(svc)
        self.assertFalse(self.phone.sent[-1]["new_device"])

    def test_new_ipad_is_announced_as_one(self):
        svc = self.service()
        self.phone.devices = [Seen("A", False)]
        self.tick(svc)
        self.assertFalse(self.phone.sent[-1]["new_ipad"])
        self.phone.devices = [Seen("A", False), Seen("B", False)]
        self.tick(svc)
        self.assertTrue(self.phone.sent[-1]["new_ipad"])
        self.assertEqual(self.phone.count("install") + self.phone.count("pair"), 0)

    def test_known_phone_is_not_announced(self):
        self.know_anna()
        svc = self.service()
        self.phone.devices = [Seen("A", True)]
        self.tick(svc)
        self.assertFalse(self.phone.sent[-1]["new_device"])

    def test_first_install_tries_again_once_apple_knows_the_phone(self):
        # seen on funstation: the first try registers a new phone and Apple answers 409 for that same try
        answers = [JUST_REGISTERED, None]
        installs = []

        def install(udid, ipa):
            installs.append(self.clock.now())
            return answers.pop(0)

        self.phone.install = install
        svc = self.service()
        self.phone.devices = [Seen("A", True)]
        self.phone.guide_open(self.clock)
        svc.tick()
        self.assertEqual(len(installs), 2)
        self.assertGreaterEqual(installs[1] - installs[0], 10)
        self.assertIn("A", self.store.load())
        self.assertIsNone(self.phone.sent[-1]["guide"]["error"])

    def test_guide_installs_pairs_and_records(self):
        svc = self.service()
        self.phone.guide_open(self.clock)
        self.phone.devices = [Seen("A", False)]
        self.tick(svc)
        self.assertEqual(self.phone.calls.count(("pair", "A")), 1)
        self.phone.devices = [Seen("A", True)]
        self.phone.guide_open(self.clock)
        now = int(self.clock.now())
        self.tick(svc)
        self.assertEqual(self.phone.count("install"), 1)
        self.assertIn(("reveal", "A"), self.phone.calls)
        self.assertEqual(self.store.load(), {"A": Known(name="Annas iPhone", signed_at=now, failures=0)})
        self.assertIn(["done", "working", "todo", "todo"], [s["guide"]["steps"] for s in self.phone.sent if s["guide"]])
        self.assertEqual(self.phone.sent[-1]["guide"]["steps"], ["done", "done", "todo", "todo"])
        self.assertEqual(self.phone.sent[-1]["devices"], [{"name": "Annas iPhone", "days_left": 7, "plug_in": False}])

    def test_an_install_under_the_paid_membership_is_recorded_for_a_year(self):
        svc = self.service()
        self.phone.paid = True
        self.phone.devices = [Seen("A", True)]
        self.phone.guide_open(self.clock)
        self.tick(svc)
        self.assertEqual(self.store.load()["A"].days, 365)
        self.assertEqual(self.phone.sent[-1]["devices"], [{"name": "Annas iPhone", "days_left": 365, "plug_in": False}])

    def test_a_device_list_written_before_the_membership_reads_as_seven_days(self):
        self.store.path.write_text('{"A": {"name": "Annas iPhone", "signed_at": 5, "failures": 0}}', encoding="utf-8")
        self.assertEqual(self.store.load(), {"A": Known(name="Annas iPhone", signed_at=5, failures=0, days=7)})

    def test_ipad_gets_the_drawing_board_app_and_iphone_the_controller(self):
        with tempfile.TemporaryDirectory() as d:
            ipa = Path(d) / "Spieltisch.ipa"
            ipa.touch()
            (Path(d) / "Zeichenbrett.ipa").touch()
            svc = Service(self.phone, self.store, ipa, self.clock)
            self.phone.devices = [Seen("A", True), Seen("B", True)]
            self.phone.guide_open(self.clock)
            self.tick(svc)
            self.phone.guide_open(self.clock)
            self.tick(svc)
        self.assertEqual(sorted(self.phone.installed), [("A", "Spieltisch.ipa"), ("B", "Zeichenbrett.ipa")])

    def test_ipad_without_the_drawing_board_app_gets_the_controller(self):
        svc = self.service()  # /ipa/Zeichenbrett.ipa does not exist
        self.phone.devices = [Seen("B", True)]
        self.phone.guide_open(self.clock)
        self.tick(svc)
        self.assertEqual(self.phone.installed, [("B", "Spieltisch.ipa")])

    def test_broadcast_on_change_and_every_minute(self):
        svc = self.service()
        self.phone.devices = [Seen("A", False)]  # not trusted yet: nothing to install, only the guide changes
        for _ in range(3):
            self.tick(svc)
        self.assertEqual(len(self.phone.sent), 1)
        self.clock.sleep(30)
        self.tick(svc)
        self.assertEqual(len(self.phone.sent), 2)
        self.phone.guide_open(self.clock)
        self.tick(svc)
        self.assertEqual(len(self.phone.sent), 3)

    def test_heartbeat_is_read_only_with_a_phone_on_the_cable(self):
        reads = []
        self.phone.heartbeat = lambda: reads.append(1)
        svc = self.service()
        for _ in range(10):
            self.tick(svc)
        self.assertEqual(reads, [])
        self.phone.devices = [Seen("A", True)]
        self.tick(svc)
        self.assertEqual(reads, [1])

    def test_failed_install_counts_and_says_why(self):
        self.know_anna()
        svc = self.service()
        self.phone.devices = [Seen("A", True)]
        self.phone.install_result = "Kein iPhone gefunden"
        self.phone.guide_open(self.clock)
        self.tick(svc)
        self.assertEqual(self.phone.sent[-1]["guide"]["error"], "Kein iPhone gefunden")
        self.assertEqual(self.store.load()["A"].failures, 1)
        self.phone.guide_open(self.clock)
        self.tick(svc)
        self.assertEqual(self.phone.count("install"), 1)  # waits before trying again

    def test_a_failed_install_checks_the_apple_id_at_once(self):
        self.know_anna()
        svc = self.service()
        self.phone.devices = [Seen("A", True)]

        def install_while_signed_out(udid, ipa):
            self.phone.signed = False  # the session ran out: xtool fails, its words do not say why
            return "Installieren hat nicht geklappt – Kabel neu einstecken"

        self.phone.install = install_while_signed_out
        self.phone.guide_open(self.clock)
        svc.tick()
        self.assertEqual(self.phone.count("auth"), 2)
        self.assertFalse(self.phone.sent[-1]["signed_in"])
        self.assertEqual(self.phone.sent[-1]["problem"], "Apple-ID abgemeldet")

    def test_locked_phone_is_not_reported_as_signed_out(self):
        self.know_anna()
        svc = self.service()
        self.phone.devices = [Seen("A", True)]
        self.phone.install_result = "iPhone ist gesperrt – entsperren"
        self.phone.guide_open(self.clock)
        self.tick(svc)
        self.assertEqual(self.phone.sent[-1]["guide"]["error"], "iPhone ist gesperrt – entsperren")

    def test_apple_id_is_checked_rarely(self):
        svc = self.service()
        for _ in range(100):
            self.tick(svc)
        self.assertEqual(self.phone.count("auth"), 1)

    def test_bad_heartbeat_files_are_ignored(self):
        svc = self.service()
        self.phone.devices = [Seen("A", True)]
        for beat in (b"\xff" * 10, b"{" * 1_000_000):
            self.phone.beat = beat
            self.tick(svc)
        self.assertEqual(self.phone.count("install"), 0)
        self.assertIsNone(self.phone.sent[-1]["guide"])

    def test_unplug_forgets_the_plug_in(self):
        self.know_anna()
        svc = self.service()
        self.phone.devices = [Seen("A", True)]
        self.tick(svc)
        self.tick(svc)
        self.assertEqual(self.phone.count("install"), 1)
        self.phone.devices = []
        self.tick(svc)
        self.phone.devices = [Seen("A", True)]
        self.tick(svc)
        self.assertEqual(self.phone.count("install"), 2)

    def test_resign_waits_for_the_night_to_end(self):
        self.know_anna()
        svc = self.service()
        self.phone.devices = [Seen("A", True)]
        self.phone.beat = b'{"at": %d, "guide": false}' % int(self.clock.now() * 1000)
        self.tick(svc)
        self.assertEqual(self.phone.count("install"), 0)
        self.clock.sleep(120)  # Spieltisch closed: its heartbeat goes stale
        self.tick(svc)
        self.assertEqual(self.phone.count("install"), 1)

    def test_guide_ticks_step_four_once_the_app_runs(self):
        self.know_anna()
        svc = self.service()
        self.phone.devices = [Seen("A", True)]
        self.phone.devmode_on = True
        self.phone.guide_open(self.clock)
        self.tick(svc)
        self.assertEqual(self.phone.sent[-1]["guide"]["steps"], ["done", "done", "done", "todo"])
        self.phone.app_open = True
        self.phone.guide_open(self.clock)
        self.tick(svc)
        self.assertEqual(self.phone.sent[-1]["guide"]["steps"], ["done", "done", "done", "done"])
        asked = self.phone.count("app_running")
        self.phone.guide_open(self.clock)
        self.tick(svc)
        self.assertEqual(self.phone.count("app_running"), asked)  # seen once is enough for this plug-in

    def test_app_is_not_looked_for_before_it_is_installed(self):
        svc = self.service()
        self.phone.devices = [Seen("A", False)]  # not trusted yet: nothing installed
        self.phone.guide_open(self.clock)
        self.tick(svc)
        self.assertEqual(self.phone.count("app_running"), 0)

    def test_guide_shows_developer_mode(self):
        svc = self.service()
        self.phone.devices = [Seen("A", True)]
        self.phone.devmode_on = True
        self.phone.guide_open(self.clock)
        self.tick(svc)
        self.assertEqual(self.phone.sent[-1]["guide"]["steps"], ["done", "done", "done", "todo"])


class ParseTest(unittest.TestCase):
    def test_install_error_words(self):
        self.assertEqual(install_error("Error: Device not found"), "Kein iPhone gefunden")
        self.assertEqual(install_error('detail: "There are no current IOS devices on this team matching the provided '
                                       'device IDs."'), JUST_REGISTERED)
        # seen on funstation: the fourth iPhone within a week on a free Apple ID
        self.assertEqual(install_error('status: "403", code: "FORBIDDEN_ERROR", detail: "Your development team has '
                                       'reached the maximum number of registered iPhone devices."'),
                         "Apple lässt gerade kein weiteres iPhone zu – im Browser mitspielen")
        # seen on funstation: a missing tool is not a missing iPhone
        self.assertEqual(install_error('Error: Executable "zip" is not found or cannot be executed.'),
                         "Installieren hat nicht geklappt – Kabel neu einstecken")
        self.assertEqual(install_error("Device is password protected"), "iPhone ist gesperrt – entsperren")
        self.assertEqual(install_error("Could not connect to lockdownd: Password protected (-17)"),
                         "iPhone ist gesperrt – entsperren")
        # whether the Apple ID is signed out is the auth check's call, never a guess from words
        for text in ("Could not start lockdown session", "Error: Not logged in. Run xtool auth login"):
            self.assertNotEqual(install_error(text), "Apple-ID abgemeldet — am Rechner neu anmelden")
        self.assertEqual(install_error("Error: something else"), "Installieren hat nicht geklappt – Kabel neu einstecken")

    def test_app_in_pidlist(self):
        # the shape `idevicesyslog pidlist` printed on a real iPhone
        self.assertTrue(app_in_pidlist("1 launchd\n35 SpringBoard\n2778 Spieltisch\n"))
        self.assertFalse(app_in_pidlist("1 launchd\n35 SpringBoard\n"))
        self.assertFalse(app_in_pidlist("2778 SpieltischHelper\n"))
        self.assertFalse(app_in_pidlist(None))

    def test_parse_devmode(self):
        self.assertTrue(parse_devmode("00008110-AB enabled\n", "00008110-AB"))
        self.assertFalse(parse_devmode("00008110-AB disabled\n", "00008110-AB"))
        self.assertIsNone(parse_devmode("00008110-CD enabled\n", "00008110-AB"))
        self.assertIsNone(parse_devmode(None, "00008110-AB"))


if __name__ == "__main__":
    unittest.main()
