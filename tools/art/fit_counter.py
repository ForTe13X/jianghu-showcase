"""Produce fitted HM08 characters from the existing packed rigs.

From the repository root, with Python and NumPy, run
    python tools/art/fit_counter.py
to check the committed assets, or append --write to rebuild them.
Only the four derived *_fit.glb files can be replaced. No original is
modified. The original GLB must stay alongside each fitted one.
"""
import argparse
import hashlib
import os

for var in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS", "NUMEXPR_NUM_THREADS"):
    os.environ[var] = "1"

import numpy as np
from hm08.glb import ASSETS, GENERATOR, PRINCIPALS, ROLES, Character, header, require
from hm08.eyes import eyes, lids, smile
from hm08.enamel import enamel
from hm08.features import features
from hm08.crown import crown
from hm08.complexion import complexion
from hm08.hands import sculpt
from hm08.motion import join_loops
from hm08.robe import dress


def fitted(role):
    c = Character(role)
    dress(c)
    if role not in PRINCIPALS:
        return c
    crown(c)
    fingers = sculpt(c)
    eyes(c)
    lids(c)
    smile(c)
    features(c)
    enamel(c)
    complexion(c, fingers)
    join_loops(c)
    return c


def verify(c):
    """Check the fitted topology, not just the input asset."""
    for part in c.parts:
        p = c.attr(part)
        n = c.attr(part, "NORMAL")
        tri = c.tri(part)
        require(len(n) == len(p) and np.isfinite(p).all(), part)
        require(len(p) <= 20000 and tri.min() >= 0 and tri.max() < len(p), part)
        w = c.bind(part)
        require(np.min(w) >= 0. and np.max(abs(w.sum(1) - 1.)) < 2e-5, "invalid skin")
        mesh = c.parts[part]
        targets = c.prim(part).get("targets", ())
        require(len(targets) == len(mesh.get("weights", [])), part)
        for t in targets:
            for a in t.values():
                require(c.doc["accessors"][a]["count"] == len(p), "incomplete morph")
        if part in ("SongJiaolingLapel", "SongInnerCollar"):
            require(w[:, c.bones.index("Head")].max() == 0., part)
    if c.role not in PRINCIPALS:
        require(len(c.parts["BodyMesh"]["weights"]) == 10, "changed secondary face")
        return
    mesh = c.parts["BodyMesh"]
    require(len(mesh["weights"]) == 11 and mesh["extras"]["targetNames"][-1] == "CounterGrip", "order")
    gauge = c.attr("BodyMesh", "TEXCOORD_1")
    require(gauge.shape == (len(c.attr("BodyMesh")), 2)
            and gauge.min() >= 0. and gauge.max() <= 1., "invalid optical gauge")
    require(np.count_nonzero(gauge[:, 0] < .48) > 300 and
            np.count_nonzero(gauge[:, 1] > .24) > 300, "lost surface variation")
    t = c.prim("BodyMesh")["targets"][10]
    d = c.read(t["POSITION"])
    marks = [2311] if c.seller else [10467, 10263]
    uv = c.attr("BodyMesh", "TEXCOORD_0")
    distal = uv[:, 1] > .916
    require(np.count_nonzero(distal) == 2324 and np.all(uv[marks, 1] < .95),
            "missing fingers or dorsal map on a contact")
    joints = c.bind("BodyMesh")
    bones = ["R_Fingers"] if c.seller else ["L_Fingers", "L_Thumb"]
    for pin, bone in zip(marks, bones, strict=True):
        require(joints[pin, c.bones.index(bone)] == 1., "soft grip reference")
    for side in ("R", "L"):
        j = c.bones.index(side + "_Hand")
        require(c.bones[j-1:j+3] == [side + suffix for suffix in
                                    ("_Forearm", "_Hand", "_Fingers", "_Thumb")], "hand order")
        hand = joints[:, j:j+3].sum(1)
        palm = uv[(hand > .005) & ~distal]
        require(len(palm) > 700 and .706 < palm[:, 1].min() < .75
                and .88 < palm[:, 1].max() < .91 and np.ptp(palm[:, 0]) > .3,
                "collapsed wrist or hand projection")
        require(palm[:, 0].max() < .49 if side == "R" else palm[:, 0].min() > .51,
                "hand crossed the mirrored seam")
        require(np.count_nonzero((hand > .96) & (uv[:, 1] > .978)) > 130,
                "flat finger projection")
        require(np.count_nonzero((joints[:, j] > .15) & (joints[:, j+1] > .15)) > 30,
                "rigid knuckles")
    require(np.linalg.norm(d[marks]) < 1e-6, "grip moved contact")
    require(.01 < np.max(np.linalg.norm(d, axis=1)) < .14, "empty or extreme curl")
    for a in c.doc["animations"]:
        for channel in a["channels"]:
            sample = a["samplers"][channel["sampler"]]
            target = channel["target"]
            if target["path"] == "weights":
                i = c.doc["nodes"][target["node"]]["mesh"]
                count = len(c.doc["meshes"][i]["weights"])
                require(len(c.read(sample["input"]))*count == len(c.read(sample["output"])), "bad curve")
    # Both eyes are centred on their own joint and clear the socket at
    # neutral. Pin the retained local optical axis, not a camera target.
    for name in ("Eye.L", "Eye.R"):
        i = c.bones.index(name)
        x = c.attr("Eyes")[c.bind("Eyes")[:, i] > .99]
        m = c.inv[i]
        y = x @ m[:3, :3].T + m[:3, 3]
        require(np.linalg.norm(y[0]-[0., 14.92, 0.]) < .01, "bad eye axis")


def verify_packed(c, data):
    doc, start = header(data)
    for src, dst in zip(c.doc["bufferViews"], doc["bufferViews"], strict=True):
        if src["buffer"]:
            require(src == dst, "external range changed")
            continue
        i, j = src["byteOffset"], dst["byteOffset"] + start
        n = src["byteLength"]
        require(j % 4 == 0 and dst["byteLength"] == n and
                data[j:j+n] == c.payload[i:i+n], "moved view changed")


def publish(path, data):
    require(path.parent == ASSETS and not path.is_symlink(), "unsafe target")
    previous = None
    if path.exists():
        require(path.resolve().parent == ASSETS and path.stat().st_size <= 6_000_000, "invalid target")
        previous = path.read_bytes()
        old, _ = header(previous)
        require(old["asset"].get("generator") == GENERATOR, "would overwrite a different model")
        if data == previous:
            return
    temp = path.with_suffix(".glb.pending")
    with temp.open("xb") as out:
        out.write(data)
    require(temp.read_bytes() == data, "incomplete write")
    require(not path.is_symlink() and (path.read_bytes() if path.exists() else None) == previous,
            "concurrent modification")
    temp.replace(path)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true", help="publish only to the derived paths")
    opt = parser.parse_args()
    fitted_assets = {}
    for role in ROLES:
        c = fitted(role)
        verify(c)
        data = c.pack()
        verify_packed(c, data)
        require(len(data) <= 6_000_000, "excessive derived mesh")
        fitted_assets[c.path] = data
    for path, data in fitted_assets.items():
        if opt.write:
            publish(path, data)
        require(path.resolve().parent == ASSETS and path.stat().st_size == len(data)
                and path.read_bytes() == data, f"fitted asset out of date: {path.name}")
        print(path.name, len(data), hashlib.sha256(data).hexdigest())


if __name__ == "__main__":
    main()
