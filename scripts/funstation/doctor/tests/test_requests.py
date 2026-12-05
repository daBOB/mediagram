import unittest
from pathlib import Path

from funstation_doctor.requests import Request, take_requests

FOLDER = Path("/req")


def run(files):
    """files: {name: content}. Returns (requests, deleted names)."""
    deleted = []
    got = take_requests(
        FOLDER,
        read=lambda p: files[p.name],
        delete=lambda p: deleted.append(p.name),
        names=lambda _folder: list(files))
    return got, deleted


class TakeRequestsTest(unittest.TestCase):
    def test_unknown_request_is_dropped(self):
        files = {"1796500000002-sound-test": "k3x9",
                 "1796500000000-check": "",
                 "1796500000001-rm-rf": "",
                 "x": ""}
        got, deleted = run(files)
        self.assertEqual(got, [Request(1796500000000, "check", None),
                               Request(1796500000002, "sound-test", "k3x9")])
        self.assertEqual(sorted(deleted), sorted(files))

    def test_bad_test_id_is_dropped(self):
        got, deleted = run({"1796500000000-sound-test": "../etc"})
        self.assertEqual(got, [])
        self.assertEqual(deleted, ["1796500000000-sound-test"])

    def test_content_on_a_plain_kind_is_dropped(self):
        got, deleted = run({"1796500000000-check": "k3x9"})
        self.assertEqual(got, [])
        self.assertEqual(deleted, ["1796500000000-check"])

    def test_tmp_is_left_alone(self):
        got, deleted = run({"1796500000000-check.tmp": ""})
        self.assertEqual((got, deleted), ([], []))

    def test_repeated_fix_requests_run_once(self):
        files = {f"179650000000{i}-fix-android-sound": "" for i in range(3)}
        got, deleted = run(files)
        self.assertEqual(got, [Request(1796500000000, "fix-android-sound", None)])
        self.assertEqual(len(deleted), 3)

    def test_unreadable_file_is_deleted(self):
        def read(_p):
            raise OSError("gone")
        deleted = []
        got = take_requests(FOLDER, read, lambda p: deleted.append(p.name),
                            lambda _f: ["1796500000000-check"])
        self.assertEqual(got, [])
        self.assertEqual(deleted, ["1796500000000-check"])
