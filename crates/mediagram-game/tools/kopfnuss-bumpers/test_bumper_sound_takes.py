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


def run(audio, *flags):
    """One run for Gipfelsturm with ElevenLabs and the listener stood in for: what the run exits with."""
    takes.made = lambda text: audio
    takes.heard = lambda path: {b"right": "Gipfelsturm!", b"wrong": "Gipfelstürme"}[open(path, "rb").read()]
    takes.said_seconds = lambda path: 1.25
    sys.argv = ["bumper_sound_takes.py", "climb", *flags]
    try:
        takes.main()
    except SystemExit as stop:
        return stop.code


with tempfile.TemporaryDirectory() as folder:
    takes.SOUND, takes.MANIFEST = folder, os.path.join(folder, "manifest.json")
    take = os.path.join(folder, "voice-climb.mp3")  # the name the sound mix reads
    assert run(b"wrong") and not os.path.exists(take), "a first take that says something else must not lie where the mix reads"
    assert run(b"right") is None and open(take, "rb").read() == b"right"
    assert run(b"wrong", "--again") and open(take, "rb").read() == b"right", "a wrong new take must not replace a right one"
    assert json.load(open(takes.MANIFEST))["voice-climb"]["transcript"] == "Gipfelsturm!", "the manifest describes the take that is kept"
    assert json.load(open(takes.MANIFEST))["voice-climb"]["said_s"] == 1.25, "the film reads how long the name takes to say"
print("ok")
