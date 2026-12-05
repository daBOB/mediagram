import json
import unittest

from funstation_doctor.policies import (
    AndroidRestartPolicy, Decision, WifiPolicy, WifiStep)

BOOT = "boot-1"


class AndroidRestartPolicyTest(unittest.TestCase):
    def test_one_stuck_reading_waits(self):
        p = AndroidRestartPolicy()
        self.assertEqual(p.observe(True, 0, BOOT), Decision.WAIT)
        self.assertEqual(p.observe(True, 30, BOOT), Decision.RESTART)

    def test_healthy_reading_is_ok(self):
        self.assertEqual(AndroidRestartPolicy().observe(False, 0, BOOT), Decision.OK)

    def test_unreadable_keeps_streak(self):
        p = AndroidRestartPolicy()
        self.assertEqual(p.observe(True, 0, BOOT), Decision.WAIT)
        self.assertEqual(p.observe(None, 30, BOOT), Decision.WAIT)
        self.assertEqual(p.observe(True, 60, BOOT), Decision.RESTART)

    def test_ten_minutes_between_restarts(self):
        p = AndroidRestartPolicy()
        p.observe(True, 0, BOOT)
        p.restart_done(1000)
        self.assertEqual(p.observe(True, 1300, BOOT), Decision.WAIT)
        self.assertEqual(p.observe(True, 1330, BOOT), Decision.WAIT)
        self.assertEqual(p.observe(True, 1600, BOOT), Decision.RESTART)

    def _fail_restarts(self, p, count):
        t = 0
        for _ in range(count):
            p.observe(True, t, BOOT)
            self.assertEqual(p.observe(True, t + 30, BOOT), Decision.RESTART)
            p.restart_done(t + 30)
            t += 700
        return t

    def test_three_failed_restarts_need_you(self):
        p = AndroidRestartPolicy()
        t = self._fail_restarts(p, 3)
        self.assertEqual(p.observe(True, t, BOOT), Decision.NEEDS_YOU)
        self.assertEqual(p.observe(True, t + 3600, BOOT), Decision.NEEDS_YOU)
        p.manual_pressed()
        self.assertEqual(p.observe(True, t + 3700, BOOT), Decision.WAIT)
        self.assertEqual(p.observe(True, t + 3730, BOOT), Decision.RESTART)

    def test_passing_check_clears_needs_you(self):
        p = AndroidRestartPolicy()
        t = self._fail_restarts(p, 3)
        p.observe(True, t, BOOT)
        self.assertEqual(p.observe(False, t + 30, BOOT), Decision.OK)
        self.assertEqual(p.observe(True, t + 60, BOOT), Decision.WAIT)

    def test_new_boot_resets(self):
        p = AndroidRestartPolicy()
        t = self._fail_restarts(p, 3)
        self.assertEqual(p.observe(True, t, BOOT), Decision.NEEDS_YOU)
        self.assertEqual(p.observe(True, t + 30, "boot-2"), Decision.WAIT)
        self.assertEqual(p.observe(True, t + 60, "boot-2"), Decision.RESTART)

    def test_round_trip(self):
        p = AndroidRestartPolicy()
        p.observe(True, 0, BOOT)
        p.restart_done(30)
        q = AndroidRestartPolicy.from_dict(json.loads(json.dumps(p.to_dict())))
        for t in (60, 90, 700):
            self.assertEqual(q.observe(True, t, BOOT), p.observe(True, t, BOOT))

    def test_from_dict_tolerates_missing_state(self):
        for d in (None, {}):
            self.assertEqual(
                AndroidRestartPolicy.from_dict(d).observe(True, 0, BOOT), Decision.WAIT)


class WifiPolicyTest(unittest.TestCase):
    def test_router_outage_six_hours(self):
        p = WifiPolicy()
        steps = [(t, s) for t in range(0, 21601, 30)
                 if (s := p.observe(True, t)) != WifiStep.NONE]
        times = [t for t, _ in steps]
        self.assertEqual(times[:6], [0, 60, 120, 300, 600, 2400])
        gaps = [b - a for a, b in zip(times[4:], times[5:])]
        self.assertTrue(all(g == 1800 for g in gaps))
        reloads = [t for t, s in steps if s == WifiStep.RELOAD_DRIVER]
        self.assertTrue(all(b - a >= 1800 for a, b in zip(reloads, reloads[1:])))
        self.assertEqual([s for _, s in steps[:3]],
                         [WifiStep.RECONNECT, WifiStep.RADIO_CYCLE, WifiStep.RELOAD_DRIVER])
        self.assertLessEqual(21600 - times[-1], 1800)

    def test_recovery_resets(self):
        p = WifiPolicy()
        p.observe(True, 0)
        self.assertEqual(p.observe(False, 10), WifiStep.NONE)
        self.assertEqual(p.observe(True, 20), WifiStep.RECONNECT)

    def test_flapping_keeps_reload_spacing(self):
        p = WifiPolicy()
        steps = {t: p.observe(True, t) for t in (0, 60, 120)}
        self.assertEqual(steps[120], WifiStep.RELOAD_DRIVER)
        p.observe(False, 125)
        got = [(t, p.observe(True, t)) for t in range(130, 2000, 10)]
        self.assertNotIn(WifiStep.RELOAD_DRIVER, [s for t, s in got if t < 1920])
        self.assertEqual(got[0][1], WifiStep.RECONNECT)

    def test_long_gap_gives_one_attempt_then_waits(self):
        p = WifiPolicy()
        for t in (0, 60, 120, 300, 600):
            p.observe(True, t)
        self.assertNotEqual(p.observe(True, 20000), WifiStep.NONE)
        later = [p.observe(True, 20000 + d) for d in range(30, 1800, 30)]
        self.assertEqual(set(later), {WifiStep.NONE})
        self.assertNotEqual(p.observe(True, 21800), WifiStep.NONE)

    def test_unreadable_does_nothing(self):
        self.assertEqual(WifiPolicy().observe(None, 0), WifiStep.NONE)

    def test_round_trip(self):
        p = WifiPolicy()
        for t in (0, 30, 60, 120):
            p.observe(True, t)
        q = WifiPolicy.from_dict(json.loads(json.dumps(p.to_dict())))
        for t in (150, 300, 600, 2400):
            self.assertEqual(q.observe(True, t), p.observe(True, t))

    def test_from_dict_tolerates_missing_state(self):
        for d in (None, {}):
            self.assertEqual(WifiPolicy.from_dict(d).observe(True, 0), WifiStep.RECONNECT)


if __name__ == "__main__":
    unittest.main()
