"""A bumper's soundtrack, cut to the picture from the takes in assets/game-night/kopfnuss-bumpers/sound/.

A big-band TV sting whose chord lands when the name stands complete; a small drum under every landing letter; the
announcer calls the name over the ringing chord; a riser follows the walnut's lunge and a boom closes his jaw in
black. The cue points are bumper_timeline's, so the picture and the sound cannot drift apart.

usage: python3 mix_bumper_sound.py <film> <out.wav>     (the film's voice take: bumper_sound_takes.py)
"""
import os
import subprocess
import sys
import wave

import numpy as np

from bumper_rounds import ROUNDS
from bumper_timeline import FPS, HIT_S, LENGTH_S, SHUT_FRAME, VOICE_S, drawn, letter_frames

RATE = 48000
SHUT = SHUT_FRAME / FPS  # the jaw closes over the lens
HERE = os.path.dirname(os.path.abspath(__file__))
SOUND = os.path.normpath(os.path.join(HERE, "../../../../assets/game-night/kopfnuss-bumpers/sound"))
N = int(LENGTH_S * RATE)
STING, DRUM, BOOM_DB = "sting-show-2", (520, 45, .07, .5, -15.0), -5.0  # the drum: pitch, rise per letter, length, click, dB


def load(name):
    """A take as stereo floats at 48 kHz, its loudest sample at 1."""
    path = os.path.join(SOUND, name + ".mp3")
    if not os.path.exists(path):
        sys.exit(f"no take {path}" + (" (bumper_sound_takes.py makes it)" if name.startswith("voice-") else ""))
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-f", "f32le", "-ac", "2", "-ar", str(RATE), "-"],
                         capture_output=True, check=True).stdout
    x = np.frombuffer(raw, np.float32).reshape(-1, 2).astype(np.float64)
    return x / np.abs(x).max()


def level(x, win=.02):
    """Loudness in dB per `win` seconds."""
    w = int(win * RATE)
    mono = x.mean(axis=1) if x.ndim == 2 else x
    return np.array([10 * np.log10(np.mean(mono[i:i + w] ** 2) + 1e-12) for i in range(0, len(mono) - w + 1, w)])


