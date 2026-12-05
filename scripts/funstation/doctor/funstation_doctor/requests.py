"""Request files the app writes. They are untrusted input: a name or content outside the patterns below is deleted without action.

The folder lives in Android's media storage and needs sudo, so the caller
injects how to list, read and delete.
"""
import re
import subprocess
from dataclasses import dataclass
from pathlib import Path
from typing import Callable

NAME = re.compile(r"^([0-9]{13})-(check|fix-android-sound|fix-wifi|fix-tv-sound"
                  r"|sound-test|heard-yes|heard-no)$")
TEST_ID = re.compile(r"^[a-z0-9]{1,16}$")
WITH_TEST_ID = {"sound-test", "heard-yes", "heard-no"}


@dataclass
class Request:
    at_ms: int
    kind: str
    test_id: str | None


def _parse(name: str, content: str) -> Request | None:
    m = NAME.match(name)
    if not m:
        return None
    kind = m.group(2)
    content = content.strip()
    if kind in WITH_TEST_ID:
        if not TEST_ID.match(content):
            return None
        return Request(int(m.group(1)), kind, content)
    return Request(int(m.group(1)), kind, None) if content == "" else None


def take_requests(folder: Path, read: Callable[[Path], str],
                  delete: Callable[[Path], None],
                  names: Callable[[Path], list[str]], not_before_ms: int = 0) -> list[Request]:
    """Requests stamped before `not_before_ms` are deleted and dropped like bad ones."""
    taken: list[Request] = []
    seen_fixes: set[str] = set()
    for name in sorted(names(folder)):
        if name.endswith(".tmp"):  # the app is still writing it
            continue
        path = folder / name
        try:
            req = _parse(name, read(path)) if NAME.match(name) else None
        except (OSError, subprocess.SubprocessError, UnicodeDecodeError):
            # sudo-backed callables fail with CalledProcessError, not OSError;
            # one bad file must not drop the requests already taken.
            req = None
        try:
            delete(path)
        except (OSError, subprocess.SubprocessError):
            pass  # it will be listed again next poll; this call still handles it once
        # Dropped before collapsing, so a stale fix cannot swallow a fresh press of the same kind.
        if req is None or req.at_ms < not_before_ms:
            continue
        if req.kind.startswith("fix-"):
            # Several waiting fixes of one kind must cause one restart, not many.
            if req.kind in seen_fixes:
                continue
            seen_fixes.add(req.kind)
        taken.append(req)
    return taken
