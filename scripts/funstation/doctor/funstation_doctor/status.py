"""The status JSON the app receives, and the fix history behind it."""
import json
import os
from dataclasses import asdict, dataclass
from pathlib import Path

HISTORY_CAP = 20


@dataclass
class Check:
    id: str
    state: str
    summary: str
    details: list[str]
    fix: str | None


@dataclass
class HistoryEntry:
    at: int
    check: str
    what: str
    did: str
    worked: bool | None
    auto: bool


def status_json(checked_at: int, checks: list[Check],
                history: list[HistoryEntry], sound_test: dict | None) -> str:
    # Dict order is the key order the app reads; dataclass fields follow it too.
    return json.dumps({
        "version": 1,
        "checked_at": checked_at,
        "checks": [asdict(c) for c in checks],
        "history": [asdict(h) for h in history],
        "sound_test": sound_test,
    }, ensure_ascii=False)


class History:
    def __init__(self, path: Path):
        self.path = Path(path)

    def entries(self) -> list[HistoryEntry]:
        try:
            raw = json.loads(self.path.read_text(encoding="utf-8"))
            return [HistoryEntry(**e) for e in raw][:HISTORY_CAP]
        except (OSError, ValueError, TypeError):
            return []

    def add(self, entry: HistoryEntry) -> None:
        kept = [entry, *self.entries()][:HISTORY_CAP]
        self.path.parent.mkdir(parents=True, exist_ok=True)
        # Rename is atomic: a crash mid-write never leaves a half-written history.
        tmp = self.path.with_name(self.path.name + ".tmp")
        tmp.write_text(json.dumps([asdict(e) for e in kept]), encoding="utf-8")
        os.replace(tmp, self.path)
