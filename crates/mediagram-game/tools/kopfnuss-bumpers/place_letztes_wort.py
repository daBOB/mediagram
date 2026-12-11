"""Letztes Wort's place: the speaker's chair and the clock without hands. The chair turns once the name stands."""
import bumper_place_studio
import kn_set_council


def build(scene, M):
    return bumper_place_studio.build(scene, M, kn_set_council, "Council")
