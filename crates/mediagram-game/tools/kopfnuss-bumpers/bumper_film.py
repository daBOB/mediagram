"""The move every bumper shares: the name arrives letter by letter while the camera rises from the first letters
to the whole name, the walnut peeks out and calls it, comes over to read it, then flies at the lens and swallows it.
The dark of his mouth is the cut to the round."""
import math
import os
from dataclasses import dataclass
from typing import Callable

import bpy
from mathutils import Quaternion, Vector

import bumper_letters
import kn_common
import kn_host
import kn_lighting
from bumper_timeline import FPS, FRAMES, letter_frames, talk

ROW_WIDTH, MAX_SIZE = 15.6, 3.0  # as wide as the first film's name; a short name's letters grow to 1.2 times its
HOST_SIZE = 1.7
HINGE = Vector((0, .87, -.05))  # the jaw's hinge in the host's own space, near enough
EYES_UP = math.atan2(1.2, 9)    # how far above straight ahead the kit builds his gaze
LUNGE_FROM, LUNGE_TO = 112, 140
GAPE, TILT = 1.2, -.3           # how wide the jaw drops, and how far the head tips back with it
SAYS = .5                       # how far it drops on a syllable of the name


@dataclass
class Place:
    """Where a bumper plays. Every place faces -Y, and the name runs along X."""
    origin: Vector    # the middle of the name's foot line
    rise: float       # height gained from one letter to the next; 0 is a level row
    hidden: Vector    # the walnut's three marks: out of sight, eyes over the edge, over the end of the name
    peek: Vector
    hover: Vector
    cam_low: Vector   # the camera starts down by the first letters ...
    aim_low: Vector
    cam_hold: Vector  # ... and ends on the whole name
    aim_hold: Vector
    arrive: Callable[[bpy.types.Object, Vector, int, float], None] | None = None  # letter, foot, index, progress 0-1
    dress: Callable[[list], None] | None = None  # once, with every letter's foot: what stands under them
    step: Callable[[int], None] | None = None    # moves and keys the place's own props on a frame


def smooth(t):
    t = max(0.0, min(1.0, t))
    return t * t * (3 - 2 * t)


def span(f, a, b):
    return max(0.0, min(1.0, (f - a) / (b - a)))


def back_out(t, s=1.9):
    """0 to 1 with one overshoot: a letter landing."""
    t = max(0.0, min(1.0, t)) - 1
    return 1 + t * t * ((s + 1) * t + s)


def facing(direction, pitch=0.0):
    """Turn something whose front is -Y towards `direction`, then nod it by `pitch` (plus: front down)."""
    return direction.to_track_quat("-Y", "Z") @ Quaternion((1, 0, 0), pitch)


def drop_and_grow(obj, foot, _index, t):
    """A letter's arrival where the place has none of its own: it falls the last stretch and swells to size."""
    grow = back_out(t)
    obj.scale = (grow, grow, grow) if t > 0 else (0, 0, 0)
    obj.location = foot + Vector((0, 0, (1 - smooth(t)) * 1.4))


def camera_at(place, f):
    t = smooth(span(f, 1, 58))
    pos, aim = place.cam_low.lerp(place.cam_hold, t), place.aim_low.lerp(place.aim_hold, t)
    return pos.lerp(aim, span(f, 58, FRAMES) * .04), aim  # then a slow push, so the hold never stands still


def host_at(place, name_mid, f):
    """Where the walnut is, where he looks, the nod of his head and the angle of his jaw."""
    eye, _ = camera_at(place, f)
    bob = Vector((0, 0, math.sin(f * .21) * .1))
    if f < 70:
        pos = place.hidden.lerp(place.peek, smooth(span(f, 36, 60)))
        return pos + bob, eye, 0.0, .08
    if f < 100:
        t = smooth(span(f, 70, 98))
        pos = place.peek.lerp(place.hover, t) + Vector((0, 0, math.sin(t * math.pi) * 1.1))  # up and over
        look = eye.lerp(name_mid, smooth(span(f, 72, 90)))
        return pos + bob, look, 0.0, .08 + .12 * math.sin(t * math.pi)
    away = (place.hover - eye).normalized()
    ready = place.hover + away * 1.3 + Vector((0, 0, .45))  # leans back before he goes
    if f < LUNGE_FROM:
        t = smooth(span(f, 100, LUNGE_FROM))
        return place.hover.lerp(ready, t) + bob * (1 - t), name_mid.lerp(eye, t), 0.0, .08 + .26 * t
    wide = smooth(span(f, LUNGE_FROM + 3, LUNGE_TO - 2)) ** 2  # opens late: a full gape seen from afar reads as two bowls
    gape, tilt = .34 + (GAPE - .34) * wide, TILT * wide
    # he ends with the lens between palate and jaw: on the line that halves the open mouth, short of the hinge
    end_eye, _ = camera_at(place, LUNGE_TO)
    turn = facing(end_eye - ready, TILT)
    halfway = HINGE + .7 * Vector((0, -math.cos(GAPE / 2), -math.sin(GAPE / 2)))
    target = end_eye - turn @ (halfway * HOST_SIZE)
    t = span(f, LUNGE_FROM, LUNGE_TO)
    pos = ready.lerp(target, t ** 2.6)  # slow off the mark, fastest into the lens
    return pos, pos + (end_eye - ready), tilt, gape


