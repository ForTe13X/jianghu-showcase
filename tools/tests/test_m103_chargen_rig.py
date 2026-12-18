#!/usr/bin/env python3
"""
M103 — Pure-Stdlib Unit & Anti-Tautology Test Suite for the 72-Joint Multi-Morph
Northern Song Citizen Base Rig GLB (`song_citizen_72j_base.glb`).

Independently parses serialized binary glTF 2.0 buffers using Python stdlib (`struct`, `json`, `math`)
with zero third-party dependencies, cross-checks exact 72-joint schema parity against
`rust/crates/jianghu_core/src/resident_dna.rs`, and runs destructive anti-tautology negative controls.

All temporary test artifacts live strictly under `E:\\tmp\\jianghu\\m103_test_scratch` (never C: or D:).
"""

from __future__ import annotations

import hashlib
import json
import math
import re
import shutil
import struct
import tempfile
import unittest
from pathlib import Path
from typing import Any

from tools.gen_chargen_v2_rig_glb import (
    AR7_TARGET_STATURE_M,
    DEFAULT_AUDIT_MD,
    DEFAULT_GLB_PATH,
    EXPECTED_GROUP_COUNTS,
    EXPECTED_JOINT_COUNT,
    REPO_ROOT,
    REQUIRED_MORPH_TARGET_NAMES,
    generate_chargen_v2_rig_glb,
    inspect_rig_glb,
    mutate_glb_truncate_to_27_joints,
    mutate_glb_zero_morph_target,
    pack_glb_bytes,
    validate_rig_glb,
)

E_TEST_SCRATCH = Path(r"E:\tmp\jianghu\m103_test_scratch")
RESIDENT_DNA_RS = REPO_ROOT / "rust" / "crates" / "jianghu_core" / "src" / "resident_dna.rs"


def _independent_read_glb(path: Path) -> tuple[dict[str, Any], bytes]:
    """Independent stdlib GLB container parser (decoupled from generator internals)."""
    raw = path.read_bytes()
    if len(raw) < 28:
        raise AssertionError(f"GLB too short: {len(raw)} bytes")
    magic, version, length = struct.unpack_from("<III", raw, 0)
    if magic != 0x46546C67 or version != 2 or length != len(raw):
        raise AssertionError(f"Invalid GLB header: magic=0x{magic:08x}, version={version}, len={length}/{len(raw)}")
    c0_len, c0_type = struct.unpack_from("<II", raw, 12)
    if c0_type != 0x4E4F534A:
        raise AssertionError(f"Chunk 0 is not JSON: 0x{c0_type:08x}")
    doc = json.loads(raw[20 : 20 + c0_len].decode("utf-8"))
    c1_off = 20 + c0_len
    c1_len, c1_type = struct.unpack_from("<II", raw, c1_off)
    if c1_type != 0x004E4942:
        raise AssertionError(f"Chunk 1 is not BIN: 0x{c1_type:08x}")
    blob = raw[c1_off + 8 : c1_off + 8 + c1_len]
    return doc, blob


def _independent_read_acc(doc: dict[str, Any], blob: bytes, acc_idx: int) -> list[tuple[Any, ...]]:
    acc = doc["accessors"][acc_idx]
    bv = doc["bufferViews"][acc["bufferView"]]
    fmt_map = {5120: ("b", 1), 5121: ("B", 1), 5122: ("h", 2), 5123: ("H", 2), 5125: ("I", 4), 5126: ("f", 4)}
    cnt_map = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}
    fch, bsz = fmt_map[acc["componentType"]]
    ncomp = cnt_map[acc["type"]]
    count = acc["count"]
    off = bv.get("byteOffset", 0) + acc.get("byteOffset", 0)
    stride = bv.get("byteStride", bsz * ncomp)
    fmt = f"<{ncomp}{fch}"
    return [struct.unpack_from(fmt, blob, off + i * stride) for i in range(count)]


