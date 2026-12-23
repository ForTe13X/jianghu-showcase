"""Dress the West Lake gate in its surveyed local frame. No runtime scene edits.

Run alongside fit_song_light.py with --write to refresh the derived model.
The second instance of the original festival gate is in a different region.
"""
import argparse
import hashlib
from io import BytesIO
from math import cos, pi, sin, sqrt
import struct

if __package__:
    from .fit_song_light import MODELS, pack, refresh, unpack
else:
    from fit_song_light import MODELS, pack, refresh, unpack

SOURCE = MODELS / "m84_interactive_festivals/m84_lantern_pier_boarding_arch.glb"
OUTPUT = MODELS / "song_light/linan_pier.glb"
SLATE = (0.124, 0.157, 0.165)
RIDGE = (0.155, 0.185, 0.180)
SHADOW = (0.044, 0.034, 0.028)
LACQUER = (0.228, 0.048, 0.025)
OCHRE = (0.414, 0.224, 0.056)
BRONZE = (0.110, 0.087, 0.051)


def add(a, b):
    return tuple(x+y for x, y in zip(a, b))


def sub(a, b):
    return tuple(x-y for x, y in zip(a, b))


def dot(a, b):
    return sum(x*y for x, y in zip(a, b))


def cross(a, b):
    x, y, z = a
    p, q, r = b
    return (y*r-z*q, z*p-x*r, x*q-y*p)


def unit(v):
    length = sqrt(dot(v, v))
    if length < 0.000001:
        raise ValueError("collapsed trim")
    return tuple(x/length for x in v)


X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)


class Finish:
    def __init__(self):
        self.xyz, self.normal, self.tint, self.indices = [], [], [], []
        self.uv = []

    def face(self, ring, out, colour):
        n = unit(cross(sub(ring[1], ring[0]), sub(ring[2], ring[0])))
        if dot(n, out) < 0:
            n = tuple(-v for v in n)
            ring = ring[::-1]
        start = len(self.xyz)
        self.xyz.extend(ring)
        self.normal.extend([n]*len(ring))
        self.tint.extend([tuple(round(c*255) for c in colour)+(255,)]*len(ring))
        for i in range(2, len(ring)):
            self.indices.extend([(start,), (start+i-1,), (start+i,)])

    def strip(self, a, b, colour, cap=(False, False)):
        # Clockwise or counter-clockwise rings with a constant section count.
        mid = tuple(sum(row)/len(row) for row in zip(*a))
        for i in range(len(a)):
            j = (i+1) % len(a)
            self.face([a[i], a[j], b[j], b[i]], sub(a[i], mid), colour)
        if cap[0]:
            self.face(a, sub(a[0], b[0]), colour)
        if cap[1]:
            self.face(b, sub(b[0], a[0]), colour)

    def beam(self, points, profile, colour, across=X, up=Y):
        section = [tuple(u*i + v*j for i, j in zip(across, up)) for u, v in profile]
        rings = [[add(p, off) for off in section] for p in points]
        for k, (a, b) in enumerate(zip(rings, rings[1:])):
            self.strip(a, b, colour, (k == 0, k == len(rings)-2))

    def append_to(self, meta, buf, material):
        def column(values, fmt, target=34962, normalized=False):
            buf.extend(b"\0" * (-len(buf) % 4))
            offset = len(buf)
            row = struct.Struct("<"+fmt)
            for value in values:
                buf.extend(row.pack(*value))
            view = {"buffer": 0, "byteOffset": offset, "byteLength": len(buf)-offset, "target": target}
            acc = {"bufferView": len(meta["bufferViews"]), "count": len(values),
                   "componentType": {"f": 5126, "B": 5121, "H": 5123}[fmt[-1]],
                   "type": {"3f": "VEC3", "H": "SCALAR", "4B": "VEC4", "2f": "VEC2"}[fmt]}
            meta["bufferViews"].append(view)
            if normalized:
                acc["normalized"] = True
            if values is self.xyz:
                points = list(row.iter_unpack(buf[offset:]))
                acc["min"] = [min(v) for v in zip(*points)]
                acc["max"] = [max(v) for v in zip(*points)]
            meta["accessors"].append(acc)
            return len(meta["accessors"])-1

        return {"attributes": {**({"TEXCOORD_0": column(self.uv, "2f")} if self.uv else {}),
                               "POSITION": column(self.xyz, "3f"),
                               "NORMAL": column(self.normal, "3f"),
                               "COLOR_0": column(self.tint, "4B", normalized=True)},
                "indices": column(self.indices, "H", 34963), "material": material}


