"""Stammpublikum's place: the door hall in the evening, its boards lit and the runners out (bumper_place_hall.py)."""
import bumper_place_hall
import kn_set_evening


def build(scene, M):
    return bumper_place_hall.build(scene, M, kn_set_evening, "Evening", "Evening", sky=("#0c0920", "#080616", "#03020a"), lamps=.3)
