"""Run with `python3 test_bumper_built_from.py` in this folder: plain asserts, no test runner."""
from bumper_built_from import built_from

draft = built_from("climb", 960, 540, 48)
assert draft == built_from("climb", 960, 540, 48), "the same film made the same way keeps its frames"
assert draft != built_from("climb", 960, 540, 96), "frames rendered more finely are other frames"
assert draft != built_from("climb", 1920, 1080, 48)
assert draft != built_from("hot-seat", 960, 540, 48)
print("ok")
