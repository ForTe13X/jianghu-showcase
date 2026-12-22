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
from hm08.eyes import boatman_profile, eyes, lids, silhouette, smile
from hm08.enamel import enamel
from hm08.features import features
from hm08.crown import constable, crown, scholar
from hm08.complexion import complexion
from hm08.hands import sculpt
from hm08.motion import join_loops, walk_cycle
from hm08.robe import dress
from hm08.stride import PANELS, KEYS, tailor
from hm08.breeches import LAP, SIDES, WAIST
from hm08.climb import KEYS as LIFT, PARTS as WALK, advance


def fitted(role):
    c = Character(role)
    walk_cycle(c)
    dress(c)
    if role == "scholar_su":
        scholar(c)
    elif role == "constable_zhan":
        constable(c)
    if role not in PRINCIPALS:
        sculpt(c)
        return c
    if c.seller:
        tailor(c)
    else:
        advance(c)
    crown(c)
    fingers = sculpt(c)
    if not c.seller:
        silhouette(c)
    eyes(c)
    lids(c)
    smile(c)
    features(c)
    enamel(c)
    complexion(c, fingers)
    if c.seller:
        boatman_profile(c)
    join_loops(c)
    return c


def facing(c, part, tri):
    """Check the sign, including on the return of a double-sided strip."""
    i, j, k = c.attr(part)[tri].transpose(1, 0, 2)
    cross = np.cross(j-i, k-i)
    size = np.linalg.norm(cross, axis=1)
    normal = c.attr(part, "NORMAL")[tri].mean(1)
    require(size.min() > .001 and np.all((cross*normal).sum(1) > .05*size),
            f"inverted or collapsed face on {part}")
    return size