def speech_only(x, floor=-42):
    """Cut the silence before and after the word."""
    loud = np.nonzero(level(x, .01) > floor)[0]
    return x[loud[0] * RATE // 100:(loud[-1] + 6) * RATE // 100]


def faded(x, start=.005, end=.05):
    x = x.copy()
    a, b = int(start * RATE), int(end * RATE)
    x[:a] *= np.linspace(0, 1, a)[:, None]
    x[-b:] *= np.linspace(1, 0, b)[:, None]
    return x


def lows(x, below):
    """Only what lies under `below` Hz: the weight of a boom without its pitch."""
    spec = np.fft.rfft(x, axis=0)
    freqs = np.fft.rfftfreq(len(x), 1 / RATE)
    spec *= (1 / (1 + (freqs / below) ** 8))[:, None]
    y = np.fft.irfft(spec, len(x), axis=0)
    return y / np.abs(y).max()


def hall(x, seconds=.9, wet=.16, seed=3):
    """A little room round the voice, so it stands in the show and is not pasted on top of it."""
    n = int(seconds * RATE)
    tail = np.random.default_rng(seed).standard_normal((n, 2)) * np.exp(-np.arange(n) / (seconds * RATE / 6.9))[:, None]
    tail[:int(.02 * RATE)] = 0
    size = len(x) + n
    room = np.fft.irfft(np.fft.rfft(x, size, axis=0) * np.fft.rfft(tail, size, axis=0), size, axis=0)
    out = np.zeros((size, 2))
    out[:len(x)] = x
    return out + wet * room / np.abs(room).max()


def slowed(x, by):
    """The same sound `by` times as long, and that much deeper."""
    at = np.arange(int(len(x) * by)) / by
    return np.stack([np.interp(at, np.arange(len(x)), x[:, c]) for c in (0, 1)], axis=1)


def thump(freq, drop, length, click):
    """One small drum for a landing letter."""
    t = np.arange(int(length * RATE)) / RATE
    phase = 2 * np.pi * np.cumsum(freq * (1 - drop * t / length)) / RATE
    body = np.sin(phase) * np.exp(-t / (length * .28))
    tick = np.random.default_rng(int(freq)).standard_normal(len(t)) * np.exp(-t / .004) * click
    return np.repeat((body + tick)[:, None], 2, axis=1)


def put(track, x, at, db=0.0):
    """Lay `x` on the track so that it starts `at` seconds in; what falls outside the film is dropped."""
    start = int(round(at * RATE))
    if start < 0:
        x, start = x[-start:], 0
    x = x[:max(0, N - start)]
    track[start:start + len(x)] += x * 10 ** (db / 20)


def ducked(bed, start, end, by=-6.5):
    """The bed steps back under the voice and comes up again after it."""
    t = np.arange(N) / RATE
    gain = np.interp(t, [start - .04, start + .03, end, end + .35], [0, by, by, 0])
    return bed * (10 ** (gain / 20))[:, None]


def mixed(voice_name, landings):
    """The film's track, with a drum at each of `landings` (seconds)."""
    bed = np.zeros((N, 2))
    # this sting opens with a crash, plays its pickup under the letters and holds its big chord from the hit: no shift
    put(bed, faded(load(STING)), 0.0, -1.0)
    boom = load("impact-1")
    put(bed, faded(lows(boom[:int(1.4 * RATE)], 110), end=.5), HIT_S - .01, BOOM_DB)  # weight under the hit
    for i, at in enumerate(landings):
        put(bed, thump(DRUM[0] + DRUM[1] * i, .45, DRUM[2], DRUM[3]), at, DRUM[4])
    # played backwards a whoosh swells and stops dead; slowed down it starts as he leans back and fills the lunge
    riser = slowed(load("whoosh-2")[::-1], 1.6)
    put(bed, riser, SHUT - len(riser) / RATE + .14, -4.0)
    rumble = faded(lows(boom[:int(1.3 * RATE)], 110)[::-1], end=.01)  # the boom's own weight, arriving
    rumble *= (np.linspace(0, 1, len(rumble)) ** 2.5)[:, None]  # it must grow, or the boom has nothing to top
    put(bed, rumble, SHUT - len(rumble) / RATE, -9.0)
    put(bed, faded(boom, end=.3), SHUT, 0.0)
    word = speech_only(load(voice_name))
    track = ducked(bed, VOICE_S, VOICE_S + len(word) / RATE)
    put(track, hall(faded(word, end=.03)), VOICE_S, 1.5)
    t = np.arange(N) / RATE
    track *= np.interp(t, [0, LENGTH_S - .5, LENGTH_S], [1, 1, 0])[:, None]
    track /= np.percentile(np.abs(track), 99.9) / .72
    return np.tanh(1.25 * track) * .89  # tanh never passes 1: a soft ceiling 1 dB under full scale


def checked(film, track, landings):
    """The cut points must sit where the picture has them; a take that moved them would be heard at once."""
    db = level(track)
    at = lambda s: int(s / .02)
    jump = lambda s: db[at(s):at(s) + 5].max() - db[at(s) - 6:at(s) - 1].mean()
    assert np.abs(track).max() <= .9, "over the ceiling"
    assert landings[-1] < HIT_S, f"{film}: the last letter lands after the hit"
    assert jump(HIT_S) > 2.5, f"{film}: no hit where the name completes ({jump(HIT_S):.1f} dB)"
    assert jump(SHUT) > 2.5, f"{film}: no boom where the jaw shuts ({jump(SHUT):.1f} dB)"
    assert db[-1] < -40, f"{film}: the end is not silent"
    bars = " ▁▂▃▄▅▆▇█"
    steps = [db[i:i + 5].max() for i in range(0, len(db), 5)]
    print(f"{'0 s':14s}|" + "".join("|" if i % 10 == 0 else "." for i in range(int(LENGTH_S * 10))) + "|  one mark per 0.1 s")
    print(f"{film:14s}|" + "".join(bars[int(np.clip((v + 42) / 42 * 8, 0, 8))] for v in steps) + "|")
    print(f"{'':14s} {len(landings)} thumps from {landings[0]:.2f}s to {landings[-1]:.2f}s, hit +{jump(HIT_S):.0f} dB at {HIT_S:.2f}s, "
          f"voice from {VOICE_S:.2f}s, boom +{jump(SHUT):.0f} dB at {SHUT:.2f}s")


def main():
    film, out = sys.argv[1], sys.argv[2]
    landings = [land / FPS for _, land in letter_frames(len(drawn(ROUNDS[film][0])))]
    track = mixed("voice-" + film, landings)
    checked(film, track, landings)
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    with wave.open(out, "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes((track * 32767).astype("<i2").tobytes())


if __name__ == "__main__":
    main()