def bar(r, h):
    return [(-r, -h), (r, -h), (r, h), (-r, h)]


def bevel(r, n):
    return [(r*cos(i*2*pi/n), r*sin(i*2*pi/n)) for i in range(n)]


def roof():
    m = Finish()
    # Width is in local units. The pier instance stretches only X by 1.32.
    half = 2.00
    xs = [half*i/12 for i in range(-12, 13)]
    runs = [0., 0.20, 0.42, 0.65, 0.84]

    def camber(x, z):
        return 3.576 - 0.77*z + 0.258*z*z + (x/half)**6 * (0.104 + 0.12*z)

    def top(x, z, side, dy=0.):
        return (x, camber(x, z)+dy, side*z)

    for side in (-1, 1):
        for i, (x, y) in enumerate(zip(xs, xs[1:])):
            shade = 0.91+0.02*((i*13+side) % 9)
            for z, w in zip(runs, runs[1:]):
                for dy, n, c in [(0., Y, tuple(shade*k for k in SLATE)),
                                 (-0.122, (0, -1, 0), SHADOW)]:
                    m.face([top(a, b, side, dy) for a, b in ((x,z),(x,w),(y,w),(y,z))], n, c)
            m.face([top(x, 0.84, side), top(x, 0.84, side, -0.122),
                    top(y, 0.84, side, -0.122), top(y, 0.84, side)], (0,0,side), LACQUER)
        for x in (-half, half):
            for z, w in zip(runs, runs[1:]):
                m.face([top(x, z, side), top(x, w, side), top(x, w, side, -0.122),
                        top(x, z, side, -0.122)], (x, 0, 0), LACQUER)
        # Tiled cover rolls, round terminal caps and exposed rafter tails.
        for x in xs:
            m.beam([top(x, z, side, 0.006) for z in runs],
                   [(-0.044,-0.020),(-0.041,0.018),(-0.022,0.045),
                    (0.,0.052),(0.022,0.045),(0.041,0.018),(0.044,-0.020)], RIDGE)
            m.beam([top(x,z,side,-0.013) for z in [0.826,0.868]], bevel(0.058,8), RIDGE)
            m.beam([top(x,z,side,-0.135) for z in runs[:-1]+[0.80]], bar(0.026,0.023), BRONZE)
        m.beam([top(x,0.839,side,-0.098) for x in xs], bar(0.021,0.016), OCHRE, Z)
        # Pair the projecting bracket arms with the actual column axes.
        for x in [-1.52,1.52]:
            for h, length, r in [(2.973,0.49,0.113),(3.057,0.680,0.080)]:
                m.beam([(x,h,0.),(x,h+0.041,side*length)],bar(r,0.048),LACQUER)
        m.beam([(x,3.143,side*0.49) for x in (-1.82,1.82)],bar(0.060,0.053),SHADOW,Z)
    # One bearing for the two shoulders. Seat its foot in the arms
    # and run it just into the underside of the ridge.
    for x in (-1.52,1.52):
        m.beam([(x,3.08,0.),(x,camber(x,0.)-0.098,0.)],bar(0.098,0.090),BRONZE,X,Z)
    m.beam([(x,camber(x,0.)+0.028,0.) for x in xs],bevel(0.118,8),RIDGE,Z)
    for side in (-1,1):
        m.beam([(side*x,3.65+h,0.) for x,h in [(1.72,0.),(1.93,0.077),(2.038,0.236)]],
               [(0.,-0.115),(0.105,0.),(0.,0.138),(-0.105,0.)],BRONZE,Z)
    return m


