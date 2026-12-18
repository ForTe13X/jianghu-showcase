"""Recover the old Song bake's unbound cavity channel for the Bevy loader.

    python tools/art/fit_song_light.py           # compare checked-in outputs
    python tools/art/fit_song_light.py --write   # refresh derived models

No Blender, texture decoder or geometry resampling. The exporter in
bake_song_assets._apply_box_uv_and_ao wrote grey sRGB byte loop colours.
gltfpack preserved them as normalized *linear* COLOR_1. These models have
no COLOR_0, the only vertex colour slot the standard material reads.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import struct
import tempfile


MODELS = Path(__file__).resolve().parents[2] / "rust/assets/models"
NAMES = (
    "apothecary_cabinet",
    "bronze_ding",
    "gourd_douli",
    "grain_barge",
    "hongqiao_bridge",
    "oxcart",
    "promenade_lamp",
    "sampan_boat",
    "song_head",
    "song_hero_coat",
    "song_lantern",
    "song_robe_male",
    "stone_lantern",
    "taihu_rock",
    "tea_table",
    "war_drum",
    "wild_boar",
    "wine_jar",
    "wine_vat",
)


def unpack(raw):
    if len(raw) < 28:
        raise ValueError("missing chunks")
    magic, version, size, n, label = struct.unpack_from("<4sIII4s", raw)
    if (magic, version, size, label) != (b"glTF", 2, len(raw), b"JSON"):
        raise ValueError("expected a GLB 2.0 file")
    end = 20 + n
    if n % 4 or end + 8 > len(raw):
        raise ValueError("invalid JSON chunk size")
    meta = json.loads(raw[20:end])
    length, label = struct.unpack_from("<I4s", raw, end)
    data = raw[end + 8:]
    if label != b"BIN\0" or length != len(data) or length % 4:
        raise ValueError("expected one aligned BIN chunk")
    if len(meta["buffers"]) != 1 or "uri" in meta["buffers"][0]:
        raise ValueError("embedded buffer only")
    if not 0 <= length - meta["buffers"][0]["byteLength"] <= 3:
        raise ValueError("invalid buffer length")
    return meta, data


def pack(meta, data):
    blob = json.dumps(meta, ensure_ascii=False, separators=(",", ":"), allow_nan=False).encode()
    blob += b" " * (-len(blob) % 4)
    return (struct.pack("<4sIII4s", b"glTF", 2, 28 + len(blob) + len(data),
                        len(blob), b"JSON") + blob
            + struct.pack("<I4s", len(data), b"BIN\0") + data)


def brightness(byte):
    # Restore the linear bake, retaining 54% of its contrast. The live
    # renderer also supplies cast shadows and screen-space occlusion.
    s = byte / 255.0
    baked = 12.92 * s if s <= 0.0031308 else 1.055 * s ** (1 / 2.4) - 0.055
    return round(255 * (1 - 0.54 * (1 - max(0.46, baked))))


def span(meta, accessor):
    # Only the packed, non-interleaved column used by this exporter.
    a = meta["accessors"][accessor]
    if (a["componentType"] != 5121 or a["type"] != "VEC4" or a.get("normalized") is not True
            or "sparse" in a or "min" in a or "max" in a or a["count"] < 1):
        raise ValueError("expected normalized RGBA bytes")
    v = meta["bufferViews"][a["bufferView"]]
    off = a.get("byteOffset", 0)
    base = v.get("byteOffset", 0)
    stop = off + a["count"] * 4
    if (v["buffer"] != 0 or v.get("byteStride", 4) != 4 or base < 0 or off < 0 or
            (base + off) % 4 or stop > v["byteLength"] or
            base + v["byteLength"] > meta["buffers"][0]["byteLength"]):
        raise ValueError("invalid colour span")
    return base + off, base + stop


def recover(source):
    meta, raw = unpack(source)
    data = bytearray(raw)
    occupied = []
    views = meta["bufferViews"]
    channels = {p["attributes"]["COLOR_1"] for mesh in meta["meshes"]
                for p in mesh["primitives"] if "COLOR_1" in p["attributes"]}
    colour_views = {meta["accessors"][i]["bufferView"] for i in channels}
    if any(a.get("bufferView") in colour_views for i, a in enumerate(meta["accessors"])
           if i not in channels) or any(img.get("bufferView") in colour_views
                                       for img in meta.get("images", [])):
        raise ValueError("colour buffer is shared with other data")
    for i in colour_views:
        v = views[i]
        lo = v.get("byteOffset", 0)
        hi = lo + v["byteLength"]
        for j, other in enumerate(views):
            start = other.get("byteOffset", 0)
            if i != j and start < hi and start + other["byteLength"] > lo:
                raise ValueError("overlapping buffer views")
    for mesh in meta["meshes"]:
        for primitive in mesh["primitives"]:
            attrs = primitive["attributes"]
            if "COLOR_0" in attrs or "COLOR_1" not in attrs:
                raise ValueError("expected a single unbound colour set")
            idx = attrs.pop("COLOR_1")
            if meta["accessors"][attrs["POSITION"]]["count"] != meta["accessors"][idx]["count"]:
                raise ValueError("mismatched vertex count")
            start, end = span(meta, idx)
            if any(lo < end and hi > start for lo, hi in occupied):
                raise ValueError("overlapping colour accessors")
            occupied.append((start, end))
            for i in range(start, end, 4):
                r, g, b, alpha = raw[i:i+4]
                if not r == g == b or alpha != 255:
                    raise ValueError("non-grey or translucent source")
                data[i:i+3] = bytes([brightness(r)]) * 3
            attrs["COLOR_0"] = idx
    if not occupied:
        raise ValueError("empty model")
    extras = meta["asset"].setdefault("extras", {})
    extras["song_bake_sha256"] = hashlib.sha256(source).hexdigest()
    return pack(meta, data)


def refresh(path, payload):
    path.parent.mkdir(parents=True, exist_ok=True)
    f = tempfile.NamedTemporaryFile(dir=path.parent, prefix=path.name, delete=False)
    tmp = Path(f.name)
    try:
        with f:
            f.write(payload)
            f.flush()
            os.fsync(f.fileno())
        tmp.replace(path)
    finally:
        tmp.unlink(missing_ok=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    args = parser.parse_args()
    stale = []
    for stem in NAMES:
        name = stem + ".glb"
        target = MODELS / "song_light" / name
        result = recover((MODELS / name).read_bytes())
        if not target.exists() or target.read_bytes() != result:
            if args.write:
                refresh(target, result)
            else:
                stale.append(name)
    if stale:
        raise SystemExit("run fit_song_light.py --write for " + ", ".join(stale))
    print(f"Verified {len(NAMES)} Song models")


if __name__ == "__main__":
    main()
