"""Im Bilde's place: the developing tray under the safelight. It is rocked once the name stands."""
import bumper_place_studio
import kn_set_darkroom


def build(scene, M):
    # the highest thing here is the safelight hanging over the tray: he looks over the tray's far edge instead
    return bumper_place_studio.build(scene, M, kn_set_darkroom, "Darkroom", peek=(1.8, 8.4, 2.9))
