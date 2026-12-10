"""Preisfrage's place: the opened parcel on its conveyor. The next one rides in once the name stands."""
import bumper_place_studio
import kn_set_depot


def build(scene, M):
    return bumper_place_studio.build(scene, M, kn_set_depot, "Depot")
