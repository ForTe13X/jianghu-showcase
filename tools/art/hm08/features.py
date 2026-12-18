"""Root shaped brows, upper lid lines and facial hair on the animated face."""
import numpy as np
from .cloth import Cast
from .glb import ease, require, unit


class Hair:
    def __init__(self, ch):
        x, y, z = ch.attr("BodyMesh").T
        self.line = 1600. if ch.seller else 1673.
        self.cast = Cast(ch, "BodyMesh", (abs(x)<76) & (abs(y-self.line)<110) & (z>5))
        self.grids = []

    def strand(self, side, x, high, width, loft, color):
        # Width is measured across the local flow. Measuring along a
        # fixed vertical gave stepped, square tips on downturned locks.
        along = np.linspace(0., 1., len(x))
        across = np.array([-.96, -.47, .17, .87])
        dx, dy = np.gradient(x), np.gradient(high)
        length = np.maximum(1.e-6, np.hypot(dx, dy))
        fan = width[:, None]*across
        p = np.empty((len(x), len(across), 3))
        p[:, :, 0] = side*(x[:, None] - fan*(dy/length)[:, None])
        p[:, :, 1] = (self.line+high)[:, None] + fan*(dx/length)[:, None]
        p[:, :, 2] = np.asarray(loft).reshape(-1, 1)*(1.-.62*across**2)
        p[:, :, 2] -= (.47*ease(.21, 0., along)+.18*ease(.91, 1., along))[:, None]
        shade = np.outer(np.asarray(color)+0*along, [.44, .81, 1., .63])
        roll = np.array([-.64, -.29, .21, .68])
        sweep = np.stack([-side*dy/length, dx/length, 0.*dx], 1)
        flow = sweep[:, None]*roll[None, :, None]
        cell = np.arange(p.size//3).reshape(p.shape[:2])
        i, j = cell[:-1, :-1], cell[:-1, 1:]
        k, m = cell[1:, :-1], cell[1:, 1:]
        tri = np.stack([i, k, j, j, k, m], axis=2).reshape(-1, 3)
        self.grids.append((p, tri if side>0 else tri[:, ::-1], shade, flow))

    def bind(self, ch, name):
        # Reuse the face's own linear morphs in barycentric coordinates
        # so both smile corners and both brows lift with the skin.
        pts, faces, shades, flows = [], [], [], []
        offset = 0
        for p, tri, shade, flow in self.grids:
            pts.append(p.reshape(-1, 3))
            faces.append(tri+offset)
            offset += p.size//3
            shades.append(shade.ravel())
            flows.append(flow.reshape(-1, 3))
        p = np.concatenate(pts)
        z, indices, weights = self.cast.at(p[:, :2])
        if not np.isfinite(z).all():
            raise ValueError(f"unbound {name} {p[~np.isfinite(z)][:3]}")
        p[:, 2] += z
        # Implicit soft normals avoid flicker under tiny moving shadows.
        body = ch.attr("BodyMesh", "NORMAL")
        def sample(values):
            return np.einsum("ij,ijk->ik", weights, values[indices])

        n = unit(sample(body))
        n += np.concatenate(flows)
        n[:, 2] += .40
        albedo = np.concatenate(shades)[:, None]*np.array([1., .91, .85])
        mesh = ch.parts[name]
        prim = ch.prim(name)
        prim.pop("targets", None)
        materials = ch.doc["materials"]
        source = materials[prim["material"]]
        t = source["pbrMetallicRoughness"].copy()
        t.update(baseColorFactor=[.071, .050, .036, 1.], metallicFactor=0.,
                 roughnessFactor=.56 if name == "SongFacialHair" else .62)
        # The original fill is shared with other trim in some suits.
        # Keep skin and clothing draw calls on their original material.
        prim["material"] = len(materials)
        materials.append(dict(source, pbrMetallicRoughness=t))
        ch.surface(name, p, np.concatenate(faces), unit(n), sample(self.cast.weights), color=albedo)
        mesh["weights"] = [0.]*10
        mesh["extras"] = {"targetNames": ch.parts["BodyMesh"]["extras"]["targetNames"][:10]}
        # Keep the inherited facial channels. Most poses leave the
        # whole upper lip or both brows untouched. Share the empty
        # displacement and pack local motion on its actual vertices.
        zero = None
        targets = []
        for t in ch.prim("BodyMesh")["targets"][:10]:
            d = sample(ch.read(t["POSITION"]))
            d[np.abs(d) < 1.e-8] = 0.
            if np.any(d):
                motion = ch.morph(d)
            else:
                if zero is None:
                    zero = ch.add(d)
                motion = zero
            targets.append(dict(POSITION=motion))
        prim["targets"] = targets
        self.grids.clear()


def features(ch):
    hair = Hair(ch)
    for side in (-1, 1):
        h = np.linspace(0., 1., 25)
        # A heavier, less arched brow on the older merchant. Each side
        # differs slightly in thickness, sweep and lift.
        x = (10.7 if ch.seller else 11.8) + (44.5 if ch.seller else 44.6)*h
        y = (14.63 if ch.seller else 13.36) + (2.39 if ch.seller else 1.31)*np.sin(2.87*h)
        y += 2.66*h-4.28*ease(.61, 1., h)+side*(.73-1.12*h)
        y += .39*np.sin(8.7*h + .44*side)
        if not ch.seller:
            # Rising blade with a short, angular break at the tail.
            y += -1.46 + 4.55*ease(.12, .79, h) + .51*side - .68*ease(.77, 1., h)
        wide = (.026 + ease(-.105, .165, h)*ease(1.02, .375, h)) * (3.13 if ch.seller else 2.83)
        if not ch.seller:
            wide *= .7 + .35*ease(.0,.25,h)
        wide *= 1.03 if ch.seller else 1.07
        hair.strand(side, x, y, wide, .94, .26+.33*h)
        # Short overlapping bundles. Medial hair rises into the arch
        # and gradually turns outwards. Shade roots separately from tips.
        for i in range(19):
            f = (i+.15)/19.
            t = np.linspace(0., 1., 8)
            angle = i*2.39996+.29*side
            start = f*.91+.031*np.sin(angle)
            end = start+.125+.077*np.sin(3.1*f)
            s = start+(end-start)*t
            yy = np.interp(s, h, y)
            height = np.interp(s, h, wide)
            arc = (.55 + .65*np.cos(angle))*(1.-.48*f)
            lane = -.77+.62*np.sin(angle*1.31)
            up = lane+(arc-lane)*ease(0., .89, t)
            yy += height*up+.59*np.sin(4*t+angle*1.68)
            rise = .39+1.26*np.sin(2.40*t+.07)**.71
            r = (.045+.59*np.sin(np.pi*t)**.54)*(.8+.23*np.sin(angle*1.67))
            shade = (.33 + .25*np.sin(angle)**2 + .28*t)
            hair.strand(side, x[0]+s*(x[-1]-x[0]), yy, r, rise, shade)
        # Find the actual open lid margin. Sampling from the gap upward
        # avoids floating lashes on the crease above a lowered eyelid.
        xx = np.linspace(22.7, 39.9, 23) if ch.seller else np.linspace(24.5, 41.3, 23)
        u, v = np.meshgrid(xx, np.arange(-5., 6., .20))
        z, _, _ = hair.cast.at(np.stack([side*u, v+hair.line], 2))
        upper = np.max(np.where(np.isnan(z.reshape(u.shape)), v, -8.), axis=0)
        require(upper.min() > -4., "unknown aperture")
        a = np.linspace(0., 1., len(xx))
        weight = 1.24 if ch.seller else 1.54
        lift = .15 + weight*np.sin(np.pi*a)**.61*(.69+.52*ease(.21, .75, a))
        smooth = np.convolve(np.pad(upper, 1, mode="edge"), [.22, .56, .22], mode="valid")
        hair.strand(side, xx, np.maximum(upper, smooth)+.43+lift, lift, 1.17, .15)
    hair.bind(ch, "LashesAndBrowsMesh")
    if not ch.seller:
        return
    # The shopkeeper wears a short, groomed fan. Let it spring from a
    # narrow parting, then turn out above the corner of his smile. Build
    # the strokes in the same local coordinates as the lid and lip.
    for side in (-1, 1):
        def centre(x):
            r = x/34.
            return -65.66 + 1.04*np.sin(4.21*r+.32*side) - 11.04*r**2.44

        t = np.linspace(0., 1., 31)
        x = .39 + 33.74*t
        wide = (.08 + 2.98*ease(-.087, .22, t)*ease(1.008, .53, t))
        wide *= 1. + .07*side*np.sin(3.61*t)
        loft = .64 + .57*ease(-.08, .25, t) - .73*ease(.74, 1., t)
        hair.strand(side, x, centre(x), wide, loft, .28+.25*t)
        u = np.linspace(0., 1., 10)
        brush = np.sin(u*np.pi)**.72
        for i in range(18):
            # Stagger the ends. One soft grey stroke in each half picks
            # up light when Zhang turns his head to a returning customer.
            f = (i+.24)/18.
            a = 2.39996*i+.87*side
            root = .33+23.9*f+.32*np.sin(a)
            length = 5.97+5.13*f+.84*np.cos(a)
            x = root + length*(u+.052*np.sin(np.pi*u))
            high = 1.72 + .62*np.sin(1.57*a) + .78*np.sin(f*4.7)
            tip = 1.5+1.31*np.cos(a+.38)+.32*f
            y = centre(x) + high*(1.-u) - tip*u + (.82+.56*np.sin(a))*np.sin(4.25*u)
            width = (.026+.77*brush)*(.97+.13*np.sin(2.68*a))
            rise = .17+(1.86+.52*np.cos(1.74*a))*np.sin(2.67*u)**.69
            value = .32+.23*np.cos(1.39*a)**2+.17*u**3
            if i == 10+side:
                value += .45*brush
            hair.strand(side, x, y, width, rise, value)
    hair.bind(ch, "SongFacialHair")
