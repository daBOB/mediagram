"""Poster-Raten's place: the half-pasted billboard on its studio stage. The brush sweeps a strip once the name stands."""
import bumper_place_studio
import kn_set_billboard


def build(scene, M):
    # the board's lamps reach out in front of it: he looks over the board itself, from behind
    return bumper_place_studio.build(scene, M, kn_set_billboard, "Billboard", peek=(2.2, 8.0, 8.1))
