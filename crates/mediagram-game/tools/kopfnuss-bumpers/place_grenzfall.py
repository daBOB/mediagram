"""Grenzfall's place: the barrier on its studio stage. It lifts once the name stands."""
import bumper_place_studio
import kn_set_border


def build(scene, M):
    return bumper_place_studio.build(scene, M, kn_set_border, "Border")
