"""Run with `python3 test_bumper_timeline.py` in this folder: plain asserts, no test runner."""
from bumper_timeline import FLIGHT, VOICE_S, drawn, letter_frames, talk

assert [land for _, land in letter_frames(11)] == [17 + 3 * i for i in range(11)]  # the pilot film's frames
for count in (1, 2, 7, 12):
    frames = letter_frames(count)
    assert frames[0][1] == 17 and (count == 1 or frames[-1][1] == 47), count
    assert all(land - start == FLIGHT for start, land in frames), count
    assert all(a[1] <= b[1] for a, b in zip(frames, frames[1:])), count
assert drawn("Hot Seat") == list("HOTSEAT")
assert drawn("Poster-Raten") == list("POSTER-RATEN")
# the walnut's mouth moves while the name is said, and at no other time
assert talk(VOICE_S - .1, 1.0) == 0
assert max(talk(VOICE_S + i / 30, 1.0) for i in range(30)) > .3
assert talk(VOICE_S + 1.0 + .2, 1.0) == 0  # shut again before the lunge
assert all(0 <= talk(i / 30, 1.4) <= 1 for i in range(175))
assert sum(talk(VOICE_S + i / 30, .9) < .05 for i in range(3, 24)) >= 2, "it closes between syllables: an open mouth held is a yawn"
print("ok")