def _parse_rust_song_rig_72_schema(rs_path: Path) -> list[tuple[int, int, str, str]]:
    """Extract authoritative 72-joint (index, parent, name, group) entries directly from resident_dna.rs."""
    src = rs_path.read_text(encoding="utf-8")
    m = re.search(
        r"pub const SONG_RIG_72_SCHEMA:\s*\[SongJointSpec;\s*SONG_RIG_72_JOINT_COUNT\]\s*=\s*\[(.*?)\];",
        src,
        re.DOTALL,
    )
    if not m:
        raise AssertionError("Could not locate SONG_RIG_72_SCHEMA in resident_dna.rs")
    body = m.group(1)
    entries = re.findall(
        r'SongJointSpec\s*\{\s*index:\s*(\d+),\s*parent:\s*(-?\d+),\s*name:\s*"([^"]+)",\s*group:\s*SongJointGroup::([A-Za-z0-9_]+),?\s*\}',
        body,
    )
    return [(int(i), int(p), nm, grp) for i, p, nm, grp in entries]


def _mat4_det_col_major(m: tuple[float, ...]) -> float:
    a = [[m[c * 4 + r] for c in range(4)] for r in range(4)]

    def det3(rs: tuple[int, int, int], cs: tuple[int, int, int]) -> float:
        r0, r1, r2 = rs
        c0, c1, c2 = cs
        return (
            a[r0][c0] * (a[r1][c1] * a[r2][c2] - a[r1][c2] * a[r2][c1])
            - a[r0][c1] * (a[r1][c0] * a[r2][c2] - a[r1][c2] * a[r2][c0])
            + a[r0][c2] * (a[r1][c0] * a[r2][c1] - a[r1][c1] * a[r2][c0])
        )

    return (
        a[0][0] * det3((1, 2, 3), (1, 2, 3))
        - a[0][1] * det3((1, 2, 3), (0, 2, 3))
        + a[0][2] * det3((1, 2, 3), (0, 1, 3))
        - a[0][3] * det3((1, 2, 3), (0, 1, 2))
    )


