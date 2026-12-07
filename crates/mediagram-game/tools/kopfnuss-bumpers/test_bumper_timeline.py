"""Run with `python3 test_bumper_timeline.py` in this folder: plain asserts, no test runner."""
from bumper_timeline import FLIGHT, drawn, letter_frames

assert [land for _, land in letter_frames(11)] == [17 + 3 * i for i in range(11)]  # the pilot film's frames
for count in (1, 2, 7, 12):
    frames = letter_frames(count)
    assert frames[0][1] == 17 and (count == 1 or frames[-1][1] == 47), count
    assert all(land - start == FLIGHT for start, land in frames), count
    assert all(a[1] <= b[1] for a, b in zip(frames, frames[1:])), count
assert drawn("Hot Seat") == list("HOTSEAT")
assert drawn("Poster-Raten") == list("POSTER-RATEN")
print("ok")