def verify_stride(c):
    """Check the packed leg, its two moving layers and the tucked ends."""
    for name in WALK:
        mesh = c.parts[name]
        targets = c.prim(name)["targets"]
        require(tuple(mesh["extras"]["targetNames"]) == LIFT, name)
        require(mesh["weights"] == [0., 0.] and len(targets) == 2, name)
        for k, shape in enumerate(targets):
            p = c.read(shape["POSITION"])
            require(np.isfinite(p).all() and .01 < abs(p).max() < .24, name)
            require(np.isfinite(c.read(shape["NORMAL"])).all(), name)
            if name == "Trousers":
                own = np.split(p, 2)
                require(not np.any(own[1-k]), "opposite leg changes shape")
                require(not np.any(own[k][:WAIST+SIDES+1]), "saddle gap")
                require(not np.any(own[k][WAIST+LAP*(SIDES+1):]), "leg motion at shin")
            else:
                require(not np.any(p[:-28*73]), "lift reached sleeve")
    shape = c.attr("Trousers")
    halves = np.split(shape, 2)
    sections = [h[WAIST:].reshape(-1, SIDES+1, 3) for h in halves]
    seam = slice(SIDES//2, None)
    require(np.allclose(sections[0][0, seam], sections[1][0, seam], atol=.001),
            "open saddle")
    for name in ("Trousers", "SongXingteng_L", "SongXingteng_R"):
        require("COLOR_0" in c.prim(name)["attributes"], "leg lacks tailored finish")
        facing(c, name, c.tri(name))
        if name != "Trousers":
            shin = c.bones.index(name[-1]+"_Shin")
            bands = c.attr(name).reshape(-1, SIDES+1, 3)
            require(c.bind(name)[:, shin].min() > .999, name)
            foot = c.bones.index(name[-1]+"_Foot")
            knee, ankle = np.linalg.inv(c.inv[[shin, foot]])[:, :3, 3]
            axis = knee-ankle
            delta = c.attr(name)-ankle
            u = (delta@axis)/(axis@axis)
            r = np.linalg.norm(delta-u[:, None]*axis, axis=1)
            require(u.min() > 0. and u.max() < 1. and 68. < r.max() < 70.01,
                    "wrap escaped the shin clearance")
            require(len(bands) >= 25 and np.allclose(bands[:, 0], bands[:, -1], atol=.001),
                    "open wrap")
            require(np.all(np.diff(bands[1:-1, :, 1], axis=0) > 0.), "reversed turn")
            require(bands[0, :, 1].min() > 160. and bands[-1, :, 1].max() < 412., name)


def verify_traveller(c):
    verify_stride(c)
    name = "SongRiverMantle"
    n = next(n for n in c.doc["nodes"] if n["name"].endswith("_"+name))
    require(c.doc["meshes"][n["mesh"]] is c.parts[name] and n["skin"] == 0, name)
    cloth = c.attr(name)
    head = c.bones.index("Head")
    require(len(cloth) < 2800 and c.bind(name)[:, head].max() == 0., name)
    # Require the main panel itself, not one narrow belt tie, to reach
    # the rear hem. The upper and lower thirds share one connected cut.
    neighbours = [set() for _ in cloth]
    for a, b, d in c.tri(name):
        neighbours[a].update((b, d))
        neighbours[b].update((a, d))
        neighbours[d].update((a, b))
    stack = [np.argmax(cloth[:, 1])]
    seen = set(stack)
    while stack:
        adj = neighbours[stack.pop()] - seen
        seen.update(adj)
        stack.extend(adj)
    panel = cloth[list(seen)]
    hem = panel[(panel[:, 1] < 775.) & (panel[:, 2] < -190.) & (panel[:, 0] < 0.)]
    require(len(hem) >= 85 and np.ptp(hem[:, 0]) > 93., "short mantle")
    area = facing(c, name, c.tri(name))
    require(area.max() < 1300., "torn mantle")
    require(cloth[:, 1].min() > 606. and cloth[:, 1].max() < 1550., "extreme mantle")
    # Each lower front has its own edge. Check the actual packed
    # triangle indices and the influence of the opposite thigh.
    coat = "OuterGarment"
    cut = len(c.attr(coat))-28*73
    skirt = c.attr(coat)[cut:].reshape(28, 73, 3)
    hem = skirt[-3]
    require(hem[36, 0]-hem[35, 0] >= 75. and np.ptp(hem[:, 0]) >= 527.,
            "drawn-in hem")
    require(hem[:, 1].min() > 455. and abs(hem[35, 1]-hem[36, 1]) > 24.,
            "equal or overlong tails")
    tri = c.tri(coat)
    local = tri[tri.min(1)>=cut]-cut
    row, start = local.min(1)//73, (local%73).min(1)
    require(np.sum(start==35) == 10 and not np.any((start==35)&(row>=5)), "joined vents")
    require(len(local) == 27*72*2-44, "unexpected gap")
    weight = c.bind(coat)[cut:].reshape(28, 73, 27)
    for edge,side in [(35,"R"),(36,"L")]:
        thigh = c.bones.index(side+"_Thigh")
        require(weight[16:,edge,thigh].min() > .95, "split edge lacks support")
    facing(c, coat, local[(start>=32)&(start<=38)&(row>=5)]+cut)
    # Count and check both tied sections, including their rear faces.
    knot = "Topknot"
    tied = c.attr(knot)[12*65:].reshape(2, 35, 15, 3)
    t = c.tri(knot)
    require(tied[0, -1, :, 1].max() < 1594. and tied[1, -1, :, 1].max() < 1613.,
            "cropped tied locks")
    require(tied[:, :, :, 1].min() > 1575., "locks in collar")
    require(np.all(tied[:, 15:, :, 2] < -157.), "locks in scalp")
    require(c.bind(knot)[:, head].min() == 1., "unbound topknot")
    require(len(t) == 2*(11*64+2*34*14), "cut through tied hair")
    facing(c, knot, t)
    require(np.max(abs(tied[:, :, -1]-tied[:, :, 0])) < .0001, "split lock")
    mesh = c.parts[knot]
    morphs = c.prim(knot)["targets"]
    require(tuple(mesh["extras"]["targetNames"]) == ("LockLeft", "LockRight", "LockLift"),
            "unexpected lock order")
    require(mesh["weights"] == [0., 0., 0.], "hair moving at rest")
    offsets = np.array([c.read(v["POSITION"])*1000. for v in morphs])
    normals = np.array([c.read(v["NORMAL"]) for v in morphs])
    require(np.max(abs(offsets[:, :12*65])) == 0., "loose pin")
    rest = tied[:, :, :-1].mean(2)
    spans = np.linalg.norm(np.diff(rest, axis=1),axis=2)
    for m, delta in enumerate(offsets):
        moved = tied + delta[12*65:].reshape(tied.shape)
        normal = c.attr(knot, "NORMAL") + normals[m]
        require(np.max(abs(np.linalg.norm(normal, axis=1)-1.)) < .001, "hair normal")
        require(np.max(abs(moved[:, :, -1]-moved[:, :, 0])) < .0002, "hair seam")
        centre = moved[:, :, :-1].mean(2)
        span = np.linalg.norm(np.diff(centre, axis=1),axis=2)
        require(np.max(abs(span-spans)) < .002, "stretched hair")
        axis, side = ((0, -1.), (0, 1.), (2, -1.))[m]
        require(14. < side*(centre-rest)[0,-1,axis] < 55., "tip range")
    hair = "SongHairCap"
    slot = c.prim(hair)["material"]
    require(slot == c.prim("Topknot")["material"] != c.prim("CrownBand")["material"],
            "mixed metal and hair")
    pbr = c.doc["materials"][slot]["pbrMetallicRoughness"]
    require(pbr["metallicFactor"] == 0. and pbr["roughnessFactor"] > .6, "glossy hair")
    first = len(c.attr(hair)) - 8*29*11
    tri = c.tri(hair)
    tri = tri[tri.min(1) >= first]
    require(len(tri) == 8*28*10*2 and c.bind(hair)[first:, head].min() == 1., "temple locks")
    facing(c, hair, tri)
    q = c.attr(hair)[tri]
    # A conservative bound on distance from each whole triangle to the
    # joint, even when it turns. A tip cannot pass over the cornea.
    edge = np.linalg.norm(q-q[:, [1, 2, 0]], axis=2).max(1)
    for name in ("Eye.L", "Eye.R"):
        i = c.bones.index(name)
        m = c.inv[i]
        x = c.attr("Eyes")[c.bind("Eyes")[:, i] > .99]
        r = np.linalg.norm(x @ m[:3, :3].T + m[:3, 3], axis=1)
        far = np.linalg.norm(q @ m[:3, :3].T + m[:3, 3], axis=2).max(1)
        require((far-edge).min() > r.max()+7., name+" covered by lock")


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
        if c.seller and part in PANELS:
            require(tuple(mesh["extras"]["targetNames"]) == KEYS, part)
            require(mesh["weights"] == [0.]*len(KEYS), part)
            require(len(targets) == len(KEYS), part)
            for key in targets:
                fold = c.read(key["POSITION"])
                require(np.isfinite(fold).all() and abs(fold).max() < .4, part)
                require(np.isfinite(c.read(key["NORMAL"])).all(), part)
        if part in ("SongJiaolingLapel", "SongInnerCollar"):
            require(w[:, c.bones.index("Head")].max() == 0., part)
            facing(c, part, tri)
    if c.role in (*PRINCIPALS, "scholar_su", "constable_zhan"):
        facing(c, "SongHairCap", c.tri("SongHairCap"))
    if c.role == "constable_zhan":
        hair = c.attr("SongHairCap")
        # Full fitted scalp + sideburns (> 4096 verts so runtime headwear.rs preserves our exact fit)
        require(len(hair) > 4096 and hair[:, 2].min() < -165., "constable missing occiput/sideburns")
    # Guard against regression of VIS-09 floating waist belts & jagged <48-seg skirt hems
    from hm08.drape import PATTERN, section
    waist, _, z0, _, _ = PATTERN[c.role]
    skirt_ang = np.linspace(-np.pi, np.pi, 73)
    require(len(skirt_ang) - 1 >= 48, "jagged skirt hem (< 48 segs)")
    bound_r, _ = section(c, waist, z0, skirt_ang)
    for bname in ("MerchantWaistSash", "SongDiexieBelt", "ScholarDadaiSash"):
        if bname in c.parts:
            bp = c.attr(bname)
            ring_pts = bp[np.abs(bp[:, 1] - waist) <= 32.0]
            br = np.hypot(ring_pts[:, 0], ring_pts[:, 2] - z0)
            require(br.max() - bound_r.max() < 20.0, f"floating hula-hoop belt on {c.role}:{bname}")
    if c.role == "scholar_su":
        name = "DongpoJin"
        area = facing(c, name, c.tri(name))
        require(area.max() < 558. and len(c.attr(name)) < 2100, "coarse cloth")
        head = c.bones.index("Head")
        require(c.bind(name)[:, head].min() > .999, "unbound scholar cap")
        v = c.attr(name)
        require(v[:, 1].min() > 1665. and v[:, 1].max() < 1857., "wrong cap height")
        require(c.prim(name)["material"] != c.prim("SongHairCap")["material"], "hat materials")
    if c.role not in PRINCIPALS:
        require(len(c.parts["BodyMesh"]["weights"]) == 10, "changed secondary face")
        # Keep complete, consistently oriented digits on each wrist.
        body = c.bind("BodyMesh")
        tri = c.tri("BodyMesh")
        for hand in ("L_Hand", "R_Hand"):
            j = c.bones.index(hand)
            ids = body[:, j:j+3].sum(1) > .98
            fingers = tri[ids[tri].all(1)]
            require(3200 < len(fingers) < 3400, "incomplete palm")
            facing(c, "BodyMesh", fingers)
        return
    mesh = c.parts["BodyMesh"]
    extra = ["CounterGrip", "boatman_profile"] if c.seller else ["CounterGrip"]
    require(len(mesh["weights"]) == 10+len(extra) and
            mesh["extras"]["targetNames"][10:] == extra and not any(mesh["weights"][10:]), "order")
    if c.seller:
        key = c.prim("BodyMesh")["targets"][11]
        shift = c.read(key["POSITION"])
        require("sparse" in c.doc["accessors"][key["POSITION"]] and
                np.all(shift[c.attr("BodyMesh")[:, 1] < 1456.] == 0.), "identity spill")
    if c.role == "hero_xingzhe":
        verify_traveller(c)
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
