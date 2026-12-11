"""The cue points every Kopfnuss bumper shares, in frames and seconds. Plain Python: the film (in Blender)
and the sound mix (outside it) both read them, so picture and sound cannot drift apart.

A name of any length arrives between the same two moments, so the hit, the voice and the boom never move.
"""

import math

FPS = 30
FRAMES = 150           # the picture; black is then held to LENGTH_S so the last boom can ring
LENGTH_S = 5.8
FIRST_LANDS, LAST_LANDS = 17, 47  # the frames on which a name's first and last letter stand
FLIGHT = 11            # frames a letter is on its way before it stands
HIT_S = 52.5 / FPS     # the name is complete: the sting's big chord
VOICE_S = HIT_S + .12  # the announcer calls it
LUNGE_FROM = 112       # the walnut leaves for the lens: by then he has to be done calling the name
SHUT_FRAME = 138       # the walnut's jaw closes over the lens: the boom


def drawn(name):
    """The characters of `name` that get a letter and a drum thump: a space is a gap, a hyphen is drawn."""
    return [ch for ch in name.upper() if ch != " "]


def letter_frames(count):
    """For each of `count` letters, the frame it starts on and the frame it stands on."""
    step = (LAST_LANDS - FIRST_LANDS) / (count - 1) if count > 1 else 0
    return [(land - FLIGHT, land) for land in (FIRST_LANDS + round(step * i) for i in range(count))]


def talk(t, said_s):
    """How far the walnut's jaw is open, 0 to 1, at `t` seconds while he calls a name that takes `said_s` seconds
    to say: about four flaps a second, shut between them, and shut before and after the name."""
    into = t - VOICE_S
    if not 0 < into < said_s:
        return 0.0
    return max(0.0, math.sin(into * math.tau * 4.2)) * min(1.0, (said_s - into) / .08)
