"""Close the sampled counter actions without changing their durations."""
import numpy as np
from .glb import require, unit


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
