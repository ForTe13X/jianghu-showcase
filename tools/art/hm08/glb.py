"""Offline fitting of packed HM08 characters used on Long Street.

The result is a glTF 2.0 container with a small embedded geometry buffer.
Its second buffer is the existing sibling GLB read as raw bytes. Keep the
two together. The original textures, clips and skeleton need no copies.
Coordinates of fitted surfaces below are in millimetres in the bind pose.
"""
import hashlib
import json
import struct
from pathlib import Path

import numpy as np

ASSETS = Path(__file__).resolve().parents[3] / "rust/assets/models/m38_chars"
GENERATOR = "Jianghu HM08 counter fit"
PRINCIPALS = ("merchant_zhang", "hero_xingzhe")
# On Zhang's imported face the smile parts the centre of the lips
# by 5.65 mm and the TalkOpen action by 31.78 mm. Keep the cheek
# action while suppressing that coupled jaw rotation.
SMILE_JAW = .171
ROLES = PRINCIPALS + ("constable_zhan", "scholar_su")
TYPES = {5126: "<f4", 5125: "<u4", 5123: "<u2", 5121: "u1"}
SIZES = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def require(condition, what):
    if not condition:
        raise ValueError(what)


def unit(p):
    return p / np.maximum(1e-10, np.linalg.norm(p, axis=-1, keepdims=True))


def ease(a, b, x):
    f = np.clip((x - a) / (b - a), 0., 1.)
    return f * f * (3. - 2. * f)


def header(raw):
    magic, version, size, count, kind = struct.unpack_from("<4sIII4s", raw)
    require((magic, version, size, kind) == (b"glTF", 2, len(raw), b"JSON"), "invalid glTF")
    require(count < 2_000_000 and raw[24+count:28+count] == b"BIN\0", "bad BIN")
    return json.loads(raw[20:20+count]), 28 + count


