"""Bake the active armature to an OpenANImates Motion v1 file in Blender."""
import argparse
import json
import math
from pathlib import Path
import sys

import bpy
from mathutils import Matrix

sys.path.insert(0, str(Path(__file__).resolve().parent))
from openani_converter.skeleton import HUMANOID_ALIASES, detect_humanoid_mapping

# Blender -Y faces forward. The same pose faces +Z in the apartment.
AXES = Matrix(((1, 0, 0, 0), (0, 0, 1, 0), (0, -1, 0, 0), (0, 0, 0, 1)))
BONES = set(HUMANOID_ALIASES) | {"leftEye", "rightEye", "jaw", "leftThumbMetacarpal", "rightThumbMetacarpal"}


def mapping(arm):
    explicit = {}
    for bone in arm.data.bones:
        key = bone.get("openanimates_bone")
        if key is not None:
            if key not in BONES or key in explicit:
                raise ValueError(f"{bone.name} has an unknown or duplicate key {key!r}")
            explicit[key] = bone.name
    result = detect_humanoid_mapping(arm, set(), explicit)
    for name in BONES - set(result):
        if name in arm.data.bones and name not in result.values():
            result[name] = name
    return result


def pack(values, times):
    if all(value == values[0] for value in values):
        return {"times": [0], "values": values[:1]}
    return {"times": times, "values": values}


def bake(scene, arm, args):
    source = mapping(arm)
    keys = list(dict.fromkeys(args.bones or source))
    missing = (set(keys) | {"hips"}) - set(source)
    if missing:
        raise ValueError(f"Unmapped bones: {sorted(missing)}")
    if not any(k in source for k in ("leftFoot", "rightFoot")):
        raise ValueError("Map at least one foot to measure the hip height")

    fps = scene.render.fps / scene.render.fps_base
    span = scene.frame_end - scene.frame_start
    duration = span / fps
    steps = math.ceil(duration * args.fps)
    if not 0.1 <= duration <= 3600 or steps * len(keys) > 200_000:
        raise ValueError("Choose a shorter frame range or fewer bones")
    times = [round(duration * i / steps, 6) for i in range(steps + 1)]
    scene.frame_set(scene.frame_start)
    initial = arm.evaluated_get(bpy.context.evaluated_depsgraph_get()).matrix_world.copy()
    basis = AXES @ initial
    rest = {k: basis @ arm.data.bones[v].matrix_local for k, v in source.items()}
    feet = [rest[k].translation.y for k in ("leftFoot", "rightFoot") if k in rest]
    height = rest["hips"].translation.y - sum(feet) / len(feet)
    if height <= 1e-5:
        raise ValueError("Check orientation and bind pose. Hips must be above the ankles")

    # Collapse intervening controller and twist nodes into the closest mapped
    # parent. Keep that parent even when exporting only a subset of tracks.
    lookup = {name: key for key, name in source.items()}
    parents = {}
    for key in keys:
        parent = arm.data.bones[source[key]].parent
        while parent and parent.name not in lookup:
            parent = parent.parent
        parents[key] = lookup.get(parent.name) if parent and key != "hips" else None
    rotations = {k: [] for k in keys}
    moves = {k: [] for k in keys}
    previous = {}
    identity = Matrix.Identity(4)
    for i in range(steps + 1):
        frame = scene.frame_start + span * i / steps
        scene.frame_set(math.floor(frame), subframe=frame - math.floor(frame))
        posed = arm.evaluated_get(bpy.context.evaluated_depsgraph_get())
        world = AXES @ posed.matrix_world
        current = {k: world @ posed.pose.bones[name].matrix for k, name in source.items()}
        for key in keys:
            parent = parents[key]
            bind = rest.get(parent, identity)
            local_rest = bind.inverted() @ rest[key]
            local_now = current.get(parent, identity).inverted() @ current[key]
            axes = bind.to_quaternion()
            q = (axes @ local_now.to_quaternion() @ local_rest.to_quaternion().inverted() @ axes.inverted()).normalized()
            if key in previous and previous[key].dot(q) < 0:
                q.negate()
            previous[key] = q
            rotations[key].append([round(v, 6) for v in (q.x, q.y, q.z, q.w)])
            shift = (bind.to_3x3() @ (local_now.translation - local_rest.translation)) / height
            if key == "hips":
                if args.root_motion != "local":
                    shift.x = shift.z = 0
                if args.root_motion == "locked":
                    shift.y = 0
            if shift.length > 2:
                raise ValueError(f"{key} exceeds the local translation limit at frame {frame:.2f}")
            moves[key].append([round(v, 6) for v in shift])
    motion = {"version": 1, "duration": times[-1], "root_motion": args.root_motion,
              "rotations": {}, "translations": {}}
    for key in keys:
        if any(any(abs(c) > 1e-5 for c in q[:3]) for q in rotations[key]):
            motion["rotations"][key] = pack(rotations[key], times)
        if any(any(abs(c) > 1e-5 for c in v) for v in moves[key]):
            if key == "hips":
                motion["hips"] = pack(moves[key], times)
            else:
                motion["translations"][key] = pack(moves[key], times)
    if not (motion["rotations"] or motion["translations"] or "hips" in motion):
        raise ValueError("No motion relative to the bind pose in this range")
    return motion


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--armature", help="Object name, defaults to the active armature")
    parser.add_argument("--fps", type=int, default=30)
    parser.add_argument("--bones", nargs="+", help="Only these canonical bone names")
    parser.add_argument("--root-motion", choices=("local", "in_place", "locked"), default="in_place")
    args = parser.parse_args(sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else [])
    if not 1 <= args.fps <= 120 or args.output.suffix != ".json":
        parser.error("Use 1–120 fps and a .json output file")
    arm = bpy.data.objects.get(args.armature) if args.armature else bpy.context.active_object
    if not arm or arm.type != "ARMATURE":
        parser.error("Select an armature or pass --armature NAME")
    scene = bpy.context.scene
    original = scene.frame_current, scene.frame_subframe
    try:
        motion = bake(scene, arm, args)
    finally:
        scene.frame_set(original[0], subframe=original[1])
    payload = json.dumps(motion, separators=(",", ":"), allow_nan=False).encode("utf-8")
    if len(payload) > 2 * 1024 * 1024:
        parser.error("Motion exceeds 2 MiB. Reduce --fps, --bones or the frame range")
    args.output.parent.mkdir(exist_ok=True, parents=True)
    args.output.write_bytes(payload)
    print(f"OpenANImates {args.output} ({motion['duration']:.3f}s)")


if __name__ == "__main__":
    main()