def hangers():
    # The old lanterns floated 80 mm below the lintel.
    cage = Finish()
    for x in [-1.12, 1.12]:
        cage.beam([(x,2.45,0.), (x,2.56,0.)],bar(0.019,0.019),BRONZE,X,Z)
        for y, r in [(2.47,0.209), (2.09,0.169)]:
            cage.beam([(x,y-0.018,0.),(x,y+0.018,0.)],bevel(r,12),BRONZE,X,Z)
        for dx, dz in bevel(1.,12):
            cage.beam([(x+0.163*dx,2.09,0.163*dz), (x+0.203*dx,2.47,0.203*dz)],
                      bar(0.008,0.008),LACQUER,X,Z)
    return cage


def inscription(meta, buf):
    # The local serif is the same one used for the journey headings.
    # Front and back carry the same inscription, read from the right.
    from PIL import Image, ImageDraw, ImageFont

    font_path = MODELS.parent / "fonts/noto_serif_sc_song.ttf"
    font = ImageFont.truetype(str(font_path), 104)
    plaque = Image.new("RGB",(650,128),(42,28,23))
    pen = ImageDraw.Draw(plaque)
    pen.rectangle((3,3,646,124), outline=(173,110,49), width=4)
    pen.rectangle((11,11,638,116), outline=(117,74,49), width=2)
    for i, glyph in enumerate("西湖渡"):
        if bytes(font.getmask(glyph)) == bytes(font.getmask("\uffff")):
            raise ValueError(f"missing plaque glyph {glyph}")
        centre = 325+166*(1-i)
        l,t,r,b = pen.textbbox((0,0),glyph,font=font)
        pen.text((centre-(l+r)/2,64-(t+b)/2),glyph,(249,203,115),font=font,stroke_width=1)
    encoded = BytesIO()
    plaque.save(encoded, "PNG")
    data = encoded.getvalue()
    buf.extend(b"\0" * (-len(buf) % 4))
    meta["images"].append({"bufferView": len(meta["bufferViews"]), "mimeType": "image/png"})
    meta["bufferViews"].append({"buffer": 0, "byteOffset": len(buf), "byteLength": len(data)})
    buf.extend(data)
    meta["textures"].append({"source": len(meta["images"])-1, "sampler": 0})
    meta["materials"].append({
        "name":"Lacquer",
        "pbrMetallicRoughness":{"baseColorTexture":{"index":len(meta["textures"])-1},
                                 "metallicFactor":0.12,"roughnessFactor":0.55}})
    sign = Finish()
    for side in [-1,1]:
        def v(x,y):
            return (x*side, y, 0.177*side)
        sign.face([v(-0.622,2.689),v(0.622,2.689),v(0.622,3.012),v(-0.622,3.012)],
                  (0.,0.,side), (1.,1.,1.))
        sign.uv.extend([(0.,1.),(1.,1.),(1.,0.),(0.,0.)])
    return sign.append_to(meta, buf, len(meta["materials"])-1)


