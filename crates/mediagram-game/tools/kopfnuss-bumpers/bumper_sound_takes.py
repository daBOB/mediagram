"""The announcer calling a round's name: one take per film, made on ElevenLabs and then listened to by a machine.
The take is transcribed and has to say the name, or this fails.

usage: uv run --with faster-whisper python bumper_sound_takes.py <film> [--again]

Writes voice-<film>.mp3 into assets/game-night/kopfnuss-bumpers/sound/ (not in git; scripts/sync-game-assets.sh
carries it). A take that exists is kept unless --again, so a second run spends nothing; a new
take replaces it only once it has been heard to say the name. What made each take, and what was heard in it, is
written to sound/manifest.json. The key is read from ~/Workspace/spieltisch/.env.
"""
import json
import os
import subprocess
import sys
import time
import urllib.error
import urllib.request

from bumper_rounds import ROUNDS

HERE = os.path.dirname(os.path.abspath(__file__))
SOUND = os.path.normpath(os.path.join(HERE, "../../../../assets/game-night/kopfnuss-bumpers/sound"))
MANIFEST = os.path.join(SOUND, "manifest.json")
API = "https://api.elevenlabs.io"
VOICE, VOICE_ID, MODEL, SETTINGS = "brian", "nPczCjzI2devNBz1zQrb", "eleven_v3", {"stability": 0.5}


def spoken_text(name):
    return f"[excited] [shouting] {name}!"


def says(transcript, name):
    """Whether the transcript is the name letter for letter, whatever its case, spaces and punctuation."""
    def letters(text):
        return "".join(ch for ch in text.lower() if ch.isalpha())
    return letters(transcript) == letters(name)


def key():
    for line in open(os.path.expanduser("~/Workspace/spieltisch/.env")):
        if line.startswith("ELEVANLABS_API_KEY"):
            return line.split("=", 1)[1].strip().strip("\"'")
    raise SystemExit("no ElevenLabs key")


def made(text):
    """A new take of `text` as mp3 bytes."""
    body = {"text": text, "model_id": MODEL, "voice_settings": SETTINGS, "language_code": "de"}
    path = f"/v1/text-to-speech/{VOICE_ID}"
    req = urllib.request.Request(API + path + "?output_format=mp3_44100_128", data=json.dumps(body).encode(), method="POST",
                                 headers={"xi-api-key": key(), "Content-Type": "application/json", "User-Agent": "python-client"})
    try:
        return urllib.request.urlopen(req, timeout=120).read()
    except urllib.error.HTTPError as e:
        raise SystemExit(f"{path}: HTTP {e.code} {e.read()[:300].decode(errors='replace')}")


def heard(path):
    """What a listener hears in the take: faster-whisper's transcript of it, the audio decoded by ffmpeg."""
    import numpy as np
    from faster_whisper import WhisperModel
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-f", "f32le", "-ac", "1", "-ar", "16000", "-"],
                         capture_output=True, check=True).stdout
    segments, _ = WhisperModel("medium", device="cpu", compute_type="int8").transcribe(np.frombuffer(raw, np.float32), language="de")
    return " ".join(s.text.strip() for s in segments)


def main():
    film, again = sys.argv[1], "--again" in sys.argv
    name, take = ROUNDS[film][0], f"voice-{film}"
    target = os.path.join(SOUND, take + ".mp3")
    manifest = json.load(open(MANIFEST)) if os.path.exists(MANIFEST) else {}
    if again or not os.path.exists(target):
        os.makedirs(SOUND, exist_ok=True)
        text = spoken_text(name)
        audio = made(text)
        # heard under another name first: the mix reads `target`, and a wrong take there would go into a film
        fresh = os.path.join(SOUND, take + ".unheard.mp3")
        open(fresh, "wb").write(audio)
        transcript = heard(fresh)
        if not says(transcript, name):
            sys.exit(f"{take}: the new take says '{transcript}', not '{name}'. It is left as {fresh}; "
                     "the take in use is untouched (--again makes another)")
        os.replace(fresh, target)
        manifest[take] = {"service": "ElevenLabs text to speech", "voice": VOICE, "voice_id": VOICE_ID, "model": MODEL,
                          "text": text, "settings": SETTINGS, "made": time.strftime("%Y-%m-%d"), "bytes": len(audio)}
        print("made", take, len(audio), "bytes")
    else:
        transcript = heard(target)
    manifest.setdefault(take, {})["transcript"] = transcript
    json.dump(manifest, open(MANIFEST, "w"), indent=1, ensure_ascii=False)
    if not says(transcript, name):
        sys.exit(f"{take}: the take says '{transcript}', not '{name}' (--again makes a new one)")
    print(f"{take}: says '{transcript}'")


if __name__ == "__main__":
    main()
