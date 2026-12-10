"""Eulenspiegel's place: the wavy mirror with the owl on top. It wobbles once the name stands."""
import bumper_place_studio
import kn_set_mirrors


def build(scene, M):
    return bumper_place_studio.build(scene, M, kn_set_mirrors, "Mirrors")
