"""Build Gu's close-up straw hat in the actual HM08 head frame.

Run from the repository root with tools/art/fit_douli.py. Use --write to
replace just this asset. The original equipment and its bake stay intact.
"""
import argparse
import hashlib
import json
import os
import struct

for key in ("OMP_NUM_THREADS", "OPENBLAS_NUM_THREADS", "MKL_NUM_THREADS", "NUMEXPR_NUM_THREADS"):
    os.environ[key] = "1"

import numpy as np
from hm08.complexion import png
from hm08.crown import scalp
from hm08.glb import ASSETS, Character, require, unit


HAT = ASSETS / "linan_douli.glb"
TAU = np.pi * 2.
# Radius and height in mm above the rig's origin. The crown opens out
# from the hair, then flares and turns back under the rolled edge.
PROFILE = [
    (0, 1828, .97), (11, 1827, 1.), (23, 1824, .98), (39, 1816, 1.),
    (55, 1806, .97), (70, 1796, 1.), (83, 1785, .96), (98, 1772, .9),
    (107, 1764, .82), (114, 1757, .67), (122, 1750, .71),
    (130, 1743, .88), (145, 1731, .96), (165, 1717, .98),
    (185, 1705, .99), (207, 1693, 1.), (236, 1680, .94), (270, 1666, .88),
    (296, 1657, .86), (318, 1651, .81), (332, 1648, .79),
    (336, 1647, .63), (339, 1646, .44), (340, 1643, .39), (339, 1641, .29),
    (335, 1640, .24), (332, 1641, .31), (315, 1644, .41),
    (292, 1650, .39), (267, 1659, .38), (233, 1673, .34),
    (202, 1686, .32), (181, 1697, .34), (161, 1709, .29), (141, 1723, .27),
    (126, 1735, .24), (107, 1752, .25), (93, 1765, .25), (78, 1778, .24),
    (65, 1788, .24), (51, 1798, .24), (35, 1808, .24), (21, 1815, .23),
    (9, 1818, .24), (0, 1819, .23),
]


def weave():
    # Twelve repeats around the hat. Work in arclength down the bamboo,
    # not a box projected onto the actor. Pick out the over-under order
    # with height, leaving the colour in broad bands at walking distance.
    x, y = np.meshgrid((np.arange(256)+.5)/256., (np.arange(192)+.5)/192.)
    a = x*10. + .055*np.sin(TAU*y*2.)
    b = y*8. + .063*np.cos(TAU*x*3.)
    warp, weft = np.cos(TAU*a), np.cos(TAU*b)
    over = .5 + .5*np.tanh(3.8*np.cos(a*np.pi)*np.cos(b*np.pi))
    strip = warp*over + weft*(1.-over)
    shade = .93 + .048*strip + .027*np.sin(TAU*(x*20.+y))
    shade += .022*np.cos(TAU*(a*3.+.125*b)) * over
    shade += .019*np.sin(TAU*(x*2.+y))
    lift = .052*strip + .007*(warp + weft)
    dx = np.roll(lift, 1, 1) - np.roll(lift, -1, 1)
    dy = np.roll(lift, 1, 0) - np.roll(lift, -1, 0)
    normal = unit(np.stack((dx*2.6, dy*2.6, np.ones_like(dx)), axis=2))
    return png(shade[:, :, None]*[224., 180., 116.]), png((normal+1.)*127.5)


def surface(angle, radius, height):
    # Ripple the outer edge only slightly. Tip the rear lower, letting
    # daylight reach the eyes at the front, even as Gu nods.
    f = np.clip(radius/340., 0., 1.)
    u, v = np.sin(angle), np.cos(angle)
    lip = f**2.7 * (2.4*np.sin(3.*angle+.16) + 1.3*np.cos(7.*angle))
    rib = np.sin(24.*angle + f*.91) + .35*np.sin(48.*angle-.41)
    x = u*radius
    y = height + v*radius*.033 + lip + .63*rib*f
    z = -63. + v*radius
    return np.stack(np.broadcast_arrays(x, y, z), axis=2)