def shoot(place, name, scene, said_s=1.0):
    """Stand the name, the walnut and the camera in the place and key frames 1 to FRAMES. His mouth moves for the
    `said_s` seconds his voice needs to call the name."""
    cams, cast = (kn_common.collection("COL_Bumper_" + part, scene) for part in ("Cameras", "Cast"))
    row = bumper_letters.row(name, ROW_WIDTH, MAX_SIZE, cast)
    middle = (len(row) - 1) / 2
    letters = [(obj, place.origin + offset + Vector((0, 0, place.rise * (i - middle))))
               for i, (obj, offset) in enumerate(row)]
    if place.dress:
        place.dress([foot for _, foot in letters])
    name_mid = place.origin + Vector((0, 0, .9))
    arrive, landings = place.arrive or drop_and_grow, letter_frames(len(letters))

    host = kn_host.build(cast)
    host.scale = (HOST_SIZE,) * 3
    host.rotation_mode = "QUATERNION"
    jaw = bpy.data.objects["WalnutJaw"]
    eyes = [o for o in cast.objects if o.name.startswith("EyeWhite")]
    cam = kn_lighting.camera("Camera_Bumper", cams, place.cam_hold, place.aim_hold, 43)
    cam.data.clip_start = .02
    cam.rotation_mode = "QUATERNION"
    scene.camera = cam

    last = {}
    for f in range(1, FRAMES + 1):
        pos, aim = camera_at(place, f)
        cam.location = pos
        cam.rotation_quaternion = (aim - pos).to_track_quat("-Z", "Y")
        where, look, nod, gape = host_at(place, name_mid, f)
        host.location = where
        host.rotation_quaternion = facing(look - where, nod)
        jaw.rotation_euler.x = max(gape, .08 + SAYS * talk(f / FPS, said_s))  # he calls the name, then goes on
        for obj in (cam, host):
            if obj.name in last and obj.rotation_quaternion.dot(last[obj.name]) < 0:
                obj.rotation_quaternion.negate()  # the same turn, the short way round: no spin inside a frame's blur
            last[obj.name] = obj.rotation_quaternion.copy()
            obj.keyframe_insert("location", frame=f)
            obj.keyframe_insert("rotation_quaternion", frame=f)
        jaw.keyframe_insert("rotation_euler", index=0, frame=f)
        for eye in eyes:
            eye.rotation_euler.x = EYES_UP - nod
            eye.keyframe_insert("rotation_euler", index=0, frame=f)
        for i, ((obj, foot), (start, land)) in enumerate(zip(letters, landings)):
            arrive(obj, foot, i, span(f, start, land))
            for path in ("location", "rotation_euler", "scale"):
                obj.keyframe_insert(path, frame=f)
        if place.step:
            place.step(f)


def _option(args, name, count, default):
    if name not in args:
        return default
    at = args.index(name)
    return args[at + 1:at + 1 + count]


def render(scene, out, args):
    """Stills (`--frames 1,53`, JPEG) or the film's frames (`--anim`, PNG, `--range A B`) into `out`."""
    scene.render.resolution_x, scene.render.resolution_y = (int(v) for v in _option(args, "--res", 2, (960, 540)))
    scene.render.resolution_percentage = 100
    scene.render.fps = FPS
    scene.cycles.samples = int(_option(args, "--samples", 1, [48])[0])
    scene.render.threads_mode = "FIXED"
    scene.render.threads = 14  # leave the desk usable
    scene.render.use_motion_blur = True
    scene.render.motion_blur_shutter = .5
    scene.render.use_persistent_data = True
    scene.frame_start, scene.frame_end = 1, FRAMES
    if "--anim" in args:
        scene.frame_start, scene.frame_end = (int(v) for v in _option(args, "--range", 2, (1, FRAMES)))
        scene.render.image_settings.file_format = "PNG"
        scene.render.filepath = os.path.join(out, "frames", "f")
        scene.render.use_overwrite = False  # a stopped render picks up where it stopped
        bpy.ops.render.render(animation=True)
        return
    scene.render.image_settings.file_format = "JPEG"
    scene.render.image_settings.quality = 92
    for f in (int(v) for v in _option(args, "--frames", 1, ["75"])[0].split(",")):
        scene.frame_set(f)
        scene.render.filepath = os.path.join(out, f"still-f{f:03d}.jpg")
        bpy.ops.render.render(write_still=True)
        print("BUMPER still", f, scene.render.filepath)
