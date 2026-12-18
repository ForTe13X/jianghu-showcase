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
        y = (15.75 if ch.seller else 15.4) + (3.34 if ch.seller else 4.58)*np.sin(2.87*h)
        y += 2.16*h-4.77*ease(.50, 1., h)+side*(.73-1.12*h)
        y += .39*np.sin(8.7*h + .44*side)
        wide = (.026 + ease(-.105, .165, h)*ease(1.02, .375, h)) * (3.13 if ch.seller else 2.83)
        hair.strand(side, x, y, wide, .94, .30+.33*h)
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
        hair.strand(side, xx, upper+1.18, .08+.76*np.sin(np.pi*a)**.62, 1.03, .42)
    hair.bind(ch, "LashesAndBrowsMesh")
    if not ch.seller:
        return
    for side in (-1, 1):
        t = np.linspace(0., 1., 26)
        x = 1.7 + 31.5*t
        y = -65.2 - 2.2*t - 10.7*t*t + side*.48*np.sin(3*t)
        wide = 2.48*ease(-.03, .23, t)*ease(1.05, .59, t)+.087
        hair.strand(side, x, y, wide, 1.11, .36+.28*t)
        for i in range(25):
            # Tapered, down-and-out. A few light fibres break the outline
            # near the corner of the mouth.
            angle = 2.39996*i+.78*side
            f = (i+.34)/25.
            u = np.linspace(0., 1., 8)
            curl = .69*np.sin(17.*f+.9*side)+.32*np.sin(angle-.6)
            root = 2.1+24.9*f+.38*np.cos(angle)-.33*curl
            root_y = -63.3-7.4*f*f+.86*np.sin(1.37*angle)-.37*f*side
            tip_y = -68.3-9.6*f**1.84+1.04*curl+.33*np.cos(1.8*angle)
            span = 3.85+4.91*f-.60*np.sin(angle)-.7*curl
            left = root+span*(u+.104*np.sin(4.*u))+.43*curl*np.sin(np.pi*u)
            ridge = root_y+(tip_y-root_y)*(u-.122*np.sin(3.2*u))
            rise = .21 + (1.77+.53*np.sin(1.32*angle))*np.sin(2.32*u)**.72
            width = (.012+.58*np.sin(u*np.pi)**.78)*(.97+.26*np.cos(angle))
            value = (.43+.21*np.cos(1.83*angle)**2+.25*u*u)
            if i in (5+side, 12, 17):
                value += .45*np.sin(2.72*u)
            hair.strand(side, left, ridge, width, rise, value)
    hair.bind(ch, "SongFacialHair")
