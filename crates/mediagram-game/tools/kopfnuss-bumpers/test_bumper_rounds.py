"""Run with `python3 test_bumper_rounds.py` in this folder: plain asserts, no test runner."""
import os

from bumper_rounds import ROUNDS

HERE = os.path.dirname(os.path.abspath(__file__))
assert "climb" in ROUNDS
for film, (name, place) in ROUNDS.items():
    assert name.strip(), film
    assert os.path.exists(os.path.join(HERE, place + ".py")), f"{film}: no {place}.py"
print("ok")
