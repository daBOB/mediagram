"""Spruchreif's place: the potted pear tree on its studio stage. A pear drops into the basket once the name stands."""
import bumper_place_studio
import kn_set_orchard


def build(scene, M):
    return bumper_place_studio.build(scene, M, kn_set_orchard, "Orchard")