class Loom:
    """One primitive for the reed, dyed binding, silk tie and piping."""
    def __init__(self, ch):
        self.head = ch.inv[ch.bones.index("Head")]
        self.surfaces = []
        self.faces = []
        self.count = 0

    def sew(self, p, uv, colour, closed=False):
        rows, cols, _ = p.shape
        across = np.gradient(p, axis=1)
        across[:, 0] = across[:, -1]=(p[:, 1]-p[:, -2])*.5
        if closed:
            along = np.gradient(p, axis=0)
            along[0] = along[-1]=(p[1]-p[-2])*.5
        else:
            along = np.gradient(p, axis=0)
            across[0] = across[1]
            across[-1]=across[-2]
        normals = unit(np.cross(along, across))
        if not closed:
            normals[0] = [0., 1., 0.]
            normals[-1]=[0., -1., 0.]
        tangents = unit(across - normals*(normals*across).sum(2, keepdims=True))
        tangents = np.concatenate((tangents, -np.ones((rows, cols, 1))), axis=2)
        idx = np.arange(rows*cols).reshape(rows, cols)+self.count
        a, b, d, e = idx[:-1, :-1], idx[:-1, 1:], idx[1:, :-1], idx[1:, 1:]
        t = np.stack((a, d, b, b, d, e), axis=2).reshape(rows-1, cols-1, 2, 3)
        if not closed:
            # Fan from duplicated UVs at the two poles.
            tri = np.concatenate((t[0, :, 1], t[1:-1].reshape(-1, 3), t[-1, :, 0]))
        else:
            tri = t.reshape(-1, 3)
        self.faces.append(tri)
        self.surfaces.append([v.reshape(-1, v.shape[-1]) for v in
                              (p, normals, tangents, uv, np.broadcast_to(colour, p.shape))])
        self.count += rows*cols

    def bamboo(self):
        angle = np.linspace(-np.pi, np.pi, 157)[None, :]
        r, h, value = np.array(PROFILE).T[:, :, None]
        p = surface(angle, r, h)
        length = np.cumsum(np.linalg.norm(np.diff(p, axis=0), axis=2), axis=0)
        uv = np.stack(np.broadcast_arrays(angle*(12./TAU), np.pad(length, ((1, 0), (0, 0)))/97.), axis=2)
        canes = .91+.053*np.cos(angle*24.+.71*r/340.)+.023*np.sin(angle*9.)
        shade = value*canes
        self.sew(p, uv, shade[:, :, None]*[.94, .96, 1.])

    def binding(self, r, h, span, rise, colour, wraps):
        angle = np.linspace(-np.pi, np.pi, 133)[None, :]
        turn = np.linspace(0., TAU, 9)[:, None]
        plait = wraps*angle-2.*turn
        swell = 1.+.089*np.cos(plait)
        p = surface(angle, r+span*np.sin(turn)*swell, h+rise*np.cos(turn)*swell)
        uv = np.stack(np.broadcast_arrays(angle*(10./TAU), turn*.022), axis=2)
        value = .82+.12*np.cos(plait)+.06*np.cos(3.*angle+.28)
        self.sew(p, uv, value[:, :, None]*colour, True)

    def finish(self):
        p, n, t, uv, col = [np.concatenate(seq) for seq in zip(*self.surfaces)]
        faces = np.concatenate(self.faces)
        a, b, d = p[faces].transpose(1, 0, 2)
        cross = np.cross(b-a, d-a)
        area = np.linalg.norm(cross, axis=1)
        prod = (n[faces].mean(1)*unit(cross)).sum(1)
        require(area.min()>.3 and prod.min()>.16, f"twisted binding {area.min()}, {prod.min()}")
        require(self.count<13500 and faces.max()<len(p), "hat budget")
        require(np.isfinite(p).all() and np.max(abs(p[:, 0]))<=347., "brim")
        require(abs((n*t[:, :3]).sum(1)).max()<.01,"tangent")
        require(np.allclose(np.linalg.norm(n, axis=1), 1.),"normal")
        # Store in skull-local metres. No guessed extra offset at runtime.
        p = (p@self.head[:3, :3].T+self.head[:3, 3])*.001
        n = unit(n@self.head[:3, :3].T)
        t[:, :3] = unit(t[:, :3]@self.head[:3, :3].T)
        return p, n, t, uv, col, faces


