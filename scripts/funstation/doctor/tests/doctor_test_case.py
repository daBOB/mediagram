"""Shared setup for tests that drive a Doctor on a FakeBox with a fake clock."""
import json
import tempfile
import unittest
from pathlib import Path

from funstation_doctor.doctor import Doctor
from funstation_doctor.status import History
from tests.fake_box import FakeBox, FakeClock, fixture


class DoctorCase(unittest.TestCase):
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