class TestM103ChargenRigGlb(unittest.TestCase):
    """Independent binary verification & anti-tautology controls for song_citizen_72j_base.glb."""

    def setUp(self) -> None:
        E_TEST_SCRATCH.mkdir(parents=True, exist_ok=True)
        self.tmp_dir = Path(tempfile.mkdtemp(prefix="m103_rig_", dir=str(E_TEST_SCRATCH)))

    def tearDown(self) -> None:
        shutil.rmtree(self.tmp_dir, ignore_errors=True)

    def test_independent_binary_parse_72_joints_and_rust_schema_parity(self) -> None:
        """Verify exact 72 joints, Rust SONG_RIG_72_SCHEMA parity, and non-singular IBMs from disk."""
        self.assertTrue(DEFAULT_GLB_PATH.is_file(), f"Missing generated GLB: {DEFAULT_GLB_PATH}")
        doc, blob = _independent_read_glb(DEFAULT_GLB_PATH)

        rust_schema = _parse_rust_song_rig_72_schema(RESIDENT_DNA_RS)
        self.assertEqual(len(rust_schema), EXPECTED_JOINT_COUNT)

        skins = doc.get("skins", [])
        self.assertGreaterEqual(len(skins), 1)
        skin = skins[0]
        joint_nodes = skin["joints"]
        self.assertEqual(len(joint_nodes), EXPECTED_JOINT_COUNT, "Skin must have exact 72 joints")

        nodes = doc["nodes"]
        parent_by_node: dict[int, int] = {}
        for ni, node in enumerate(nodes):
            for ch in node.get("children", []):
                parent_by_node[ch] = ni
        node_to_joint = {ni: ji for ji, ni in enumerate(joint_nodes)}

        group_counts: dict[str, int] = {}
        for idx, exp_parent, exp_name, exp_group in rust_schema:
            ni = joint_nodes[idx]
            node = nodes[ni]
            self.assertEqual(node["name"], exp_name, f"Joint {idx} name mismatch")
            actual_group = node.get("extras", {}).get("song_joint_group")
            self.assertEqual(actual_group, exp_group, f"Joint {exp_name} group mismatch")
            group_counts[actual_group] = group_counts.get(actual_group, 0) + 1
            if exp_parent == -1:
                self.assertNotIn(ni, parent_by_node, "Root joint must have no parent")
            else:
                self.assertEqual(
                    node_to_joint[parent_by_node[ni]],
                    exp_parent,
                    f"Joint {exp_name} parent mismatch",
                )
        self.assertEqual(group_counts, EXPECTED_GROUP_COUNTS)

        # Independently verify all 72 column-major inverseBindMatrices are finite & non-singular
        ibms = _independent_read_acc(doc, blob, skin["inverseBindMatrices"])
        self.assertEqual(len(ibms), EXPECTED_JOINT_COUNT)
        for ji, m in enumerate(ibms):
            self.assertTrue(all(math.isfinite(v) for v in m), f"Non-finite IBM at joint {ji}")
            det = _mat4_det_col_major(m)
            self.assertAlmostEqual(abs(det), 1.0, places=4, msg=f"Singular IBM at joint {ji}: det={det}")

    def test_skinning_weights_normals_uvs_materials_and_ar7_bounds(self) -> None:
        """Verify normalized WEIGHTS_0, u16 JOINTS_0 in 0..72, >=4 PBR materials, and AR7 1.72 m bounds."""
        doc, blob = _independent_read_glb(DEFAULT_GLB_PATH)
        materials = doc.get("materials", [])
        self.assertGreaterEqual(len(materials), 4, "Need >= 4 distinct PBR material slots")
        mat_names = [m["name"] for m in materials]
        self.assertEqual(len(mat_names), len(set(mat_names)), "Material names must be distinct")

        min_y = float("inf")
        max_y = float("-inf")
        total_verts = 0
        total_tris = 0
        active_joints: set[int] = set()

        for prim in doc["meshes"][0]["primitives"]:
            attrs = prim["attributes"]
            pos = _independent_read_acc(doc, blob, attrs["POSITION"])
            nrm = _independent_read_acc(doc, blob, attrs["NORMAL"])
            uvs = _independent_read_acc(doc, blob, attrs["TEXCOORD_0"])
            jnts = _independent_read_acc(doc, blob, attrs["JOINTS_0"])
            wgts = _independent_read_acc(doc, blob, attrs["WEIGHTS_0"])
            idxs = [t[0] for t in _independent_read_acc(doc, blob, prim["indices"])]

            self.assertEqual(doc["accessors"][attrs["JOINTS_0"]]["componentType"], 5123)
            vcount = len(pos)
            total_verts += vcount
            total_tris += len(idxs) // 3
            self.assertEqual(len(idxs) % 3, 0)
            self.assertTrue(all(0 <= ii < vcount for ii in idxs))

            for x, y, z in pos:
                self.assertTrue(math.isfinite(x) and math.isfinite(y) and math.isfinite(z))
                min_y = min(min_y, y)
                max_y = max(max_y, y)

            for nx, ny, nz in nrm:
                self.assertTrue(math.isfinite(nx) and math.isfinite(ny) and math.isfinite(nz))
                nlen = math.sqrt(nx * nx + ny * ny + nz * nz)
                self.assertLess(abs(nlen - 1.0), 1e-3, f"Non-unit normal length {nlen}")

            for u, v in uvs:
                self.assertTrue(math.isfinite(u) and math.isfinite(v))

            for j4, w4 in zip(jnts, wgts):
                self.assertTrue(all(0 <= j < EXPECTED_JOINT_COUNT for j in j4))
                self.assertTrue(all(math.isfinite(w) and w >= -1e-6 for w in w4))
                self.assertLess(abs(sum(w4) - 1.0), 1e-4, f"Unnormalized WEIGHTS_0 sum={sum(w4)}")
                for j, w in zip(j4, w4):
                    if w > 1e-4:
                        active_joints.add(j)

        self.assertGreater(total_verts, 1000)
        self.assertGreater(total_tris, 1500)
        self.assertGreaterEqual(len(active_joints), 70, "All anatomical joints must carry skinning weights")
        # Exact AR7 1.72 m human anchor & min_y == 0.0000 m
        self.assertAlmostEqual(min_y, 0.0, places=4, msg=f"Expected min_y == 0.0000 m, got {min_y}")
        self.assertGreaterEqual(max_y, 1.70)
        self.assertLessEqual(max_y, 1.74)
        self.assertAlmostEqual(max_y, AR7_TARGET_STATURE_M, places=3)

    def test_eight_morph_targets_nonzero_finite_in_binary_buffers(self) -> None:
        """Verify >= 8 real morph TARGETS with non-zero finite binary POSITION deltas and sole pinning."""
        doc, blob = _independent_read_glb(DEFAULT_GLB_PATH)
        mesh0 = doc["meshes"][0]
        target_names = mesh0.get("extras", {}).get("targetNames", [])
        self.assertEqual(tuple(target_names), REQUIRED_MORPH_TARGET_NAMES)
        self.assertEqual(len(mesh0.get("weights", [])), len(REQUIRED_MORPH_TARGET_NAMES))

        per_target_max = [0.0] * len(REQUIRED_MORPH_TARGET_NAMES)
        per_target_nonzero = [0] * len(REQUIRED_MORPH_TARGET_NAMES)

        for prim in mesh0["primitives"]:
            pos = _independent_read_acc(doc, blob, prim["attributes"]["POSITION"])
            targets = prim.get("targets", [])
            self.assertEqual(len(targets), len(REQUIRED_MORPH_TARGET_NAMES))
            for ti, tdict in enumerate(targets):
                dpos = _independent_read_acc(doc, blob, tdict["POSITION"])
                self.assertEqual(len(dpos), len(pos))
                for (px, py, pz), (dx, dy, dz) in zip(pos, dpos):
                    self.assertTrue(math.isfinite(dx) and math.isfinite(dy) and math.isfinite(dz))
                    mag = math.sqrt(dx * dx + dy * dy + dz * dz)
                    if mag > 1e-6:
                        per_target_nonzero[ti] += 1
                        per_target_max[ti] = max(per_target_max[ti], mag)
                    # Grounded sole vertices must remain pinned at y=0 under stature_tall morph
                    if ti == 0 and py <= 0.015:
                        self.assertAlmostEqual(dy, 0.0, places=6)

        for ti, name in enumerate(REQUIRED_MORPH_TARGET_NAMES):
            with self.subTest(morph_target=name):
                self.assertGreater(per_target_nonzero[ti], 0, f"Morph target {name} has zero affected verts")
                self.assertGreater(per_target_max[ti], 0.005, f"Morph target {name} max delta too tiny")

    def test_bit_exact_deterministic_regeneration(self) -> None:
        """Regenerating into scratch produces byte-identical SHA-256 to checked-in GLB."""
        regen_path = self.tmp_dir / "regen_song_citizen_72j_base.glb"
        generate_chargen_v2_rig_glb(regen_path)
        sha_disk = hashlib.sha256(DEFAULT_GLB_PATH.read_bytes()).hexdigest()
        sha_regen = hashlib.sha256(regen_path.read_bytes()).hexdigest()
        self.assertEqual(sha_disk, sha_regen, "Procedural GLB generation must be bit-exact deterministic")

    def test_negative_control_zero_morph_target_fails_validation(self) -> None:
        """Anti-tautology #1: corrupting a morph target to all-zero binary deltas MUST fail validation."""
        bad_glb = self.tmp_dir / "corrupt_zero_morph.glb"
        mutate_glb_zero_morph_target(DEFAULT_GLB_PATH, bad_glb, target_index=4)
        info = inspect_rig_glb(bad_glb)
        ok, errors = validate_rig_glb(info)
        self.assertFalse(ok, "Validator MUST reject a GLB with an all-zero morph target")
        joined = " | ".join(errors)
        self.assertIn("facs_smile", joined)
        self.assertIn("all-zero", joined)

    def test_negative_control_27_joint_truncation_fails_validation(self) -> None:
        """Anti-tautology #2: dropping from 72 joints to 27 legacy HM08 joints MUST fail validation."""
        bad_glb = self.tmp_dir / "corrupt_27j.glb"
        mutate_glb_truncate_to_27_joints(DEFAULT_GLB_PATH, bad_glb)
        info = inspect_rig_glb(bad_glb)
        ok, errors = validate_rig_glb(info)
        self.assertFalse(ok, "Validator MUST reject a 27-joint truncated rig")
        joined = " | ".join(errors)
        self.assertIn("joint count 27 != expected 72", joined)

    def test_negative_control_unnormalized_weights_and_floating_base_fail(self) -> None:
        """Anti-tautology #3: corrupting WEIGHTS_0 sum and lifting min_y off ground MUST fail validation."""
        doc, blob = _independent_read_glb(DEFAULT_GLB_PATH)
        mut_bin = bytearray(blob)
        # Corrupt vertex 0 WEIGHTS_0 of primitive 0 to sum = 0.25
        w_acc = doc["accessors"][doc["meshes"][0]["primitives"][0]["attributes"]["WEIGHTS_0"]]
        w_bv = doc["bufferViews"][w_acc["bufferView"]]
        w_off = w_bv.get("byteOffset", 0) + w_acc.get("byteOffset", 0)
        struct.pack_into("<4f", mut_bin, w_off, 0.25, 0.0, 0.0, 0.0)
        # Lift every primitive's Y coordinates by +0.08 m (breaks min_y == 0 and max_y <= 1.74)
        for prim in doc["meshes"][0]["primitives"]:
            p_acc = doc["accessors"][prim["attributes"]["POSITION"]]
            p_bv = doc["bufferViews"][p_acc["bufferView"]]
            p_off = p_bv.get("byteOffset", 0) + p_acc.get("byteOffset", 0)
            for i in range(p_acc["count"]):
                x, y, z = struct.unpack_from("<3f", mut_bin, p_off + i * 12)
                struct.pack_into("<3f", mut_bin, p_off + i * 12, x, y + 0.08, z)
        bad_glb = self.tmp_dir / "corrupt_weights_and_y.glb"
        bad_glb.write_bytes(pack_glb_bytes(doc, bytes(mut_bin)))

        info = inspect_rig_glb(bad_glb)
        ok, errors = validate_rig_glb(info)
        self.assertFalse(ok)
        joined = " | ".join(errors)
        self.assertIn("WEIGHTS_0 unit-sum error", joined)
        self.assertIn("ungrounded AR7 base", joined)

    def test_audit_markdown_report_exists_and_bilingual(self) -> None:
        """Verify M103 audit markdown report exists, passes, and follows EN-first / ZH-aux discipline."""
        self.assertTrue(DEFAULT_AUDIT_MD.is_file(), f"Missing audit markdown: {DEFAULT_AUDIT_MD}")
        text = DEFAULT_AUDIT_MD.read_text(encoding="utf-8")
        self.assertIn("Audit Verdict", text)
        self.assertIn("**`PASS`**", text)
        self.assertIn("`72`", text)
        self.assertIn("`min_y = 0.0000 m`", text)
        self.assertIn("`max_y = 1.7200 m`", text)
        for tname in REQUIRED_MORPH_TARGET_NAMES:
            self.assertIn(f"`{tname}`", text)
        self.assertIn("反套娃", text)

        # Verify failed GLB renders truthful FAIL verdict (never greenwashes)
        bad_glb = self.tmp_dir / "corrupt_report_check.glb"
        mutate_glb_truncate_to_27_joints(DEFAULT_GLB_PATH, bad_glb)
        bad_info = inspect_rig_glb(bad_glb)
        bad_ok, bad_errs = validate_rig_glb(bad_info)
        self.assertFalse(bad_ok)
        bad_md = self.tmp_dir / "bad_audit.md"
        from tools.gen_chargen_v2_rig_glb import write_audit_markdown

        write_audit_markdown(bad_info, bad_ok, bad_errs, [], bad_md)
        bad_text = bad_md.read_text(encoding="utf-8")
        self.assertIn("**`FAIL`**", bad_text)
        self.assertIn("joint count 27 != expected 72", bad_text)


if __name__ == "__main__":
    unittest.main()
