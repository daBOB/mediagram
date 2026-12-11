"""Run with `python3 test_bumper_sound_takes.py` in this folder: plain asserts, no test runner."""
import json
import os
import sys
import tempfile

import bumper_sound_takes as takes
from bumper_sound_takes import says, spoken_text

assert spoken_text("Gipfelsturm") == "[excited] [shouting] Gipfelsturm!"
# the name is called in the host's own voice, with the settings the voice was chosen with
assert (takes.VOICE_ID, takes.MODEL, takes.SETTINGS) == ("DQ4rTqXxHr077oQgsA9D", "eleven_v3", {"stability": 0.5})
assert says(" Gipfelsturm!", "Gipfelsturm")
assert says("Hot Seat.", "Hot Seat") and says("Hotseat", "Hot Seat")
assert says("Poster Raten", "Poster-Raten")
assert not says("Gipfelstürme!", "Gipfelsturm")
assert not says("", "Gipfelsturm")


SAID = 1.25


def run(audio, *flags):
    """One run for Gipfelsturm with ElevenLabs and the listener stood in for: what the run exits with."""
    takes.made = lambda text: audio
    takes.heard = lambda path: {b"right": "Gipfelsturm!", b"wrong": "Gipfelstürme"}[open(path, "rb").read()]
    takes.said_seconds = lambda path: SAID
    sys.argv = ["bumper_sound_takes.py", "climb", *flags]
    try:
        takes.main()
    except SystemExit as stop:
        return stop.code


def length(seconds):
    """A stand-in for the listener's clock: the next takes last that long."""
    global SAID
    SAID = seconds


with tempfile.TemporaryDirectory() as folder:
    takes.SOUND, takes.MANIFEST = folder, os.path.join(folder, "manifest.json")
    take = os.path.join(folder, "voice-climb.mp3")  # the name the sound mix reads
    assert run(b"wrong") and not os.path.exists(take), "a first take that says something else must not lie where the mix reads"
    assert run(b"right") is None and open(take, "rb").read() == b"right"
    assert run(b"wrong", "--again") and open(take, "rb").read() == b"right", "a wrong new take must not replace a right one"
    assert json.load(open(takes.MANIFEST))["voice-climb"]["transcript"] == "Gipfelsturm!", "the manifest describes the take that is kept"
    assert json.load(open(takes.MANIFEST))["voice-climb"]["said_s"] == 1.25, "the film reads how long the name takes to say"

with tempfile.TemporaryDirectory() as folder:
    takes.SOUND, takes.MANIFEST = folder, os.path.join(folder, "manifest.json")
    take = os.path.join(folder, "voice-climb.mp3")
    assert run(b"right") is None
    # a name said too slowly would keep the walnut's mouth moving while he already lunges at the lens
    length(takes.LONGEST + .05)
    assert run(b"right", "--again"), "a take longer than the mouth has time for must be refused"
    assert "said_s" in json.load(open(takes.MANIFEST))["voice-climb"] and json.load(open(takes.MANIFEST))["voice-climb"]["said_s"] == 1.25, \
        "the take in use and its length are untouched"
    # and a take in which nothing is loud enough to be a word says so plainly instead of crashing
    length(0.0)
    stop = run(b"right", "--again")
    assert isinstance(stop, str) and "silent" in stop, stop
print("ok")