def detach_lintels(meta, buf, mesh):
    """Keep the posts in place when the two overhead nodes cut away.

    Split the indexed frame at the connected components of the timber
    reaching foot level. UV seams duplicate vertices in the source, so
    use welded positions when following the grain up to the post caps.
    Only two index buffers are new. The position and material bindings
    of every triangle stay intact.
    """
    (source,) = mesh["pier_vermilion_frame"]["primitives"]

    def read(index, fmt, storage, kind):
        a = meta["accessors"][index]
        v = meta["bufferViews"][a["bufferView"]]
        size = struct.calcsize("<"+fmt)
        start = v.get("byteOffset", 0)
        length = size*a["count"]
        if (a["componentType"] != storage or a["type"] != kind or
                "sparse" in a or a.get("byteOffset", 0) or v["buffer"] or
                v.get("byteStride", size) != size or v["byteLength"] != length):
            raise ValueError("unexpected frame accessor")
        return list(struct.iter_unpack("<"+fmt, buf[start:start+length]))

    xyz = read(source["attributes"]["POSITION"], "3f", 5126, "VEC3")
    ids = read(source["indices"], "H", 5123, "SCALAR")
    if len(ids) != 480 or len(xyz) != 228 or source.get("mode", 4) != 4:
        raise ValueError("resurvey the pier frame")
    faces = [tuple(v for v, in ids[i:i+3]) for i in range(0, len(ids), 3)]
    posts = {p for p in xyz if p[1] < 1.90}
    for _ in range(len(xyz)):
        before = len(posts)
        for tri in faces:
            if any(xyz[i] in posts for i in tri):
                posts.update(xyz[i] for i in tri)
        if before == len(posts):
            break
    upright = [tri for tri in faces if xyz[tri[0]] in posts]
    crosspieces = [tri for tri in faces if xyz[tri[0]] not in posts]
    if (len(upright), len(crosspieces)) != (112, 48) or any(
            xyz[i][1] < 2.549 for tri in crosspieces for i in tri):
        raise ValueError("resurvey the lintels")

    def part(tris):
        buf.extend(b"\0" * (-len(buf) % 4))
        offset = len(buf)
        for tri in tris:
            buf.extend(struct.pack("<3H", *tri))
        view = len(meta["bufferViews"])
        meta["bufferViews"].append({"buffer": 0, "byteOffset": offset,
                                    "byteLength": len(buf)-offset, "target": 34963})
        meta["accessors"].append({"bufferView": view, "count": len(tris)*3,
                                  "componentType": 5123, "type": "SCALAR"})
        return dict(source, indices=len(meta["accessors"])-1)

    mesh["pier_vermilion_frame"]["primitives"] = [part(upright)]
    mesh["pier_roof"]["primitives"].append(part(crosspieces))


def fit(source):
    meta, raw = unpack(source)
    buf = bytearray(raw)
    mesh = {m["name"]:m for m in meta["meshes"]}
    mat = {m["name"]:m for m in meta["materials"]}
    gilt = meta["materials"].index(mat["PierGiltPlaque"])
    mat["PierGiltPlaque"]["pbrMetallicRoughness"].update(
        baseColorFactor=[0.805,0.478,0.122,1.],metallicFactor=0.60,roughnessFactor=0.48)
    stone = mat["PierStonePlinth"]["pbrMetallicRoughness"]
    stone.update(baseColorFactor=[0.243,0.245,0.202,1.],roughnessFactor=0.80)
    lamp = mat["PierPalaceLantern"]
    lamp["extensions"]["KHR_materials_emissive_strength"]["emissiveStrength"] = 1.26
    lamp["emissiveFactor"] = [1.,0.475,0.131]
    lamp["pbrMetallicRoughness"].update(roughnessFactor=0.58,baseColorFactor=[0.89,0.61,0.31,1.])
    meta["materials"].append({"name":"PierJoinery",
                              "pbrMetallicRoughness":{"metallicFactor":0.04,"roughnessFactor":0.69}})
    finish = len(meta["materials"])-1
    # Preserve both original cutaway nodes. All parts below headroom
    # remain in the same world frame with the same collision geometry.
    mesh["pier_roof"]["primitives"] = [roof().append_to(meta,buf,finish)]
    detach_lintels(meta, buf, mesh)
    mesh["pier_palace_lanterns"]["primitives"].append(hangers().append_to(meta,buf,finish))
    plaque_mesh = mesh["pier_gilt_plaque"]
    frame = Finish()
    frame.beam([(0.,2.85,-0.170),(0.,2.85,0.173)],bar(0.632,0.173),(1.,1.,1.))
    plaque_mesh["primitives"] = [frame.append_to(meta,buf,gilt),inscription(meta,buf)]
    meta["asset"].setdefault("extras",{})["pier_source_sha256"] = hashlib.sha256(source).hexdigest()
    buf.extend(b"\0" * (-len(buf) % 4))
    meta["buffers"][0]["byteLength"] = len(buf)
    return pack(meta,buf)


