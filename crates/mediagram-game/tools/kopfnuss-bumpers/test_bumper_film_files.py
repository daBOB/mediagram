"""Run with `python3 test_bumper_film_files.py` in this folder: plain asserts, no test runner. Makes small films
with ffmpeg (about 20 s) and puts them through the film check, the cut and the release's staging step."""
import os
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
STAGE = os.path.normpath(os.path.join(HERE, "../../../../scripts/stage-kopfnuss-bumpers.sh"))
# said on the pictures themselves: this ffmpeg takes a film's colour tags from them, not from output options
BT709 = ",setparams=colorspace=bt709:color_primaries=bt709:color_trc=bt709"
QUIET = ["ffmpeg", "-v", "error", "-y"]

if not shutil.which("ffmpeg"):
    print("skipped: no ffmpeg on this machine, and without it no film is made here either")
    sys.exit(0)


def film(path, colour, size="1920x1080", tags=BT709):
    """A film in the shipping format: 5.8 s of one colour and a tone."""
    subprocess.run([*QUIET, "-f", "lavfi", "-i", f"color=c={colour}:s={size}:r=30", "-f", "lavfi", "-i", "sine=f=220",
                    "-t", "5.8", "-vf", "format=yuv420p" + tags, "-c:v", "libx264", "-preset", "veryfast", "-c:a", "aac",
                    "-movflags", "+faststart", path], check=True)
    return path


def passes(*args):
    return subprocess.run(args, capture_output=True, text=True).returncode == 0


def checked(*films):
    return passes("python3", os.path.join(HERE, "check_bumper_films.py"), "--final", *films)


def pixel(source, *reading):
    """The colour of one picture as (r, g, b)."""
    raw = subprocess.run([*QUIET, *reading, "-i", source, "-frames:v", "1", "-vf", "scale=1:1", "-pix_fmt", "rgb24",
                          "-f", "rawvideo", "-"], capture_output=True, check=True).stdout
    return tuple(raw[:3])


def frames(folder, size):
    os.makedirs(folder)
    subprocess.run([*QUIET, "-f", "lavfi", "-i", f"color=c=0xC83C28:s={size}:r=30", "-frames:v", "150",
                    os.path.join(folder, "f%04d.png")], check=True)
    return folder


with tempfile.TemporaryDirectory() as tmp:
    at = lambda *parts: os.path.join(tmp, *parts)
    os.makedirs(at("films"))
    red, blue = film(at("films", "red.mp4"), "red"), film(at("films", "blue.mp4"), "blue")
    assert checked(red, blue), "two films in the shipping format pass as a set"
    assert not checked(film(at("untagged.mp4"), "red", tags="")), "a film that leaves its colours to the player's guess must not ship"
    assert not checked(red, shutil.copy(red, at("films", "red-again.mp4"))), "one film under two names is a stand-in, not a set"

    sound = at("sound.wav")
    subprocess.run([*QUIET, "-f", "lavfi", "-i", "sine=f=220", "-t", "5", sound], check=True)
    cut, big = at("cut", "climb.mp4"), frames(at("big"), "1920x1080")
    os.makedirs(at("cut"))
    assert passes(os.path.join(HERE, "cut-bumper-film.sh"), big, sound, cut, "--final"), "a film cut from good frames passes its own check"
    painted, shown = pixel(os.path.join(big, "f0030.png")), pixel(cut, "-ss", "1", "-colorspace", "bt709")
    assert max(abs(a - b) for a, b in zip(painted, shown)) <= 4, f"read as an HD film is read, {painted} comes out as {shown}"
    good = open(cut, "rb").read()
    assert not passes(os.path.join(HERE, "cut-bumper-film.sh"), frames(at("small"), "960x540"), sound, cut, "--final")
    assert open(cut, "rb").read() == good, "a film that fails its check must not take the place of one that passed"
    assert os.listdir(at("cut")) == ["climb.mp4"], "and nothing of it stays in the folder a release reads"

    # a busy picture (confetti, glitter) takes more room than a calm one: its film is cut smaller until it fits
    busy = at("busy")
    os.makedirs(busy)
    subprocess.run([*QUIET, "-f", "lavfi", "-i", "testsrc2=s=1920x1080:r=30,noise=alls=9:allf=t", "-frames:v", "150",
                    os.path.join(busy, "f%04d.png")], check=True)
    crowded = at("cut", "questions.mp4")
    assert passes(os.path.join(HERE, "cut-bumper-film.sh"), busy, sound, crowded, "--final"), "a busy film still ships, at the best quality that fits"
    assert os.path.getsize(crowded) <= 3_000_000
    os.remove(crowded)

    # a release ships the films of the show that exist, and says which are missing
    shutil.copy(red, at("films", "questions.mp4"))
    film(at("films", "climb.mp4"), "blue", size="960x540")
    assert not passes(STAGE, at("films"), at("app")) and not os.path.exists(at("app", "climb.mp4")), "a draft-sized film is not staged"
    shutil.copy(blue, at("films", "climb.mp4"))
    os.makedirs(at("app"), exist_ok=True)
    open(at("app", "spruchreif.mp4"), "wb").write(b"an older release's film")
    staged = subprocess.run([STAGE, at("films"), at("app")], capture_output=True, text=True)
    assert staged.returncode == 0, staged.stderr
    assert sorted(os.listdir(at("app"))) == ["climb.mp4", "questions.mp4"], "a film taken back for rework must not ship from an older copy"
    missing = [line for line in staged.stderr.splitlines() if "is missing" in line]
    total = int(staged.stdout.split(" of ")[1].split()[0])  # the script's own film count, so a new round does not break this
    assert len(missing) == total - 2 and any("spruchreif" in line for line in missing), staged.stderr
print("ok")
