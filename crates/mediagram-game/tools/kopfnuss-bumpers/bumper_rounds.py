"""The films the game asks for, by the name it asks with (`ShowStep::film` in kopfnuss_show.rs): the name the film
shows, and the module that builds its place. Plain Python: importable without Blender."""
import json
import os

ROUNDS = {
    "questions": ("Qual der Wahl", "place_questions"),
    "kritzelei": ("Kritzelei", "place_kritzelei"),
    "gleich-und-gleich": ("Gleich und Gleich", "place_gleich_und_gleich"),
    "der-reihe-nach": ("Der Reihe nach", "place_der_reihe_nach"),
    "stammpublikum": ("Stammpublikum", "place_stammpublikum"),
    "spruchreif": ("Spruchreif", "place_spruchreif"),
    "poster-raten": ("Poster-Raten", "place_poster_raten"),
    "grenzfall": ("Grenzfall", "place_grenzfall"),
    "letztes-wort": ("Letztes Wort", "place_letztes_wort"),
    "preisfrage": ("Preisfrage", "place_preisfrage"),
    "eulenspiegel": ("Eulenspiegel", "place_eulenspiegel"),
    "im-bilde": ("Im Bilde", "place_im_bilde"),
    "climb": ("Gipfelsturm", "place_climb"),
    "hot-seat": ("Hot Seat", "place_hot_seat"),  # not in the show yet: its round is still to come
}
MANIFEST = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)),
                                         "../../../../assets/game-night/kopfnuss-bumpers/sound/manifest.json"))


def said_s(film):
    """How long the film's voice take needs to say the name, in seconds; 1 while there is no take yet, so a
    place can be looked at before its name has a voice."""
    takes = json.load(open(MANIFEST)) if os.path.exists(MANIFEST) else {}
    return float(takes.get("voice-" + film, {}).get("said_s", 1.0))