class Character:
    def __init__(self, role):
        require(role in ROLES, "unknown character")
        self.role = role
        self.seller = role == ROLES[0]
        stem = f"song_{role}_27j"
        source = ASSETS / (stem + ".glb")
        self.path = ASSETS / (stem + "_fit.glb")
        require(source.resolve().parent == ASSETS and source.stat().st_size < 10_000_000, "bad source")
        raw = source.read_bytes()
        g, base = header(raw)
        self.doc = g
        self.raw = raw
        self.payload = bytearray()
        require(len(g["buffers"]) == 1 and "uri" not in g["buffers"][0], "packed source required")
        require(base + g["buffers"][0]["byteLength"] <= len(raw), "truncated")
        g["asset"] = dict(version="2.0", generator=GENERATOR,
                          extras={"source_sha256": hashlib.sha256(raw).hexdigest()})
        g["buffers"] = [dict(byteLength=0), dict(uri=source.name, byteLength=len(raw))]
        for v in g["bufferViews"]:
            v["buffer"] = 1
            v["byteOffset"] = v.get("byteOffset", 0) + base
        skin = g["skins"][0]
        self.bones = [g["nodes"][i]["name"] for i in skin["joints"]]
        self.inv = self.read(skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
        self.inv[:, :3, 3] *= 1000
        self.parts = {n["name"].removeprefix(stem + "_"): g["meshes"][n["mesh"]]
                      for n in g["nodes"] if "mesh" in n}
        require(len(self.bones) == 27 and len(self.parts) == len(g["meshes"]), "unexpected rig")
        require(len(self.prim("BodyMesh")["targets"]) == 10, "unexpected face rig")

    def prim(self, name):
        return self.parts[name]["primitives"][0]

    def attr(self, name, key="POSITION"):
        a = self.read(self.prim(name)["attributes"][key])
        if key == "COLOR_0" and a.shape[1] == 4:
            require(np.all(a[:, 3] == 1.), "opaque colour required")
            return a[:, :3]
        return a * 1000. if key == "POSITION" else a

    def tri(self, name):
        return self.read(self.prim(name)["indices"]).reshape(-1, 3)

    def bind(self, name):
        j = self.attr(name, "JOINTS_0")
        w = self.attr(name, "WEIGHTS_0")
        weights = np.zeros((len(w), len(self.bones)))
        np.add.at(weights, (np.arange(len(w))[:, None], j), w)
        return weights

    def _view(self, record, count, width, kind):
        v = self.doc["bufferViews"][record["bufferView"]]
        src = self.raw if v["buffer"] else self.payload
        item = np.dtype(TYPES[kind]).itemsize
        return np.ndarray((count, width), dtype=TYPES[kind], buffer=src,
                          offset=v["byteOffset"] + record.get("byteOffset", 0),
                          strides=(v.get("byteStride", width * item), item)).astype(
                              float if kind == 5126 else int)

    def read(self, index):
        a = self.doc["accessors"][index]
        n, k, t = a["count"], SIZES[a["type"]], a["componentType"]
        if "bufferView" in a:
            values = self._view(a, n, k, t)
        else:
            values = np.zeros((n, k))
        if "sparse" in a:
            s = a["sparse"]
            i = s["indices"]
            ids = self._view(i, s["count"], 1, i["componentType"]).ravel()
            values[ids] = self._view(s["values"], s["count"], k, t)
        if a.get("normalized", False):
            require(t in (5121, 5123), "unsupported normalized accessor")
            return values / np.iinfo(TYPES[t]).max
        return values

    def view(self, array, target=None):
        views = self.doc["bufferViews"]
        view = dict(buffer=0, byteOffset=len(self.payload), byteLength=array.nbytes)
        if target:
            view["target"] = target
        self.payload.extend(array.tobytes())
        self.payload.extend(b"\0" * (-len(self.payload) % 4))
        views.append(view)
        return len(views)-1

    def body_pose(self, label, position, normal):
        """Add one local target without shifting the authored channels."""
        mesh = self.parts["BodyMesh"]
        targets = self.prim("BodyMesh")["targets"]
        names = mesh["extras"]["targetNames"]
        count = len(targets)
        require(len(names) == count and label not in names, "body target order")
        require(self.doc["meshes"][0] is mesh, "body mesh index")
        targets.append(dict(POSITION=position, NORMAL=normal))
        names.append(label)
        mesh["weights"] = [0.] * (count+1)
        # Keep legacy animation clips valid for editors as well. Shared
        # samplers must retain their original arity for any other mesh.
        for clip in self.doc["animations"]:
            for c in clip["channels"]:
                node = self.doc["nodes"][c["target"]["node"]]
                if c["target"]["path"] != "weights" or node.get("mesh") != 0:
                    continue
                s = clip["samplers"][c["sampler"]].copy()
                v = self.read(s["output"]).reshape(-1, count)
                require(s["interpolation"] == "LINEAR" and len(v) == len(self.read(s["input"])),
                        "legacy clip")
                s["output"] = self.add(np.pad(v, ((0, 0), (0, 1))).reshape(-1, 1))
                c["sampler"] = len(clip["samplers"])
                clip["samplers"].append(s)

    def morph(self, data):
        """Store local correctives sparsely when most vertices are at rest."""
        v = np.asarray(data, dtype="<f4")
        require(v.ndim == 2 and v.shape[1] == 3 and np.isfinite(v).all(), "bad shape key")
        ids = np.flatnonzero(np.any(v != 0., axis=1))
        if not len(ids) or len(ids)*14 >= v.nbytes or len(v) >= 65536:
            return self.add(v)
        indices = self.view(ids.astype("<u2"))
        values = self.view(v[ids])
        sparse = dict(count=len(ids), indices=dict(bufferView=indices, componentType=5123),
                      values=dict(bufferView=values))
        accessors = self.doc["accessors"]
        accessors.append(dict(type="VEC3", componentType=5126, count=len(v), sparse=sparse,
                              min=v.min(0).tolist(), max=v.max(0).tolist()))
        index = len(accessors)-1
        require(np.array_equal(v, self.read(index)), "changed sparse target")
        return index

    def add(self, a, kind=5126, target=None):
        a = np.asarray(a)
        require(a.ndim == 2 and len(a) and np.isfinite(a).all(), "bad accessor")
        if kind != 5126:
            require(a.min() >= 0 and a.max() <= np.iinfo(TYPES[kind]).max, "index overflow")
        array = np.ascontiguousarray(a, dtype=TYPES[kind])
        view = self.view(array, target)
        accessors = self.doc["accessors"]
        shape = next(k for k, v in SIZES.items() if v == a.shape[1])
        accessors.append(dict(bufferView=view, type=shape, componentType=kind,
                              count=len(a), min=array.min(0).tolist(), max=array.max(0).tolist()))
        return len(accessors)-1

    def set_attr(self, name, key, data):
        kind = 5121 if key in ("JOINTS_0", "COLOR_0") else 5126
        if key == "COLOR_0":
            # Store a linear multiplier at 8 bits per channel. Opaque
            # alpha keeps each new vertex on a four-byte boundary.
            require(data.ndim == 2 and data.shape[1] == 3 and np.isfinite(data).all(), name)
            require(data.min() >= 0. and data.max() <= 1., "colour out of range")
            data = np.column_stack((np.rint(data*255.), np.full(len(data), 255)))
        attrs = self.prim(name)["attributes"]
        # Never duplicate an intermediate vertex buffer in the finished
        # companion when shaping the face after the fingers.
        if key in attrs:
            a = self.doc["accessors"][attrs[key]]
            v = self.doc["bufferViews"][a["bufferView"]]
            if v["buffer"] == 0:
                ary = np.asarray(data, dtype=TYPES[kind])
                require(np.isfinite(ary).all() and len(ary) == a["count"] and
                        ary.nbytes == v["byteLength"], "mismatched vertex array")
                i = v["byteOffset"]
                self.payload[i:i+ary.nbytes] = ary.tobytes()
                a["min"], a["max"] = ary.min(0).tolist(), ary.max(0).tolist()
                return
        # A rigid local attachment has one weight of exactly 1. glTF
        # can store that row as four normalized bytes without loss.
        # Keep articulated rows and imported/sparse skins untouched.
        rigid = key == "WEIGHTS_0" and np.all((data == 0.) | (data == 1.))
        if rigid:
            require(np.all(data.sum(1) == 1.), "missing attachment joint")
            kind, data = 5121, data*255.
        attrs[key] = self.add(data, kind, 34962)
        if key == "COLOR_0" or rigid:
            self.doc["accessors"][attrs[key]]["normalized"] = True
        if rigid:
            require(np.array_equal(self.read(attrs[key]), data/255.), "changed rigid attachment")

    def patch_weights(self, name, w):
        """Retain the source skin everywhere outside the two wrist bends."""
        base = self.bind(name)
        require(base.shape == w.shape and np.isfinite(w).all(), "bad patch")
        require(w.min() >= -1.e-7 and np.max(abs(w.sum(1)-1.)) < 2.e-5, "bad weights")
        ids = np.flatnonzero(np.max(abs(base - w), axis=1) > 1.e-6)
        require(0 < len(ids) < len(base) < 65536, "bad joint range")
        local = np.maximum(w[ids], 0.)
        j = np.argsort(-local, kind="stable")[:, :4]
        values = np.take_along_axis(local, j, axis=1)
        values /= values.sum(1, keepdims=True)
        indices = dict(bufferView=self.view(ids.astype("<u2")), componentType=5123)
        attrs = self.prim(name)["attributes"]
        for key, data, t in [("JOINTS_0", j, 5121), ("WEIGHTS_0", values, 5126)]:
            # Overlay only the changed rows. The unmodified joints, including
            # the measuring points on the pastry, stay in the source GLB.
            a = self.doc["accessors"][attrs[key]]
            require("sparse" not in a and a["componentType"] == t and
                    a["count"] == len(w) and a["type"] == "VEC4", "unexpected source skin")
            view = self.view(data.astype(TYPES[t]))
            a["sparse"] = dict(count=len(ids), indices=indices, values=dict(bufferView=view))
            for bound in ("min", "max"):
                a.pop(bound, None)
        require(np.max(abs(self.bind(name)-w)) < 2.e-5, "joint contribution lost")

    def weights(self, name, w):
        require(np.isfinite(w).all() and w.min() >= -1e-6, "negative weight")
        j = np.argsort(-w, kind="stable")[:, :4]
        values = np.maximum(0, np.take_along_axis(w, j, axis=1))
        require(values.sum(1).min() > .85, "missing weights")
        values /= values.sum(1, keepdims=True)
        self.set_attr(name, "JOINTS_0", j)
        self.set_attr(name, "WEIGHTS_0", values)

    def surface(self, name, p, triangles, n, w, uv=None, color=None, tangent=None):
        """Replace a complete skinned surface. Materials and node paths survive."""
        prim = self.prim(name)
        t = np.asarray(triangles, int)
        require(t.ndim == 2 and t.shape[1] == 3 and 0 <= t.min() and t.max() < len(p), name)
        require(len(p) == len(n) == len(w) and len(p) < 65536, name)
        require("targets" not in prim, "preserve morph topology")
        require(np.linalg.norm(n, axis=1).min() > .97, "bad normal")
        prim["attributes"] = {}
        prim["indices"] = self.add(t.reshape(-1, 1), 5123, 34963)
        self.set_attr(name, "POSITION", np.asarray(p) * .001)
        self.set_attr(name, "NORMAL", n)
        self.weights(name, w)
        if uv is not None:
            require(len(uv) == len(p), name)
            self.set_attr(name, "TEXCOORD_0", uv)
        if color is not None:
            require(len(color) == len(p), name)
            self.set_attr(name, "COLOR_0", np.clip(color, 0., 1.))
        if tangent is not None:
            require(len(tangent) == len(p), name)
            self.set_attr(name, "TANGENT", tangent)

    def trim(self, name, keep):
        self.replace_faces(name, self.tri(name)[keep])

    def replace_faces(self, name, faces):
        """Update a trimmed surface or a new hand without orphaning its old indices."""
        p = self.prim(name)
        t = np.asarray(faces, int).reshape(-1, 1)
        count = self.doc["accessors"][p["attributes"]["POSITION"]]["count"]
        require(len(t) % 3 == 0 and 0 <= t.min() and t.max() < count <= 65536, name)
        a = self.doc["accessors"][p["indices"]]
        v = self.doc["bufferViews"][a["bufferView"]]
        if v["buffer"] != 0:
            p["indices"] = self.add(t, 5123, 34963)
            return
        # Local index buffers come from surface(). They occupy their own
        # aligned view. Move only the subsequent embedded views.
        require(v.get("target") == 34963 and a["componentType"] == 5123 and
                a["count"]*2 == v["byteLength"] and not a.get("byteOffset", 0), name)
        raw = t.astype("<u2").tobytes()
        first = v["byteOffset"]
        old = (v["byteLength"]+3) & ~3
        padded = raw + b"\0"*(-len(raw) % 4)
        self.payload[first:first+old] = padded
        a.update(count=len(t), min=[int(t.min())], max=[int(t.max())])
        v["byteLength"] = len(raw)
        for other in self.doc["bufferViews"]:
            if other["buffer"] == 0 and other["byteOffset"] > first:
                other["byteOffset"] += len(padded) - old
        require(np.array_equal(self.tri(name).reshape(-1, 1), t), "bad index layout")

    def pack(self):
        # Keep authored offsets private until the last trim. Now the left
        # and right cuffs (and any identical animation samples) can share
        # immutable data. The two views keep their own layout and target.
        views = [v.copy() for v in self.doc["bufferViews"]]
        payload, locations = bytearray(), {}
        for v in views:
            if v["buffer"]:
                continue
            i, n = v["byteOffset"], v["byteLength"]
            data = bytes(self.payload[i:i+n])
            require(len(data) == n and n > 0 and i % 4 == 0, "invalid view")
            if data not in locations:
                locations[data] = len(payload)
                payload.extend(data)
                payload.extend(b"\0"*(-n % 4))
            v["byteOffset"] = locations[data]
        doc = dict(self.doc, bufferViews=views, buffers=[dict(byteLength=len(payload)), self.doc["buffers"][1]])
        j = json.dumps(doc, separators=(",", ":"), allow_nan=False).encode()
        j += b" " * (-len(j) % 4)
        size = 28 + len(j) + len(payload)
        require(100 < size < 6_000_000, "oversized companion")
        return (struct.pack("<4sIII4s", b"glTF", 2, size, len(j), b"JSON") + j +
                struct.pack("<I4s", len(payload), b"BIN\0") + payload)
