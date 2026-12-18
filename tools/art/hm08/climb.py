"""Knee relief for the traveller's divided coat and full trousers.

Measure travel in the bind pelvis. The client applies the two sparse
folds to the same side of both layers after placing the feet.
"""
import numpy as np

from .breeches import LAP, SIDES, WAIST, breeches
from .cloth import normals
from .glb import ease, require


KEYS = ("advance_l", "advance_r")
PARTS = ("OuterGarment", "Trousers")


def hem(p):
    # The fold rolls out of the belt, then straightens over the thigh.
    # Offsets follow the sixteen cross-sections through that bend in
    # millimetres. The turned hems keep their unmodified skinning.
    def shape(values):
        return np.repeat(np.pad(values, (4, 8)), 73)
    y = shape([0, 4, 17, 21, -49, -126, -150, -136, -112, -75, -48, -26, -9, -5, -3, 0])
    z = shape([0, 19, 61, 121, 164, 115, 45, 13, 16, 13, 12, 6, 2, 1, 1, 0])
    edge = np.arange(len(p)) % 73 >= 36
    offset = np.column_stack((np.zeros_like(y), y, z))
    return offset * ease(-85., 58., p[:, 2, None]), edge


def lining(p):
    # Reconstruct the closing lap at full flexion. Interpolate between
    # the fixed saddle and a rotated ring, then solve the small inverse
    # blend per ring. The left and right sides meet on an unchanged seam.
    cols = SIDES+1
    offset = np.zeros_like(p)
    side = np.repeat([1., 0.], len(p)//2)
    angle = np.radians(79.)
    c, s = np.cos(angle), np.sin(angle)
    rotate = np.array([[c, -s], [s, c]])
    hip = np.array([939.726, -128.899])
    for leg, delta in zip(np.split(p, 2), np.split(offset, 2), strict=True):
        rows = leg[WAIST:].reshape(-1, cols, 3)
        part = delta[WAIST:].reshape(-1, cols, 3)
        ring = rows[LAP, :, 1:]-hip
        edge = rows[0, :, 1:]-hip
        for j in range(1, LAP):
            t = j/LAP
            target = (1.-t)*edge + t*(ring@rotate)
            target += np.sin(np.pi*t)*np.array([-35., 15.])
            bind = target@np.linalg.inv(t*rotate+(1.-t)*np.eye(2))
            part[j, :, 1:] = bind+hip-rows[j, :, 1:]
    return offset, side


def advance(ch):
    require(ch.role == "hero_xingzhe", "wrong walking coat")
    breeches(ch)
    for name, draw in zip(PARTS, (hem, lining), strict=True):
        points = ch.attr(name)
        first = len(points)-28*73 if draw is hem else 0
        p = points[first:]
        tri = ch.tri(name)
        tri = tri[tri.min(1) >= first]-first
        n = normals(p, tri)
        delta, left = draw(p)
        def sparse(d):
            d[abs(d)<1.e-8] = 0.
            return ch.morph(np.pad(d, ((first, 0), (0, 0))))
        keys = []
        for side in (left, 1.-left):
            lift = delta * side[:, None]
            dn = normals(p + lift, tri)-n
            keys.append(dict(POSITION=sparse(.001*lift), NORMAL=sparse(dn)))
        a = ch.prim(name)
        require(not a.get("targets"), "clothes already fitted")
        a["targets"] = keys
        ch.parts[name]["weights"] = [0.]*len(keys)
        ch.parts[name].setdefault("extras", {})["targetNames"] = list(KEYS)
