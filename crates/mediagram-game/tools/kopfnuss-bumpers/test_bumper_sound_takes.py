"""Run with `python3 test_bumper_sound_takes.py` in this folder: plain asserts, no test runner."""
from bumper_sound_takes import says, spoken_text

assert spoken_text("Gipfelsturm") == "[excited] [shouting] Gipfelsturm!"
assert says(" Gipfelsturm!", "Gipfelsturm")
assert says("Hot Seat.", "Hot Seat") and says("Hotseat", "Hot Seat")
assert says("Poster Raten", "Poster-Raten")
assert not says("Gipfelstürme!", "Gipfelsturm")
assert not says("", "Gipfelsturm")
print("ok")
