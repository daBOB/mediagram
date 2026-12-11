"""The devices funstation has installed on, kept in one JSON file."""
import json
import os
from dataclasses import asdict
from pathlib import Path

from .rules import Known


class Store:
    def __init__(self, path: Path):
        self.path = Path(path)

    def load(self) -> dict[str, Known]:
        """A missing or broken file reads as no devices: the next plug-in records them again."""
        try:
            raw = json.loads(self.path.read_text(encoding="utf-8"))
            known = {u: Known(**v) for u, v in raw.items()}
        except (OSError, ValueError, TypeError, AttributeError):
            return {}
        ok = all(isinstance(k.name, str) and type(k.signed_at) is int and type(k.failures) is int
                 and type(k.days) is int for k in known.values())
        return known if ok else {}

    def save(self, known: dict[str, Known]) -> None:
        self.path.parent.mkdir(parents=True, exist_ok=True)
        # Rename is atomic: a crash mid-write never leaves a half-written list.
        tmp = self.path.with_name(self.path.name + ".tmp")
        tmp.write_text(json.dumps({u: asdict(k) for u, k in known.items()}), encoding="utf-8")
        os.replace(tmp, self.path)
