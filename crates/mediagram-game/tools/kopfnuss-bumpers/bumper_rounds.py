"""The films the game asks for, by the name it asks with (`Bumper::film` in kopfnuss_stage.rs): the name the film
shows, and the module that builds its place. Plain data: importable without Blender."""

ROUNDS = {
    "climb": ("Gipfelsturm", "place_climb"),
    "questions": ("Fragerunde", "place_questions"),
    "kritzelei": ("Kritzelei", "place_kritzelei"),
    "hot-seat": ("Hot Seat", "place_hot_seat"),
}
