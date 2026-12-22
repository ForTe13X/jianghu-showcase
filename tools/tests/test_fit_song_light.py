"""Byte-level regressions for the original Song bake, independent of Blender."""
import hashlib
from pathlib import Path
import struct
import unittest

from tools.art import fit_song_light as light


class SongLightTest(unittest.TestCase):
    def source(self):
        raw = (light.MODELS / "bronze_ding.glb").read_bytes()
        meta, data = light.unpack(raw)
        attrs = meta["meshes"][0]["primitives"][0]["attributes"]
        start, _ = light.span(meta, attrs["COLOR_1"])
        return meta, bytearray(data), attrs, start

    def test_real_bake_changes_only_the_intended_colour_bytes(self):
        root = Path(__file__).resolve().parents[2]
        slots = (root / "rust/crates/jianghu_client/src/textures.rs").read_text(encoding="utf-8")
        models = {p.stem for p in light.MODELS.glob("*.glb") if b'"COLOR_1"' in p.read_bytes()}
        self.assertEqual(set(light.NAMES), models)
        primitives = vertices = changed = 0
        for name in light.NAMES:
            raw = (light.MODELS / f"{name}.glb").read_bytes()
            fitted = (light.MODELS / f"song_light/{name}.glb").read_bytes()
            self.assertIn(f"song_light/{name}", slots)
            self.assertEqual(light.recover(raw), fitted)
            expected, source = light.unpack(raw)
            actual, output = light.unpack(fitted)
            self.assertEqual(actual["asset"]["extras"].pop("song_bake_sha256"),
                             hashlib.sha256(raw).hexdigest())
            expected["asset"].setdefault("extras", {})
            restore = bytearray(output)
            for mesh in expected["meshes"]:
                for primitive in mesh["primitives"]:
                    primitives += 1
                    attrs = primitive["attributes"]
                    idx = attrs.pop("COLOR_1")
                    attrs["COLOR_0"] = idx
                    a = expected["accessors"][idx]
                    v = expected["bufferViews"][a["bufferView"]]
                    start = v.get("byteOffset", 0) + a.get("byteOffset", 0)
                    for n in range(a["count"]):
                        vertices += 1
                        i = start + n * v.get("byteStride", 4)
                        r, g, b, alpha = output[i:i + 4]
                        self.assertEqual((g, b, alpha), (r, r, 255))
                        self.assertTrue(180 <= r <= 255)
                        changed += int(r != source[i])
                        restore[i:i + 3] = source[i:i + 3]
            self.assertEqual(expected, actual)
            self.assertEqual(restore, source)
        self.assertEqual((primitives, vertices), (62, 28161))
        self.assertGreater(changed, vertices // 2)

    def test_west_lake_gate_keeps_the_opening_and_both_cutaway_nodes(self):
        from tools.art import fit_pier as pier
        old, raw = light.unpack(pier.SOURCE.read_bytes())
        new, buf = light.unpack(pier.OUTPUT.read_bytes())
        self.assertEqual(old["nodes"], new["nodes"])
        self.assertTrue(buf.startswith(raw))
        self.assertEqual(new["asset"]["extras"]["pier_source_sha256"],
                         hashlib.sha256(pier.SOURCE.read_bytes()).hexdigest())
        original = {m["name"]: m for m in old["meshes"]}
        rebuilt = {m["name"]: m for m in new["meshes"]}
        self.assertEqual(set(original),set(rebuilt))
        self.assertEqual(original["pier_stone_plinths"], rebuilt["pier_stone_plinths"])
        limits = {"pier_roof": 2.91, "pier_palace_lanterns": 2.05, "pier_gilt_plaque": 2.67}
        for key, bottom in limits.items():
            for p in rebuilt[key]["primitives"][:1 if key == "pier_roof" else None]:
                a = new["accessors"][p["attributes"]["POSITION"]]
                self.assertGreaterEqual(a["min"][1], bottom)
                if key == "pier_roof":
                    self.assertGreater(a["max"][1], 3.9)
                    self.assertLess(max(abs(a[e][0]) for e in ("min","max"))*1.32,2.78)
                    self.assertLess(max(abs(a[e][2]) for e in ("min","max")),1.05)
        def column(index, fmt):
            a = new["accessors"][index]
            view = new["bufferViews"][a["bufferView"]]
            start = view["byteOffset"]
            self.assertEqual(a["count"]*struct.calcsize("<"+fmt), view["byteLength"])
            return list(struct.iter_unpack("<"+fmt, buf[start:start+view["byteLength"]]))

        roof, lintels = rebuilt["pier_roof"]["primitives"]
        post, = rebuilt["pier_vermilion_frame"]["primitives"]
        frame, = original["pier_vermilion_frame"]["primitives"]
        # Repartition exactly the old surface. No duplicate, missing,
        # reversed, retextured or reoriented triangles.
        def faces(p):
            self.assertEqual(dict(p, indices=frame["indices"]), frame)
            ids = column(p["indices"], "H")
            return list(zip(*[iter(i for i, in ids)]*3))

        self.assertCountEqual(faces(frame), faces(post) + faces(lintels))
        source = column(frame["attributes"]["POSITION"], "3f")
        self.assertTrue(all(source[i][1] >= 2.549 for tri in faces(lintels) for i in tri))
        self.assertTrue(all(abs(source[i][0]) > 1.34 for tri in faces(post) for i in tri))
        sign, text = rebuilt["pier_gilt_plaque"]["primitives"]
        lamp, hangers = rebuilt["pier_palace_lanterns"]["primitives"]
        self.assertEqual(original["pier_palace_lanterns"]["primitives"][0], lamp)
        self.assertEqual(new["materials"][sign["material"]]["name"], "PierGiltPlaque")
        for p in [sign, text, hangers, roof]:
            attrs = p["attributes"]
            xyz = column(attrs["POSITION"], "3f")
            normals = column(attrs["NORMAL"], "3f")
            self.assertTrue(0 < len(xyz) < 65536)
            self.assertEqual(len(xyz),len(normals))
            self.assertEqual(len(xyz),len(column(attrs["COLOR_0"],"4B")))
            tris = column(p["indices"],"H")
            self.assertEqual(len(tris) % 3, 0)
            self.assertLess(max(tris)[0],len(xyz))
            for offset in range(0,len(tris),3):
                (a,), (b,), (c,) = tris[offset:offset+3]
                n = pier.cross(pier.sub(xyz[b],xyz[a]), pier.sub(xyz[c],xyz[a]))
                self.assertGreater(pier.dot(n, normals[a]), 0.)

        attrs = text["attributes"]
        xyz = column(attrs["POSITION"],"3f")
        uv = column(attrs["TEXCOORD_0"],"2f")
        self.assertEqual((len(xyz),len(uv)), (8,8))
        for (x,y,z), (u,v) in zip(xyz,uv):
            self.assertEqual(x*z > 0, u == 1.)
            self.assertEqual(y > 2.85, v == 0.)
        mat = new["materials"][text["material"]]["pbrMetallicRoughness"]
        texture = new["textures"][mat["baseColorTexture"]["index"]]
        self.assertEqual(new["samplers"][texture["sampler"]]["magFilter"],9729)
        image = new["images"][texture["source"]]
        self.assertEqual(image["mimeType"], "image/png")
        v = new["bufferViews"][image["bufferView"]]
        start = v["byteOffset"]
        self.assertEqual(buf[start:start+8],b"\x89PNG\r\n\x1a\n")
        self.assertEqual(struct.unpack_from(">2I",buf,start+16), (650,128))
        src = Path(__file__).resolve().parents[2] / "rust/crates/jianghu_client/src"
        bindings = (src/"m76_atmosphere_wildlife.rs").read_text(encoding="utf-8")
        self.assertEqual(bindings.count("WorldAssetRoot(tex.linan_boarding_arch.clone())"), 1)
        self.assertIn("tex.glb_m84_lantern_pier_boarding_arch.clone()", bindings)

    def test_gate_regenerates_with_the_authoring_font(self):
        from io import BytesIO
        from tools.art import fit_pier as pier
        try:
            from PIL import Image
            import PIL.ImageFont  # noqa: F401
        except ImportError:
            self.skipTest("rerun with the authoring Pillow and FreeType to verify typography")

        saved_raw = pier.OUTPUT.read_bytes()
        regen_raw = pier.fit(pier.SOURCE.read_bytes())
        if saved_raw == regen_raw:
            return

        # Pillow/FreeType minor versions can differ on a handful of glyph-edge AA pixels
        # and zlib compression bytes while every non-PNG geometry/material byte stays identical.
        saved_meta, saved_buf = light.unpack(saved_raw)
        regen_meta, regen_buf = light.unpack(regen_raw)

        img_bv_idx = saved_meta["images"][-1]["bufferView"]
        self.assertEqual(img_bv_idx, regen_meta["images"][-1]["bufferView"])

        def strip_png_offsets(meta):
            m = {k: v for k, v in meta.items() if k not in ("buffers", "bufferViews")}
            bvs = []
            for idx, bv in enumerate(meta["bufferViews"]):
                if idx == img_bv_idx:
                    bvs.append({k: v for k, v in bv.items() if k != "byteLength"})
                elif idx > img_bv_idx:
                    bvs.append({k: v for k, v in bv.items() if k != "byteOffset"})
                else:
                    bvs.append(bv)
            m["bufferViews"] = bvs
            return m

        self.assertEqual(strip_png_offsets(saved_meta), strip_png_offsets(regen_meta))
        for idx, (sbv, rbv) in enumerate(zip(saved_meta["bufferViews"], regen_meta["bufferViews"])):
            if idx == img_bv_idx:
                continue
            s_slice = saved_buf[sbv.get("byteOffset", 0) : sbv.get("byteOffset", 0) + sbv["byteLength"]]
            r_slice = regen_buf[rbv.get("byteOffset", 0) : rbv.get("byteOffset", 0) + rbv["byteLength"]]
            self.assertEqual(s_slice, r_slice, f"non-PNG bufferView {idx} drifted")

        s_bv = saved_meta["bufferViews"][img_bv_idx]
        r_bv = regen_meta["bufferViews"][img_bv_idx]
        s_img = Image.open(BytesIO(saved_buf[s_bv["byteOffset"] : s_bv["byteOffset"] + s_bv["byteLength"]]))
        r_img = Image.open(BytesIO(regen_buf[r_bv["byteOffset"] : r_bv["byteOffset"] + r_bv["byteLength"]]))
        self.assertEqual(s_img.size, (650, 128))
        self.assertEqual(r_img.size, (650, 128))
        self.assertEqual(s_img.mode, r_img.mode)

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
        mean_diff = abs_sum / (total_px * 3)
        self.assertLess(
            diff_px / total_px,
            0.0025,
            f"inscription raster diverged beyond FreeType AA tolerance ({diff_px}/{total_px} px)",
        )
        self.assertLess(
            mean_diff,
            0.05,
            f"inscription mean channel delta too high ({mean_diff:.4f})",
        )

    def test_bake_transfer_retains_a_bounded_contact_shadow(self):
        tone = [light.brightness(i) for i in range(256)]
        self.assertEqual(tone, sorted(tone))
        self.assertEqual((tone[0], tone[45], tone[-1]), (181, 181, 255))
        self.assertTrue(217 <= tone[128] <= 220)

    def test_invalid_or_already_fitted_inputs_are_never_silently_rewritten(self):
        for case in ("tinted", "alpha", "bound", "stride", "position", "overlap", "overrun"):
            with self.subTest(case=case):
                meta, data, attrs, start = self.source()
                acc = meta["accessors"][attrs["COLOR_1"]]
                view = meta["bufferViews"][acc["bufferView"]]
                if case == "tinted":
                    data[start] ^= 255
                elif case == "alpha":
                    data[start + 3] = 28
                elif case == "bound":
                    attrs["COLOR_0"] = attrs["COLOR_1"]
                elif case == "stride":
                    view["byteStride"] = 12
                elif case == "position":
                    acc["count"] += 1
                elif case == "overlap":
                    view["byteOffset"] = 0
                else:
                    acc["byteOffset"] = view["byteLength"]
                with self.assertRaises(ValueError):
                    light.recover(light.pack(meta, data))


if __name__ == "__main__":
    unittest.main()
