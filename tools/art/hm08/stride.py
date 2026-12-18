"""The cloth over a rising knee, evaluated on the merchant rig.

A fore and aft fold for each leg. Surface positions use millimetres
here. The four glTF weights are driven by the shins in the unturned
pelvis frame. The double layer shares one pattern, even at the cuff
side of the apron. The position of the body and boots never changes.
"""
import numpy as np
from .cloth import normals
from .glb import ease, require

# Names, order and maximum travel below correspond to actors/sleeves.
PANELS = ("OuterGarment", "MerchantApron", "MerchantCoinPouch")
KEYS = ("advance_l", "trail_l", "advance_r", "trail_r")


def folds(p):
    x, y, z = p.T
    front = ease(-200., 55., z)
    release = ease(1014., 671., y)
    side = ease(5., 227., abs(x))*np.sign(x)
    for direction in (1., -1.):
        # Open the centre pleat before the leading knee reaches it.
        over = ease(-182., 42., direction*x)
        lead = 360.*over*front
        tail = 220.*over*(1.-front)
        # The knee defines a rounded corner. Draw the sides back
        # towards the seam and turn the double hem slightly under.
        bow = (.75-.02*ease(785., 640., y))*(1.-.19*ease(134., 248., abs(x)))
        yield np.column_stack((.14*side*release*lead, .29*release*lead,
                               bow*ease(1010., 818., y)*lead))
        yield np.column_stack((.14*side*release*tail, np.zeros_like(x),
                               -.78*ease(990., 680., y)*tail))


def shape(ch, name, ref):
    p = ch.attr(name)
    cut = len(p)-len(ref)
    require(cut >= 0, "missing cloth")
    tri = ch.tri(name)
    tri = tri[tri.min(1) >= cut] - cut
    cloth = p[cut:]
    rest = normals(cloth, tri)
    shapes = []
    for key in folds(ref):
        # Each fold adjusts both the silhouette and the normal field.
        # No drift on the fixed shirt or the underside of the sash.
        delta = normals(cloth + key, tri)-rest
        for field in (key, delta):
            field[np.abs(field)<1.e-6] = 0.
        def sparse(v):
            return ch.morph(np.pad(v, ((cut, 0), (0, 0))))
        shapes.append(dict(POSITION=sparse(key*.001), NORMAL=sparse(delta)))
    prim = ch.prim(name)
    require(not prim.get("targets"), "cloth already has animation")
    prim["targets"] = shapes
    ch.parts[name]["weights"] = [0.]*len(KEYS)
    ch.parts[name].setdefault("extras", {})["targetNames"] = list(KEYS)


def tailor(ch):
    # The same head and body stand behind the Qinghe counter and walk
    # over the Lin'an bridge. Both clips exercise the same skirt.
    require(ch.seller, "merchant rig only")
    coat = ch.attr(PANELS[0])[-28*73:]
    apron = coat.reshape(28, 73, 3)[1:21, 24:49].reshape(-1,3)
    for name, field in zip(PANELS, (coat, apron, ch.attr(PANELS[2])), strict=True):
        shape(ch, name, field)