def verify_output(saved_raw: bytes, regen_raw: bytes) -> tuple[bool, str]:
    """Verify saved linan_pier.glb against fresh regeneration.

    Accepts exact byte parity OR exact non-PNG geometry/material/metadata parity
    with bounded FreeType plaque glyph-edge AA tolerance (<0.25% pixels,
    mean channel delta <0.05), matching `test_fit_song_light.py`.
    """
    if saved_raw == regen_raw:
        return True, "exact"

    saved_meta, saved_buf = unpack(saved_raw)
    regen_meta, regen_buf = unpack(regen_raw)

    saved_imgs = saved_meta.get("images") or []
    regen_imgs = regen_meta.get("images") or []
    if not saved_imgs or not regen_imgs:
        return False, "missing inscription image metadata"
    img_bv_idx = saved_imgs[-1].get("bufferView")
    if img_bv_idx != regen_imgs[-1].get("bufferView"):
        return False, "inscription bufferView index drifted"

    def _strip_png_offsets(meta):
        cleaned = {k: v for k, v in meta.items() if k not in ("buffers", "bufferViews")}
        bvs = []
        for idx, bv in enumerate(meta.get("bufferViews", [])):
            if idx == img_bv_idx:
                bvs.append({k: v for k, v in bv.items() if k != "byteLength"})
            elif idx > img_bv_idx:
                bvs.append({k: v for k, v in bv.items() if k != "byteOffset"})
            else:
                bvs.append(bv)
        cleaned["bufferViews"] = bvs
        return cleaned

    if _strip_png_offsets(saved_meta) != _strip_png_offsets(regen_meta):
        return False, "non-PNG glTF JSON metadata drifted"

    for idx, (sbv, rbv) in enumerate(zip(saved_meta["bufferViews"], regen_meta["bufferViews"])):
        if idx == img_bv_idx:
            continue
        s_off = sbv.get("byteOffset", 0)
        r_off = rbv.get("byteOffset", 0)
        if saved_buf[s_off : s_off + sbv["byteLength"]] != regen_buf[r_off : r_off + rbv["byteLength"]]:
            return False, f"non-PNG bufferView {idx} drifted"

    from PIL import Image

    s_bv = saved_meta["bufferViews"][img_bv_idx]
    r_bv = regen_meta["bufferViews"][img_bv_idx]
    s_img = Image.open(BytesIO(saved_buf[s_bv["byteOffset"] : s_bv["byteOffset"] + s_bv["byteLength"]]))
    r_img = Image.open(BytesIO(regen_buf[r_bv["byteOffset"] : r_bv["byteOffset"] + r_bv["byteLength"]]))
    if s_img.size != (650, 128) or r_img.size != (650, 128) or s_img.mode != r_img.mode:
        return False, f"inscription image header mismatch ({s_img.size}/{s_img.mode} vs {r_img.size}/{r_img.mode})"

    s_px = list(s_img.getdata())
    r_px = list(r_img.getdata())
    total_px = len(s_px)
    diff_px = 0
    abs_sum = 0
    for a, b in zip(s_px, r_px):
        d = max(abs(a[0] - b[0]), abs(a[1] - b[1]), abs(a[2] - b[2]))
        if d > 0:
            diff_px += 1
            abs_sum += abs(a[0] - b[0]) + abs(a[1] - b[1]) + abs(a[2] - b[2])
    diff_ratio = diff_px / total_px
    mean_diff = abs_sum / (total_px * 3)
    if diff_ratio >= 0.0025 or mean_diff >= 0.05:
        return (
            False,
            f"inscription raster diverged beyond FreeType AA tolerance "
            f"({diff_px}/{total_px} px, mean_delta={mean_diff:.4f})",
        )
    return True, f"geometry-exact + FreeType AA within tolerance ({diff_px}/{total_px} px, mean_delta={mean_diff:.4f})"


if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--write", action="store_true")
    result = fit(SOURCE.read_bytes())
    if ap.parse_args().write and (not OUTPUT.is_file() or OUTPUT.read_bytes() != result):
        refresh(OUTPUT, result)
    if not OUTPUT.is_file():
        raise SystemExit("run fit_pier.py --write to update the Linan gate")
    ok, detail = verify_output(OUTPUT.read_bytes(), result)
    if not ok:
        raise SystemExit(f"run fit_pier.py --write to update the Linan gate ({detail})")
    print(f"Verified {OUTPUT.name} ({OUTPUT.stat().st_size} bytes, {detail})")
