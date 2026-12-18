"""Surface sampling and gridded cloth strips in character bind space."""
import numpy as np
from .glb import unit, require


def normals(p, triangles, *, weld=True):
    """Smooth across texture splits without smoothing through a lining."""
    if weld:
        _, ids = np.unique(np.round(p, 3), axis=0, return_inverse=True)
        ids = ids.ravel()
    else:
        ids = np.arange(len(p))
    a, b, c = p[triangles].transpose(1, 0, 2)
    face = np.cross(b - a, c - a)
    n = np.zeros_like(p)
    for j in range(3):
        np.add.at(n, ids[triangles[:, j]], face)
    return unit(n[ids])


def refit(ch, name, p, amount):
    """Preserve authored hard edges and re-orthogonalize UV tangents."""
    old = ch.attr(name, "NORMAL")
    n = normals(p, ch.tri(name))
    dot = np.sum(n * old, axis=1)
    n = unit(old + amount[:, None] * ((n - old) * (dot > .30)[:, None]))
    ch.set_attr(name, "POSITION", p / 1000)
    ch.set_attr(name, "NORMAL", n)
    if "TANGENT" in ch.prim(name)["attributes"]:
        tang = ch.attr(name, "TANGENT")
        a = tang[:, :3]
        a[:] = unit(a - n * np.sum(n * a, axis=1, keepdims=True))
        ch.set_attr(name, "TANGENT", tang)


class Cast:
    """Sample the outermost triangle and bone field along a chosen axis.

    Filter to a small facing region first. Batch the ray tests so storage
    scales with the triangle count, independent of output tessellation.
    """
    def __init__(self, ch, name, mask, *, axes=None, back=False):
        self.facing = -1. if back else 1.
        self.p = ch.attr(name)
        if axes is not None:
            self.p = self.p[:, axes]
        self.weights = ch.bind(name)
        faces = ch.tri(name)
        faces = faces[mask[faces].all(1)]
        a, b, c = self.p[faces].transpose((1, 0, 2))
        u, v = b - a, c - a
        det = u[:, 0] * v[:, 1] - v[:, 0] * u[:, 1]
        use = abs(det) > .0001
        self.f = faces[use]
        self.a = a[use]
        self.d = u[use, 2], v[use, 2]
        self.u = v[use, 1] / det[use], -v[use, 0] / det[use]
        self.v = -u[use, 1] / det[use], u[use, 0] / det[use]
        require(0 < len(self.f) < 20_000, "unbounded projection")

    def at(self, xy):
        flat = np.asarray(xy, float).reshape(-1, 2)
        out = []
        for k in range(0, len(flat), 48):
            x, y = flat[k:k+48].T
            ex = x[:, None] - self.a[:, 0]
            ey = y[:, None] - self.a[:, 1]
            u = self.u[0] * ex + self.u[1] * ey
            v = self.v[0] * ex + self.v[1] * ey
            hit = (u >= -1e-6) & (v >= -1e-6) & (u+v <= 1.000001)
            z = self.a[:, 2] + u * self.d[0] + v * self.d[1]
            i = np.arange(len(x))
            j = np.argmax(np.where(hit, z*self.facing, -np.inf), axis=1)
            bary = np.maximum(0., np.stack((1.-u[i, j]-v[i, j], u[i, j], v[i, j]), axis=1))
            out.append((np.where(hit[i, j], z[i, j], np.nan), self.f[j], bary))
        z, tri, bary = (np.concatenate(a) for a in zip(*out))
        return z, tri, bary

    def fit(self, xy):
        z, tri, bary = self.at(xy)
        if np.isnan(z).any():
            missed = np.asarray(xy).reshape(-1, 2)[np.isnan(z)]
            raise ValueError(f"{len(missed)} unbound vertices near {missed.mean(0)}")
        w = np.einsum("ij,ijk->ik", bary, self.weights[tri])
        shape = xy.shape[:-1]
        return z.reshape(shape), w.reshape(*shape, -1)


class Cloth:
    def __init__(self):
        self.grids = []
        self.triangles = []
        self.size = 0

    def add(self, p, w, uv, color, *, flip=False, seam=False):
        """Rows along a seam, columns across. Reverse facing if necessary."""
        rows, cols, _ = p.shape
        u, v = np.gradient(p, axis=1), np.gradient(p, axis=0)
        if seam:
            u[:, 0] = u[:, -1] = .5 * (p[:, 1] - p[:, -2])
        sign = -1. if flip else 1.
        n = unit(sign * np.cross(u, v))
        tangent = np.concatenate((unit(u), np.full((rows, cols, 1), sign)), axis=2)
        ij = np.arange(rows*cols).reshape(rows, cols) + self.size
        a, b = ij[:-1, :-1], ij[:-1, 1:]
        c, d = ij[1:, :-1], ij[1:, 1:]
        t = np.stack([a, b, c, c, b, d], axis=2).reshape(-1, 3)
        self.triangles.append(t[:, ::-1] if flip else t)
        self.grids.append([a.reshape(-1, a.shape[-1]) for a in
                           (p, n, np.broadcast_to(w, (rows, cols, 27)), uv,
                            np.broadcast_to(color, p.shape), tangent)])
        self.size += rows * cols

    def put(self, ch, name):
        pp, nn, ww, uv, col, tang = (np.concatenate(xs) for xs in zip(*self.grids))
        ch.surface(name, pp, np.concatenate(self.triangles), nn, ww, uv, col, tang)
