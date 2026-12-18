"""Close the playable walk and counter actions without changing their durations."""
import numpy as np
from .glb import require, unit


def close_step(v, rotation):
    """Join the last pose to key three at the existing sampling cut.

    The GLB starts at 1/30 s. Keys one and two blend out of the setup
    pose, so the player repeats [3, end). The endpoint and key three
    represent the *same* time. Refit the three intervals on either side
    together with the incoming and outgoing velocities. No retiming.
    """
    result = v.copy()
    # Anchor the six intervals between keys 34 and 6. Neighbours
    # 33 and 7 give the tangents on either side of the join.
    p, a, b, q = v[-5], v[-4], v[5], v[6]
    if rotation:
        def near(x):
            return -x if x @ a < 0. else x
        p, b, q = map(near, (p, b, q))
    t = np.arange(1, 6, dtype=float)[:, None]/6.
    curve = a + (b-a)*(3*t*t-2*t**3)
    curve += 6.*(t*(1.-t)**2*(a-p) - t*t*(1.-t)*(q-b))
    if rotation:
        curve = unit(curve)
        # glTF interpolates across either quaternion hemisphere.
        turns = np.vstack([a, curve, b])
        require((np.abs((turns[1:]*turns[:-1]).sum(1)) > .97).all(), "abrupt step")
    result[-3:] = curve[:3]
    result[2:5] = curve[2:]
    return result


def walk_cycle(ch):
    """Fix only the walking loop, keeping all original channel times."""
    clips = [a for a in ch.doc["animations"] if a["name"] == "Walk_Natural"]
    require(len(clips) == 1, "missing walk")
    clip = clips[0]
    joints = set()
    changed = set()
    for channel in clip["channels"]:
        target = channel["target"]
        node = ch.doc["nodes"][target["node"]]["name"]
        path = target["path"]
        if not (path == "rotation" or path == "translation" and node == "Hips"):
            continue
        s = clip["samplers"][channel["sampler"]]
        keys = ch.read(s["input"]).ravel()
        if len(keys) <= 2:
            continue
        require(len(keys) == 37 and np.allclose(keys*30., np.arange(1, 38))
                and s.get("interpolation", "LINEAR") == "LINEAR", "unknown step times")
        joints.add((node, path))
        if channel["sampler"] in changed:
            continue
        changed.add(channel["sampler"])
        v = ch.read(s["output"])
        rotation = path == "rotation"
        require(len(v) == len(keys), "incomplete step")
        new = close_step(v, rotation)
        if np.array_equal(new, v):
            continue
        s["output"] = ch.add(new)
        packed = ch.read(s["output"])
        require(np.array_equal(packed[2], packed[-1]), "open walking loop")
        require(np.array_equal(v[5:-3], packed[5:-3]), "changed midstep")
        if rotation:
            require(np.allclose(np.linalg.norm(packed, axis=1), 1., atol=1e-5),
                    "invalid walking rotation")
    require(all((bone, "rotation") in joints for bone in ch.bones[:4]+ch.bones[5:8])
            and ("Hips", "translation") in joints, "missing walking joints")


def join_loops(ch):
    if not ch.seller:
        return
    edits = 0
    for animation in ch.doc["animations"][2:4]:
        require(animation["name"] in ("Converse_Natural", "Work_Tending"), "unexpected clip")
        done = set()
        for c in animation["channels"]:
            index = c["sampler"]
            if index in done:
                continue
            done.add(index)
            s = animation["samplers"][index]
            v = ch.read(s["output"])
            if len(v) <= 2 or s.get("interpolation") == "STEP":
                continue
            rotation = c["target"]["path"] == "rotation"
            require(rotation or c["target"]["path"] == "translation", "bad channel")
            require(len(v) == 73 and s["interpolation"] == "LINEAR", "unfamiliar timing")
            # The first three samples lead from the scene pose into the
            # sustained gesture. The first key is already one frame late.
            # Join from the end at rest, preserving velocity at key four.
            if rotation:
                v[:] = unit(v)
            start = v[-1]
            end = v[3]
            if rotation and start @ end < 0.:
                start = -start
            t = np.arange(3)[:, None] / 3.
            v[:3] = (start + (3*t*t-2*t**3)*(end-start)
                     + (t**3-t*t)*3*(v[4]-end))
            if rotation:
                v[:3] = unit(v[:3])
                require((v[1:4]*v[:3]).sum(1).min() > .998, "hard rotation")
            require(np.linalg.norm(v[0]-start) < 1e-6, "open loop")
            s["output"] = ch.add(v)
            edits += 1
    require(40 < edits <= 56, "lost motion channels")
