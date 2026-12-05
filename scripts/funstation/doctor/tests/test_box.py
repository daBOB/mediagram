"""Box commands with the system calls replaced, so nothing here runs on this machine."""
import subprocess
import unittest
from unittest import mock

from funstation_doctor import box
from funstation_doctor.box import Box

VOLUME = "Volume: front-left: 42597 /  65% / -11.23 dB,   front-right: 42597 /  65% / -11.23 dB\n        balance 0.00\n"


def call(method, out, *args):
    """Runs a Box method with `out` as every command's output; returns its result and the tools it ran."""
    ran = []

    def run(argv, timeout, text=True):
        ran.append(argv[0])
        return subprocess.CompletedProcess(argv, 0, "", "")

    def output(argv, timeout=20):
        ran.append(argv[0])
        return out

    with mock.patch.object(box, "_out", output), mock.patch.object(box, "_run", run):
        return getattr(Box.__new__(Box), method)(*args), ran


class GatewayAnswersTest(unittest.TestCase):
    def test_no_default_route_is_not_answering(self):
        got, ran = call("gateway_answers", "")
        self.assertIs(got, False)
        self.assertNotIn("ping", ran)

    def test_failing_ip_is_unknown(self):
        self.assertIsNone(call("gateway_answers", None)[0])

    def test_gateway_that_answers_ping(self):
        got, ran = call("gateway_answers", "default via 192.168.0.1 dev wlan0 proto dhcp metric 600\n")
        self.assertIs(got, True)
        self.assertIn("ping", ran)


class SinkVolumeTest(unittest.TestCase):
    def test_first_channel_in_percent(self):
        self.assertEqual(call("sink_volume", VOLUME, "hdmi")[0], 65)

    def test_failing_pactl_is_none(self):
        self.assertIsNone(call("sink_volume", None, "hdmi")[0])


if __name__ == "__main__":
    unittest.main()