def glb(data):
    """Single-buffer, opaque indexed surface, including the fine reed normal."""
    buf = bytearray()
    views = []
    accessors = []
    def view(raw):
        while len(buf)%4:
            buf.append(0)
        views.append(dict(buffer=0, byteOffset=len(buf), byteLength=len(raw)))
        buf.extend(raw)
        return len(views)-1

    def stream(array, index=False):
        packed = np.asarray(array, dtype=("<u2" if index else "<f4"))
        shape = "SCALAR" if index else "VEC"+str(packed.shape[1])
        acc = dict(bufferView=view(packed.tobytes()), componentType=5123 if index else 5126,
                 count = len(packed), type=shape)
        if not accessors:
            acc.update(min=packed.min(0).tolist(), max=packed.max(0).tolist())
        accessors.append(acc)
        return len(accessors)-1

    keys = ["POSITION","NORMAL","TANGENT","TEXCOORD_0","COLOR_0"]
    prim = dict(attributes={k:stream(a) for k, a in zip(keys, data[:-1])},
              indices = stream(data[-1].reshape(-1), True), material=0)
    images = [dict(mimeType="image/png", bufferView=view(p)) for p in weave()]
    mat = dict(name="Linan split bamboo",
             pbrMetallicRoughness = dict(baseColorTexture=dict(index=0),
                                       metallicFactor = 0., roughnessFactor=.86),
             normalTexture = dict(index=1, scale=.68))
    doc = dict(asset=dict(version="2.0", generator="Jianghu split bamboo"),
             scene = 0, scenes=[dict(nodes=[0])], nodes=[dict(mesh=0, name="Gu douli")],
             meshes = [dict(primitives=[prim])], materials=[mat],
             accessors = accessors, bufferViews=views,
             images = images, textures=[dict(source=i, sampler=0) for i in (0, 1)],
             samplers = [dict(wrapS=10497, wrapT=10497)],
             buffers = [dict(byteLength=len(buf))])
    raw = json.dumps(doc, separators=(",",":"), allow_nan=False).encode()
    raw += b" "*(-len(raw)%4)
    buf.extend(bytes(-len(buf)%4))
    total = 28+len(raw)+len(buf)
    require(total<1_260_000,"unexpected hat size")
    return (struct.pack("<4sIII4s",b"glTF", 2, total, len(raw),b"JSON")+raw+
            struct.pack("<I4s", len(buf),b"BIN\0")+bytes(buf))


def fit():
    ch = Character("merchant_zhang")
    scalp(ch, np.eye(27)[ch.bones.index("Head")], 1600.)
    hair = ch.attr("SongHairCap")
    radial = np.hypot(hair[:, 0], hair[:, 2]+63.)
    profile = np.asarray(PROFILE)[25:][::-1]
    inner = np.interp(radial, profile[:, 0], profile[:, 1])
    # The tip and the slight warp on the underside must clear all locks.
    margin = inner+(.033*(hair[:, 2]+63.))-hair[:, 1]
    require(margin.min()>3., f"hair pierces lining {margin.min()} mm")
    loom = Loom(ch)
    loom.bamboo()
    loom.binding(339., 1644., 5.2, 4.9, [.24, .166, .141], 63)
    loom.binding(316., 1652., 2.7, 2.25, [.67, .55, .40], 48)
    loom.binding(117., 1759., 6.1, 5.8, [.88, .185, .151], 39)
    loom.binding(123., 1752., 3., 2.9, [.56, .104, .092], 42)
    return glb(loom.finish())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    data = fit()
    require(HAT.parent.resolve()==ASSETS and not HAT.is_symlink(),"bad target")
    old = None
    if HAT.exists():
        require(HAT.is_file() and HAT.stat().st_size<1_260_000,"unexpected existing file")
        old = HAT.read_bytes()
        require(b'"generator":"Jianghu split bamboo"' in old[:128],"unrecognised hat")
    if args.write and old!=data:
        pending = HAT.with_suffix(".glb.pending")
        with pending.open("xb") as out:
            out.write(data)
        require(pending.read_bytes() == data, "incomplete weave")
        require(not HAT.is_symlink() and (HAT.read_bytes() if HAT.exists() else None)==old,
                "asset changed")
        pending.replace(HAT)
    require(HAT.exists() and HAT.read_bytes()==data,"run fit_douli.py --write")
    print(HAT.name, len(data), hashlib.sha256(data).hexdigest())


if __name__ == "__main__":
    main()
