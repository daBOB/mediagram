"""Run with `python3 test_bumper_rounds.py` in this folder: plain asserts, no test runner."""
import os
import re

from bumper_rounds import ROUNDS

HERE = os.path.dirname(os.path.abspath(__file__))
assert "climb" in ROUNDS
for film, (name, place) in ROUNDS.items():
    assert name.strip(), film
    assert os.path.exists(os.path.join(HERE, place + ".py")), f"{film}: no {place}.py"

# every film the show asks for has a round and a place: the names are read from the show's own table
SHOW = open(os.path.join(HERE, "../../src/kopfnuss_show.rs")).read()
films = set(re.findall(r'film: "([a-z-]+)"', SHOW)) | set(re.findall(r'guest\("[^"]+", "([a-z-]+)"', SHOW))
assert len(films) == 13, sorted(films)
assert not films - set(ROUNDS), f"no round for {sorted(films - set(ROUNDS))}"
titles = dict(re.findall(r'guest\("([^"]+)", "([a-z-]+)"', SHOW))
for title, film in titles.items():
    assert ROUNDS[film][0] == title, f"{film}: the film shows '{ROUNDS[film][0]}', the show calls the step '{title}'"
assert ROUNDS["questions"][0] == "Qual der Wahl"
assert ROUNDS["stammpublikum"][0] == "Stammpublikum" and ROUNDS["climb"][0] == "Gipfelsturm"
assert "hot-seat" in ROUNDS and "hot-seat" not in films  # kept for the round that is still to come
# and a release looks for exactly those films
STAGE = open(os.path.join(HERE, "../../../../scripts/stage-kopfnuss-bumpers.sh")).read()
assert set(re.search(r"^FILMS=\(([^)]*)\)", STAGE, re.M).group(1).split()) == films, "the release's list is not the show's"
print("ok")
