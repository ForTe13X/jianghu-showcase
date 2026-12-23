#!/usr/bin/env python3
"""
M103 — CC0-Procedural 72-Joint Multi-Morph Northern Song Citizen Base Rig GLB Generator & Auditor.
(大宋七十二关节多变形目标基础骨骼网格生成器与独立二进制审计工具)

Closes Report-70 High Gap #3 (`CHARGEN_BIOMECH_V2`):
  - Pure Python stdlib (zero Blender / numpy / external package dependency), bit-deterministic.
  - Authors a valid glTF 2.0 binary (`rust/assets/models/chargen_v2/song_citizen_72j_base.glb`) with:
      1. Exact 72-joint hierarchical glTF `skin` matching `jianghu_core::resident_dna::SONG_RIG_72_SCHEMA`
         (7 Core/Spine + 9 Craniofacial Eye/Jaw/Brow + 10 Arms + 30 Articulated 10-Finger Phalanges +
          10 Legs/Feet + 6 Song Garment/Hair Secondary = 72 joints), column-major `inverseBindMatrices`,
         `JOINTS_0` (`u16` in `0..72`), and unit-sum `WEIGHTS_0` (`|sum - 1.0| < 1e-4`).
      2. 8 real glTF vertex morph targets (`TARGETS`) with finite, non-zero binary `POSITION` deltas
         and `extras.targetNames`:
         `stature_tall`, `shoulder_broad`, `waist_full`, `age_stoop`,
         `facs_smile`, `facs_brow_furrow`, `facs_blink`, `facs_jaw_open`.
      3. 5 distinct PBR material slots (`SongSkinPBR`, `SongOuterSilkRobePBR`,
         `SongInnerCollarSashPBR`, `SongFootwearLeatherPBR`, `SongHairCoiffurePBR`).
      4. Exact AR7 `1.7200 m` human stature anchor (`min_y == 0.0000 m`, `max_y == 1.7200 m`),
         finite unit normals, and finite `TEXCOORD_0` UVs.
  - `--audit` mode independently parses the `.glb` binary from disk (never trusting generator memory),
    runs 2 anti-tautology negative controls (zero-delta morph corruption & 27-joint truncation), and
    emits `reports/bevy_showcase/M103_CHARGEN_RIG_MORPH_AUDIT.md` (English-first, Chinese auxiliary).

Storage safety: Any scratch files are strictly kept under `E:\\tmp\\jianghu\\m103_audit_scratch`
(never C: or D:).
"""

from __future__ import annotations

import argparse
import copy
import hashlib
import json
import math
import shutil
import struct
import sys
import tempfile
import zlib
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parents[1]
DEFAULT_GLB_PATH = REPO_ROOT / "rust" / "assets" / "models" / "chargen_v2" / "song_citizen_72j_base.glb"
DEFAULT_AUDIT_MD = REPO_ROOT / "reports" / "bevy_showcase" / "M103_CHARGEN_RIG_MORPH_AUDIT.md"
AUDIT_SCRATCH_DIR = Path(r"E:\tmp\jianghu\m103_audit_scratch")

EXPECTED_JOINT_COUNT = 72
AR7_TARGET_STATURE_M = 1.7200

REQUIRED_MORPH_TARGET_NAMES: tuple[str, ...] = (
    "stature_tall",
    "shoulder_broad",
    "waist_full",
    "age_stoop",
    "facs_smile",
    "facs_brow_furrow",
    "facs_blink",
    "facs_jaw_open",
)

EXPECTED_GROUP_COUNTS: dict[str, int] = {
    "CoreSpine": 7,
    "CraniofacialEyeJawBrow": 9,
    "Arms": 10,
    "FingersLeft": 15,
    "FingersRight": 15,
    "LegsFeet": 10,
    "SongGarmentHair": 6,
}

# ---------------------------------------------------------------------------
# Authoritative 72-Joint Northern Song Skeletal Rig Schema
# Exact 1-to-1 parity with `rust/crates/jianghu_core/src/resident_dna.rs::SONG_RIG_72_SCHEMA`
# Right-handed Y-up (+X = character left, +Y = up, +Z = forward facing), meters.
# ---------------------------------------------------------------------------


def _build_72_joint_schema() -> list[dict[str, Any]]:
    """Build the canonical 72-joint Northern Song anatomical hierarchy at AR7 1.7200 m stature."""
    joints: list[tuple[int, int, str, str, tuple[float, float, float]]] = [
        # Core & Spine (0..7)
        (0, -1, "Root", "CoreSpine", (0.0000, 0.0000, 0.0000)),
        (1, 0, "Pelvis", "CoreSpine", (0.0000, 0.9000, 0.0000)),
        (2, 1, "Spine01", "CoreSpine", (0.0000, 1.0200, 0.0020)),
        (3, 2, "Spine02", "CoreSpine", (0.0000, 1.1550, 0.0040)),
        (4, 3, "Spine03", "CoreSpine", (0.0000, 1.3000, 0.0020)),
        (5, 4, "Neck01", "CoreSpine", (0.0000, 1.4450, 0.0020)),
        (6, 5, "Head", "CoreSpine", (0.0000, 1.5550, 0.0040)),
        # Craniofacial: Jaw, Dual Eye Gaze, Eyelids, 4 Brow Joints (7..16)
        (7, 6, "Jaw", "CraniofacialEyeJawBrow", (0.0000, 1.5600, 0.0280)),
        (8, 6, "EyeL", "CraniofacialEyeJawBrow", (0.0320, 1.6180, 0.0720)),
        (9, 6, "EyeR", "CraniofacialEyeJawBrow", (-0.0320, 1.6180, 0.0720)),
        (10, 6, "EyelidL", "CraniofacialEyeJawBrow", (0.0320, 1.6280, 0.0860)),
        (11, 6, "EyelidR", "CraniofacialEyeJawBrow", (-0.0320, 1.6280, 0.0860)),
        (12, 6, "BrowInnerL", "CraniofacialEyeJawBrow", (0.0180, 1.6440, 0.0920)),
        (13, 6, "BrowInnerR", "CraniofacialEyeJawBrow", (-0.0180, 1.6440, 0.0920)),
        (14, 6, "BrowOuterL", "CraniofacialEyeJawBrow", (0.0460, 1.6460, 0.0840)),
        (15, 6, "BrowOuterR", "CraniofacialEyeJawBrow", (-0.0460, 1.6460, 0.0840)),
        # Arms (16..26) — A-pose natural shoulder-to-hand drop matching AR7 1.72 m anthropometry
        (16, 4, "ClavicleL", "Arms", (0.0550, 1.4050, 0.0040)),
        (17, 16, "UpperArmL", "Arms", (0.1810, 1.3950, -0.0050)),
        (18, 17, "ForearmL", "Arms", (0.3380, 1.1400, -0.0080)),
        (19, 18, "WristTwistL", "Arms", (0.4220, 1.0050, 0.0020)),
        (20, 19, "HandL", "Arms", (0.4820, 0.9120, 0.0100)),
        (21, 4, "ClavicleR", "Arms", (-0.0550, 1.4050, 0.0040)),
        (22, 21, "UpperArmR", "Arms", (-0.1810, 1.3950, -0.0050)),
        (23, 22, "ForearmR", "Arms", (-0.3380, 1.1400, -0.0080)),
        (24, 23, "WristTwistR", "Arms", (-0.4220, 1.0050, 0.0020)),
        (25, 24, "HandR", "Arms", (-0.4820, 0.9120, 0.0100)),
    ]

    # Left 5 Fingers x 3 Phalanges (26..41) & Right 5 Fingers x 3 Phalanges (41..56)
    finger_specs: list[tuple[str, tuple[float, float, float], tuple[float, float, float], float]] = [
        # (prefix, base_offset_from_hand_L, direction_vec_L, phalanx_step_m)
        ("Thumb", (0.018, -0.022, 0.024), (0.35, -0.70, 0.62), 0.024),
        ("Index", (0.036, -0.056, 0.020), (0.44, -0.88, 0.16), 0.025),
        ("Middle", (0.040, -0.060, 0.004), (0.46, -0.88, 0.04), 0.027),
        ("Ring", (0.038, -0.058, -0.012), (0.44, -0.89, -0.08), 0.025),
        ("Pinky", (0.033, -0.052, -0.026), (0.42, -0.89, -0.18), 0.021),
    ]

    def add_hand_fingers(side: str, sign_x: float, hand_idx: int, group: str, start_idx: int) -> None:
        hx, hy, hz = (0.4820 * sign_x, 0.9120, 0.0100)
        idx = start_idx
        for prefix, (ox, oy, oz), (dx, dy, dz), step in finger_specs:
            dlen = math.sqrt(dx * dx + dy * dy + dz * dz)
            ux, uy, uz = (dx / dlen) * sign_x, dy / dlen, dz / dlen
            bx, by, bz = hx + ox * sign_x, hy + oy, hz + oz
            parent = hand_idx
            for phalanx in (1, 2, 3):
                dist = (phalanx - 1) * step
                px = round(bx + ux * dist, 4)
                py = round(by + uy * dist, 4)
                pz = round(bz + uz * dist, 4)
                joints.append((idx, parent, f"{prefix}0{phalanx}{side}", group, (px, py, pz)))
                parent = idx
                idx += 1

    add_hand_fingers("L", 1.0, 20, "FingersLeft", 26)
    add_hand_fingers("R", -1.0, 25, "FingersRight", 41)

    # Legs & Feet (56..66)
    joints.extend(
        [
            (56, 1, "ThighL", "LegsFeet", (0.0950, 0.8850, 0.0000)),
            (57, 56, "ShinL", "LegsFeet", (0.0980, 0.4550, 0.0060)),
            (58, 57, "AnkleL", "LegsFeet", (0.0980, 0.0680, -0.0100)),
            (59, 58, "FootBallL", "LegsFeet", (0.0980, 0.0240, 0.0980)),
            (60, 59, "ToeTipL", "LegsFeet", (0.0980, 0.0140, 0.1680)),
            (61, 1, "ThighR", "LegsFeet", (-0.0950, 0.8850, 0.0000)),
            (62, 61, "ShinR", "LegsFeet", (-0.0980, 0.4550, 0.0060)),
            (63, 62, "AnkleR", "LegsFeet", (-0.0980, 0.0680, -0.0100)),
            (64, 63, "FootBallR", "LegsFeet", (-0.0980, 0.0240, 0.0980)),
            (65, 64, "ToeTipR", "LegsFeet", (-0.0980, 0.0140, 0.1680)),
            # Song Garment & Hair Secondary Bones (66..72)
            (66, 18, "SleeveDrapeL", "SongGarmentHair", (0.3600, 1.0150, -0.0140)),
            (67, 23, "SleeveDrapeR", "SongGarmentHair", (-0.3600, 1.0150, -0.0140)),
            (68, 1, "RobeHemFront", "SongGarmentHair", (0.0000, 0.4200, 0.1450)),
            (69, 1, "RobeHemBack", "SongGarmentHair", (0.0000, 0.4200, -0.1450)),
            (70, 1, "SashTail", "SongGarmentHair", (0.0420, 0.6400, 0.1350)),
            (71, 6, "TopknotHair", "SongGarmentHair", (0.0000, 1.7020, 0.0060)),
        ]
    )

    assert len(joints) == EXPECTED_JOINT_COUNT
    schema: list[dict[str, Any]] = []
    for i, (idx, parent, name, group, pos) in enumerate(joints):
        assert idx == i, f"Joint index mismatch at {i}: got {idx}"
        assert (i == 0 and parent == -1) or (0 <= parent < i), f"Invalid parent {parent} for joint {name}"
        schema.append(
            {
                "index": idx,
                "parent": parent,
                "name": name,
                "group": group,
                "world_pos": pos,
            }
        )
    return schema


SONG_RIG_72_SCHEMA: list[dict[str, Any]] = _build_72_joint_schema()
JOINT_INDEX_BY_NAME: dict[str, int] = {j["name"]: j["index"] for j in SONG_RIG_72_SCHEMA}


# ---------------------------------------------------------------------------
# Pure-Stdlib Geometry & Skinning Builder
# ---------------------------------------------------------------------------


def _clamp(v: float, lo: float, hi: float) -> float:
    return lo if v < lo else (hi if v > hi else v)


def _smoothstep(edge0: float, edge1: float, x: float) -> float:
    if edge1 <= edge0:
        return 1.0 if x >= edge1 else 0.0
    t = _clamp((x - edge0) / (edge1 - edge0), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def _normalize_weights(pairs: list[tuple[int, float]]) -> tuple[tuple[int, int, int, int], tuple[float, float, float, float]]:
    """Collapse joint influences to top-4 valid joints in 0..72 with exact unit sum."""
    accum: dict[int, float] = {}
    for j_idx, w in pairs:
        if 0 <= j_idx < EXPECTED_JOINT_COUNT and w > 0.0 and math.isfinite(w):
            accum[j_idx] = accum.get(j_idx, 0.0) + w
    if not accum:
        return (1, 0, 0, 0), (1.0, 0.0, 0.0, 0.0)
    top = sorted(accum.items(), key=lambda kv: (-kv[1], kv[0]))[:4]
    total = sum(w for _, w in top)
    if total <= 1e-12:
        return (top[0][0], 0, 0, 0), (1.0, 0.0, 0.0, 0.0)
    j_out = [0, 0, 0, 0]
    w_out = [0.0, 0.0, 0.0, 0.0]
    for k, (j_idx, w) in enumerate(top):
        j_out[k] = j_idx
        w_out[k] = w / total
    # Enforce exact float32 unit sum on primary weight
    w_sum = sum(w_out)
    w_out[0] += 1.0 - w_sum
    return (j_out[0], j_out[1], j_out[2], j_out[3]), (w_out[0], w_out[1], w_out[2], w_out[3])


class MeshPrimitiveBuilder:
    """Accumulates triangulated, skinned geometry for a single PBR material slot."""

    def __init__(self, name: str, material_index: int) -> None:
        self.name = name
        self.material_index = material_index
        self.positions: list[tuple[float, float, float]] = []
        self.uvs: list[tuple[float, float]] = []
        self.joints: list[tuple[int, int, int, int]] = []
        self.weights: list[tuple[float, float, float, float]] = []
        self.indices: list[int] = []

    def add_vertex(
        self,
        pos: tuple[float, float, float],
        uv: tuple[float, float],
        influences: list[tuple[int, float]],
    ) -> int:
        idx = len(self.positions)
        j4, w4 = _normalize_weights(influences)
        self.positions.append((float(pos[0]), float(pos[1]), float(pos[2])))
        self.uvs.append((float(uv[0]), float(uv[1])))
        self.joints.append(j4)
        self.weights.append(w4)
        return idx

    def add_tri(self, a: int, b: int, c: int) -> None:
        if a != b and b != c and c != a:
            self.indices.extend((a, b, c))

    def add_quad(self, a: int, b: int, c: int, d: int) -> None:
        self.add_tri(a, b, c)
        self.add_tri(a, c, d)

    def add_loft_rings(
        self,
        rings: list[list[tuple[tuple[float, float, float], tuple[float, float], list[tuple[int, float]]]]],
        *,
        cap_bottom: bool = False,
        cap_top: bool = False,
        bottom_center: tuple[tuple[float, float, float], tuple[float, float], list[tuple[int, float]]] | None = None,
        top_center: tuple[tuple[float, float, float], tuple[float, float], list[tuple[int, float]]] | None = None,
        flip_winding: bool = False,
    ) -> None:
        """Connect closed radial rings (each ring len N >= 3) with outward CCW triangles."""
        ring_ids: list[list[int]] = []
        for ring in rings:
            ids = [self.add_vertex(p, uv, inf) for p, uv, inf in ring]
            ring_ids.append(ids)
        n = len(ring_ids[0])
        for r in range(len(ring_ids) - 1):
            r0 = ring_ids[r]
            r1 = ring_ids[r + 1]
            for i in range(n):
                j = (i + 1) % n
                if flip_winding:
                    self.add_quad(r0[i], r1[i], r1[j], r0[j])
                else:
                    self.add_quad(r0[i], r0[j], r1[j], r1[i])
        if cap_bottom and bottom_center is not None:
            bc = self.add_vertex(*bottom_center)
            r0 = ring_ids[0]
            for i in range(n):
                j = (i + 1) % n
                if flip_winding:
                    self.add_tri(bc, r0[i], r0[j])
                else:
                    self.add_tri(bc, r0[j], r0[i])
        if cap_top and top_center is not None:
            tc = self.add_vertex(*top_center)
            rt = ring_ids[-1]
            for i in range(n):
                j = (i + 1) % n
                if flip_winding:
                    self.add_tri(tc, rt[j], rt[i])
                else:
                    self.add_tri(tc, rt[i], rt[j])

    def compute_smooth_normals(self) -> list[tuple[float, float, float]]:
        """Compute area-weighted smooth vertex normals guaranteed finite and unit-length."""
        n_verts = len(self.positions)
        nx = [0.0] * n_verts
        ny = [0.0] * n_verts
        nz = [0.0] * n_verts
        pos = self.positions
        idx = self.indices
        for t in range(0, len(idx), 3):
            ia, ib, ic = idx[t], idx[t + 1], idx[t + 2]
            ax, ay, az = pos[ia]
            bx, by, bz = pos[ib]
            cx, cy, cz = pos[ic]
            e1x, e1y, e1z = bx - ax, by - ay, bz - az
            e2x, e2y, e2z = cx - ax, cy - ay, cz - az
            fx = e1y * e2z - e1z * e2y
            fy = e1z * e2x - e1x * e2z
            fz = e1x * e2y - e1y * e2x
            for k in (ia, ib, ic):
                nx[k] += fx
                ny[k] += fy
                nz[k] += fz
        normals: list[tuple[float, float, float]] = []
        for i in range(n_verts):
            x, y, z = nx[i], ny[i], nz[i]
            length = math.sqrt(x * x + y * y + z * z)
            if length > 1e-12 and math.isfinite(length):
                normals.append((x / length, y / length, z / length))
            else:
                normals.append((0.0, 1.0, 0.0))
        return normals

    def compute_smooth_tangents(
        self, normals: list[tuple[float, float, float]]
    ) -> list[tuple[float, float, float, float]]:
        """Compute Lengyel/MikkTSpace-compatible finite unit VEC4 tangents with handedness sign."""
        n_verts = len(self.positions)
        tx = [0.0] * n_verts
        ty = [0.0] * n_verts
        tz = [0.0] * n_verts
        bx = [0.0] * n_verts
        by = [0.0] * n_verts
        bz = [0.0] * n_verts
        pos = self.positions
        uvs = self.uvs
        idx = self.indices

        for t in range(0, len(idx), 3):
            ia, ib, ic = idx[t], idx[t + 1], idx[t + 2]
            ax, ay, az = pos[ia]
            bxp, byp, bzp = pos[ib]
            cx, cy, cz = pos[ic]
            ua, va = uvs[ia]
            ub, vb = uvs[ib]
            uc, vc = uvs[ic]

            e1x, e1y, e1z = bxp - ax, byp - ay, bzp - az
            e2x, e2y, e2z = cx - ax, cy - ay, cz - az
            du1, dv1 = ub - ua, vb - va
            du2, dv2 = uc - ua, vc - va
            det = du1 * dv2 - du2 * dv1
            if abs(det) < 1e-10:
                continue
            inv = 1.0 / det
            sdir_x = (dv2 * e1x - dv1 * e2x) * inv
            sdir_y = (dv2 * e1y - dv1 * e2y) * inv
            sdir_z = (dv2 * e1z - dv1 * e2z) * inv
            tdir_x = (-du2 * e1x + du1 * e2x) * inv
            tdir_y = (-du2 * e1y + du1 * e2y) * inv
            tdir_z = (-du2 * e1z + du1 * e2z) * inv
            for k in (ia, ib, ic):
                tx[k] += sdir_x
                ty[k] += sdir_y
                tz[k] += sdir_z
                bx[k] += tdir_x
                by[k] += tdir_y
                bz[k] += tdir_z

        tangents: list[tuple[float, float, float, float]] = []
        for i in range(n_verts):
            nx, ny, nz = normals[i]
            # Gram-Schmidt orthogonalize T against N
            dot_nt = nx * tx[i] + ny * ty[i] + nz * tz[i]
            ox = tx[i] - nx * dot_nt
            oy = ty[i] - ny * dot_nt
            oz = tz[i] - nz * dot_nt
            olen = math.sqrt(ox * ox + oy * oy + oz * oz)
            if olen > 1e-8 and math.isfinite(olen):
                ox, oy, oz = ox / olen, oy / olen, oz / olen
                # Handedness w = sign(dot(cross(N, T), B))
                cx_ = ny * oz - nz * oy
                cy_ = nz * ox - nx * oz
                cz_ = nx * oy - ny * ox
                w = -1.0 if (cx_ * bx[i] + cy_ * by[i] + cz_ * bz[i]) < 0.0 else 1.0
                tangents.append((ox, oy, oz, w))
            else:
                # Deterministic orthonormal fallback tangent for pole / degenerate UV vertices
                ref = (1.0, 0.0, 0.0) if abs(nx) < 0.85 else (0.0, 0.0, 1.0)
                fx = ref[1] * nz - ref[2] * ny
                fy = ref[2] * nx - ref[0] * nz
                fz = ref[0] * ny - ref[1] * nx
                flen = math.sqrt(fx * fx + fy * fy + fz * fz)
                tangents.append((fx / flen, fy / flen, fz / flen, 1.0))
        return tangents


def _add_tube_segment(
    builder: MeshPrimitiveBuilder,
    p0: tuple[float, float, float],
    p1: tuple[float, float, float],
    r0: float,
    r1: float,
    sides: int,
    inf0: list[tuple[int, float]],
    inf1: list[tuple[int, float]],
    *,
    cap_start: bool = True,
    cap_end: bool = True,
    v0: float = 0.0,
    v1: float = 1.0,
) -> None:
    """Build a tapered cylindrical limb/finger segment between `p0` and `p1` with outward normals."""
    dx, dy, dz = p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]
    axis_len = math.sqrt(dx * dx + dy * dy + dz * dz)
    if axis_len < 1e-6:
        return
    ax, ay, az = dx / axis_len, dy / axis_len, dz / axis_len
    ref = (0.0, 0.0, 1.0) if abs(az) < 0.85 else (1.0, 0.0, 0.0)
    # t1 = normalize(ref x a)
    t1x = ref[1] * az - ref[2] * ay
    t1y = ref[2] * ax - ref[0] * az
    t1z = ref[0] * ay - ref[1] * ax
    t1l = math.sqrt(t1x * t1x + t1y * t1y + t1z * t1z)
    t1x, t1y, t1z = t1x / t1l, t1y / t1l, t1z / t1l
    # t2 = a x t1
    t2x = ay * t1z - az * t1y
    t2y = az * t1x - ax * t1z
    t2z = ax * t1y - ay * t1x

    ring0 = []
    ring1 = []
    for i in range(sides):
        ang = (2.0 * math.pi * i) / sides
        ca, sa = math.cos(ang), math.sin(ang)
        rx = t1x * ca + t2x * sa
        ry = t1y * ca + t2y * sa
        rz = t1z * ca + t2z * sa
        u = i / float(sides)
        ring0.append(((p0[0] + rx * r0, p0[1] + ry * r0, p0[2] + rz * r0), (u, v0), inf0))
        ring1.append(((p1[0] + rx * r1, p1[1] + ry * r1, p1[2] + rz * r1), (u, v1), inf1))

    builder.add_loft_rings(
        [ring0, ring1],
        cap_bottom=cap_start,
        cap_top=cap_end,
        bottom_center=(p0, (0.5, v0), inf0) if cap_start else None,
        top_center=(p1, (0.5, v1), inf1) if cap_end else None,
    )


def _facial_skin_influences(x: float, y: float, z: float) -> list[tuple[int, float]]:
    """Compute anatomically localized weights over Head + all 9 facial joints (Jaw/Eyes/Eyelids/Brows)."""
    inf: list[tuple[int, float]] = [(JOINT_INDEX_BY_NAME["Head"], 0.45)]
    if y < 1.545:
        neck_w = _smoothstep(1.545, 1.500, y) * 0.45
        inf.append((JOINT_INDEX_BY_NAME["Neck01"], neck_w))
    # Lower jaw & chin region
    if z > 0.015 and y < 1.585:
        jaw_w = _smoothstep(1.585, 1.535, y) * _smoothstep(0.015, 0.065, z) * 0.90
        if jaw_w > 0.01:
            inf.append((JOINT_INDEX_BY_NAME["Jaw"], jaw_w))
    # Dual eye sockets, eyelids, and inner/outer brows (explicit influence for all 8 upper facial joints)
    facial_anchors = (
        ("EyeL", 0.032, 1.616, 0.078, 0.022),
        ("EyeR", -0.032, 1.616, 0.078, 0.022),
        ("EyelidL", 0.032, 1.628, 0.088, 0.024),
        ("EyelidR", -0.032, 1.628, 0.088, 0.024),
        ("BrowInnerL", 0.018, 1.644, 0.092, 0.024),
        ("BrowInnerR", -0.018, 1.644, 0.092, 0.024),
        ("BrowOuterL", 0.048, 1.646, 0.082, 0.026),
        ("BrowOuterR", -0.048, 1.646, 0.082, 0.026),
    )
    if z > 0.040:
        for name, ax, ay, az, sigma in facial_anchors:
            d2 = (x - ax) ** 2 + (y - ay) ** 2 + (z - az) ** 2
            w = math.exp(-d2 / (2.0 * sigma * sigma)) * 0.85
            if w > 0.03:
                inf.append((JOINT_INDEX_BY_NAME[name], w))
    return inf


def build_song_citizen_primitives() -> list[MeshPrimitiveBuilder]:
    """Construct all 5 multi-material PBR primitives for the 72-joint Song citizen base rig."""
    skin = MeshPrimitiveBuilder("SongSkin", 0)
    outer_robe = MeshPrimitiveBuilder("SongOuterSilkRobe", 1)
    collar_sash = MeshPrimitiveBuilder("SongInnerCollarSash", 2)
    footwear = MeshPrimitiveBuilder("SongFootwearLeather", 3)
    hair = MeshPrimitiveBuilder("SongHairCoiffure", 4)

    # ------------------------------------------------------------------
    # 1. SongSkinPBR (Mat 0): Sculpted Head/Face, Neck, Palms & 10x3 Fingers
    # ------------------------------------------------------------------
    # Sculpted craniofacial head (centered at y=1.610, chin=1.506, cranium apex=1.714)
    head_cx, head_cy, head_cz = 0.0, 1.610, 0.006
    head_rx, head_ry, head_rz = 0.082, 0.104, 0.095
    lat_rings = 16
    lon_segs = 24
    head_rings = []
    for li in range(1, lat_rings):
        v = li / float(lat_rings)  # 0=bottom chin, 1=top cranium
        phi = -0.5 * math.pi + v * math.pi
        cp, sp = math.cos(phi), math.sin(phi)
        ring = []
        for si in range(lon_segs):
            u = si / float(lon_segs)
            theta = u * 2.0 * math.pi
            # +Z forward at theta = 0: x = sin(theta), z = cos(theta)
            sx, cz = math.sin(theta), math.cos(theta)
            rx_local = head_rx * (0.86 + 0.16 * _smoothstep(-0.6, 0.4, sp))
            rz_local = head_rz * (0.94 + 0.08 * _smoothstep(-0.3, 0.5, sp))
            x = head_cx + rx_local * cp * sx
            y = head_cy + head_ry * sp
            z = head_cz + rz_local * cp * cz
            # Subtle anatomical sculpting on the anterior face (z > 0.05)
            if cz > 0.25:
                # Nose bridge relief
                nose_g = math.exp(-((x / 0.015) ** 2 + ((y - 1.602) / 0.022) ** 2))
                z += 0.014 * nose_g
                # Brow ridge prominence
                brow_g = math.exp(-((abs(x) - 0.030) / 0.022) ** 2 - ((y - 1.644) / 0.011) ** 2)
                z += 0.006 * brow_g
                # Cheekbone contour
                cheek_g = math.exp(-((abs(x) - 0.044) / 0.020) ** 2 - ((y - 1.592) / 0.016) ** 2)
                z += 0.006 * cheek_g
                # Chin taper
                if y < 1.555:
                    chin_t = _smoothstep(1.555, 1.510, y)
                    x *= 1.0 - 0.22 * chin_t
                    z += 0.006 * chin_t * max(0.0, cz)
            ring.append(((x, y, z), (u, v), _facial_skin_influences(x, y, z)))
        head_rings.append(ring)

    chin_pt = (
        (0.0, head_cy - head_ry, head_cz + 0.010),
        (0.5, 0.0),
        [(JOINT_INDEX_BY_NAME["Jaw"], 0.65), (JOINT_INDEX_BY_NAME["Head"], 0.35)],
    )
    crown_pt = (
        (0.0, head_cy + head_ry, head_cz),
        (0.5, 1.0),
        [(JOINT_INDEX_BY_NAME["Head"], 0.85), (JOINT_INDEX_BY_NAME["TopknotHair"], 0.15)],
    )
    # Note: with x=sin(theta), z=cos(theta), increasing theta sweeps clockwise around +Y,
    # so `flip_winding=True` yields outward-pointing normals!
    skin.add_loft_rings(
        head_rings,
        cap_bottom=True,
        cap_top=True,
        bottom_center=chin_pt,
        top_center=crown_pt,
        flip_winding=True,
    )

    # Neck column connecting Spine03 -> Neck01 -> Head
    neck_rings = []
    neck_levels = [
        (1.425, 0.056, 0.054, [(JOINT_INDEX_BY_NAME["Spine03"], 0.55), (JOINT_INDEX_BY_NAME["Neck01"], 0.45)]),
        (1.468, 0.051, 0.050, [(JOINT_INDEX_BY_NAME["Neck01"], 0.85), (JOINT_INDEX_BY_NAME["Spine03"], 0.15)]),
        (1.518, 0.049, 0.049, [(JOINT_INDEX_BY_NAME["Neck01"], 0.45), (JOINT_INDEX_BY_NAME["Head"], 0.55)]),
    ]
    for ny, rx, rz, ninf in neck_levels:
        ring = []
        v = (ny - 1.425) / 0.095
        for si in range(14):
            u = si / 14.0
            th = u * 2.0 * math.pi
            ring.append(((rx * math.sin(th), ny, 0.004 + rz * math.cos(th)), (u, v), ninf))
        neck_rings.append(ring)
    skin.add_loft_rings(neck_rings, flip_winding=True)

    # Hands (wrists/palms) + All 10 Articulated Fingers x 3 Phalanges (exercises all 30 finger joints!)
    for side, sign_x, wrist_name, hand_name in (
        ("L", 1.0, "WristTwistL", "HandL"),
        ("R", -1.0, "WristTwistR", "HandR"),
    ):
        w_pos = SONG_RIG_72_SCHEMA[JOINT_INDEX_BY_NAME[wrist_name]]["world_pos"]
        h_pos = SONG_RIG_72_SCHEMA[JOINT_INDEX_BY_NAME[hand_name]]["world_pos"]
        w_idx = JOINT_INDEX_BY_NAME[wrist_name]
        h_idx = JOINT_INDEX_BY_NAME[hand_name]
        # Exposed wrist into palm
        palm_end = (h_pos[0] + 0.032 * sign_x, h_pos[1] - 0.048, h_pos[2] + 0.002)
        _add_tube_segment(
            skin,
            w_pos,
            h_pos,
            0.030,
            0.034,
            10,
            [(w_idx, 0.70), (h_idx, 0.30)],
            [(h_idx, 0.80), (w_idx, 0.20)],
            cap_start=True,
            cap_end=False,
        )
        _add_tube_segment(
            skin,
            h_pos,
            palm_end,
            0.034,
            0.030,
            10,
            [(h_idx, 0.90), (w_idx, 0.10)],
            [(h_idx, 1.0)],
            cap_start=False,
            cap_end=True,
        )
        # 5 articulated fingers x 3 phalanges each
        for prefix, rad_base in (("Thumb", 0.0105), ("Index", 0.0085), ("Middle", 0.0088), ("Ring", 0.0082), ("Pinky", 0.0072)):
            j1 = JOINT_INDEX_BY_NAME[f"{prefix}01{side}"]
            j2 = JOINT_INDEX_BY_NAME[f"{prefix}02{side}"]
            j3 = JOINT_INDEX_BY_NAME[f"{prefix}03{side}"]
            p1 = SONG_RIG_72_SCHEMA[j1]["world_pos"]
            p2 = SONG_RIG_72_SCHEMA[j2]["world_pos"]
            p3 = SONG_RIG_72_SCHEMA[j3]["world_pos"]
            # Extrapolate distal fingertip past phalanx 3
            tip_dx, tip_dy, tip_dz = p3[0] - p2[0], p3[1] - p2[1], p3[2] - p2[2]
            p4 = (p3[0] + tip_dx * 0.85, p3[1] + tip_dy * 0.85, p3[2] + tip_dz * 0.85)
            _add_tube_segment(skin, p1, p2, rad_base, rad_base * 0.88, 6, [(j1, 0.80), (h_idx, 0.20)], [(j1, 0.40), (j2, 0.60)], cap_start=True, cap_end=False)
            _add_tube_segment(skin, p2, p3, rad_base * 0.88, rad_base * 0.76, 6, [(j2, 0.85), (j1, 0.15)], [(j2, 0.40), (j3, 0.60)], cap_start=False, cap_end=False)
            _add_tube_segment(skin, p3, p4, rad_base * 0.76, rad_base * 0.56, 6, [(j3, 0.85), (j2, 0.15)], [(j3, 1.0)], cap_start=False, cap_end=True)

    # ------------------------------------------------------------------
    # 2. SongOuterSilkRobePBR (Mat 1): Northern Song Robe, Wide Sleeves, Trousers
    # ------------------------------------------------------------------
    # Lofted torso + flared flowing Song robe skirt (y = 0.175 .. 1.430)
    robe_profile: list[tuple[float, float, float, float]] = [
        # (y, rx, rz, pleat_amp)
        (0.175, 0.235, 0.185, 0.012),  # Flowing hem above ankles
        (0.320, 0.218, 0.172, 0.010),
        (0.470, 0.202, 0.160, 0.008),
        (0.640, 0.186, 0.148, 0.006),
        (0.820, 0.172, 0.136, 0.004),
        (0.955, 0.156, 0.124, 0.002),  # Cinched Song waist under geidai sash
        (1.060, 0.164, 0.130, 0.002),
        (1.185, 0.184, 0.138, 0.002),  # Ribcage
        (1.315, 0.204, 0.136, 0.001),  # Broad chest / upper thorax
        (1.400, 0.182, 0.112, 0.000),  # Shoulder slope
        (1.432, 0.088, 0.078, 0.000),  # Collar neckline
    ]
    robe_segs = 28
    robe_rings = []
    for y, rx, rz, pleat in robe_profile:
        v = (y - 0.175) / (1.432 - 0.175)
        ring = []
        for si in range(robe_segs):
            u = si / float(robe_segs)
            th = u * 2.0 * math.pi
            sx, cz = math.sin(th), math.cos(th)
            wave = 1.0 + pleat * math.cos(th * 6.0)
            px = rx * sx * wave
            pz = rz * cz * wave
            # Anatomically appropriate multi-joint skin weights for robe torso & skirt
            inf: list[tuple[int, float]] = []
            if y >= 1.28:
                inf.append((JOINT_INDEX_BY_NAME["Spine03"], 0.65))
                if px > 0.04:
                    inf.append((JOINT_INDEX_BY_NAME["ClavicleL"], 0.35 * _smoothstep(0.04, 0.16, px)))
                elif px < -0.04:
                    inf.append((JOINT_INDEX_BY_NAME["ClavicleR"], 0.35 * _smoothstep(0.04, 0.16, -px)))
                if y >= 1.40:
                    inf.append((JOINT_INDEX_BY_NAME["Neck01"], 0.25))
            elif y >= 1.08:
                t_up = (y - 1.08) / 0.20
                inf.append((JOINT_INDEX_BY_NAME["Spine02"], 1.0 - 0.5 * t_up))
                inf.append((JOINT_INDEX_BY_NAME["Spine03"], 0.5 * t_up))
            elif y >= 0.90:
                t_up = (y - 0.90) / 0.18
                inf.append((JOINT_INDEX_BY_NAME["Pelvis"], 1.0 - 0.6 * t_up))
                inf.append((JOINT_INDEX_BY_NAME["Spine01"], 0.6 * t_up))
            else:
                # Lower skirt hem blends Pelvis, Thigh/Shin, and RobeHemFront/RobeHemBack secondary bones
                hem_t = _smoothstep(0.88, 0.22, y)
                inf.append((JOINT_INDEX_BY_NAME["Pelvis"], 0.35 * (1.0 - 0.5 * hem_t)))
                if px >= 0.0:
                    inf.append((JOINT_INDEX_BY_NAME["ThighL"], 0.35 * (1.0 - 0.4 * hem_t)))
                    inf.append((JOINT_INDEX_BY_NAME["ShinL"], 0.25 * hem_t))
                else:
                    inf.append((JOINT_INDEX_BY_NAME["ThighR"], 0.35 * (1.0 - 0.4 * hem_t)))
                    inf.append((JOINT_INDEX_BY_NAME["ShinR"], 0.25 * hem_t))
                if pz >= 0.0:
                    inf.append((JOINT_INDEX_BY_NAME["RobeHemFront"], 0.45 * hem_t))
                else:
                    inf.append((JOINT_INDEX_BY_NAME["RobeHemBack"], 0.45 * hem_t))
            ring.append(((px, y, pz), (u, v), inf))
        robe_rings.append(ring)

    outer_robe.add_loft_rings(
        robe_rings,
        cap_bottom=True,
        cap_top=True,
        bottom_center=((0.0, 0.175, 0.0), (0.5, 0.0), [(JOINT_INDEX_BY_NAME["Pelvis"], 0.5), (JOINT_INDEX_BY_NAME["RobeHemFront"], 0.25), (JOINT_INDEX_BY_NAME["RobeHemBack"], 0.25)]),
        top_center=((0.0, 1.432, 0.0), (0.5, 1.0), [(JOINT_INDEX_BY_NAME["Spine03"], 0.6), (JOINT_INDEX_BY_NAME["Neck01"], 0.4)]),
        flip_winding=True,
    )

    # Wide Northern Song Silk Sleeves (Clavicle -> UpperArm -> Forearm -> WristTwist + SleeveDrape)
    for side, sign_x in (("L", 1.0), ("R", -1.0)):
        j_clav = JOINT_INDEX_BY_NAME[f"Clavicle{side}"]
        j_ua = JOINT_INDEX_BY_NAME[f"UpperArm{side}"]
        j_fa = JOINT_INDEX_BY_NAME[f"Forearm{side}"]
        j_wt = JOINT_INDEX_BY_NAME[f"WristTwist{side}"]
        j_drape = JOINT_INDEX_BY_NAME[f"SleeveDrape{side}"]
        p_clav = SONG_RIG_72_SCHEMA[j_clav]["world_pos"]
        p_ua = SONG_RIG_72_SCHEMA[j_ua]["world_pos"]
        p_fa = SONG_RIG_72_SCHEMA[j_fa]["world_pos"]
        p_wt = SONG_RIG_72_SCHEMA[j_wt]["world_pos"]
        # Upper sleeve shoulder-to-elbow
        _add_tube_segment(
            outer_robe,
            (p_clav[0] + 0.08 * sign_x, p_clav[1] - 0.015, p_clav[2]),
            p_fa,
            0.072,
            0.068,
            12,
            [(j_ua, 0.70), (j_clav, 0.30)],
            [(j_fa, 0.60), (j_ua, 0.40)],
            cap_start=True,
            cap_end=False,
        )
        # Wide Song sleeve forearm-to-cuff with downward silk drape
        _add_tube_segment(
            outer_robe,
            p_fa,
            p_wt,
            0.068,
            0.062,
            12,
            [(j_fa, 0.75), (j_drape, 0.25)],
            [(j_wt, 0.60), (j_fa, 0.25), (j_drape, 0.15)],
            cap_start=False,
            cap_end=True,
        )
        # Hanging Song silk sleeve drape pouch under forearm (weighted strongly to SleeveDrapeL/R)
        p_drape_top = (p_fa[0] + 0.03 * sign_x, p_fa[1] - 0.02, p_fa[2] - 0.005)
        p_drape_bot = SONG_RIG_72_SCHEMA[j_drape]["world_pos"]
        _add_tube_segment(
            outer_robe,
            p_drape_top,
            p_drape_bot,
            0.052,
            0.038,
            10,
            [(j_fa, 0.45), (j_drape, 0.55)],
            [(j_drape, 0.85), (j_fa, 0.15)],
            cap_start=True,
            cap_end=True,
        )

    # Lower trouser calves bridging robe hem into footwear ankles (ensures clean ankle transitions)
    for side in ("L", "R"):
        j_thigh = JOINT_INDEX_BY_NAME[f"Thigh{side}"]
        j_shin = JOINT_INDEX_BY_NAME[f"Shin{side}"]
        j_ankle = JOINT_INDEX_BY_NAME[f"Ankle{side}"]
        p_shin = SONG_RIG_72_SCHEMA[j_shin]["world_pos"]
        p_ankle = SONG_RIG_72_SCHEMA[j_ankle]["world_pos"]
        _add_tube_segment(
            outer_robe,
            (p_shin[0], 0.280, p_shin[2]),
            (p_ankle[0], 0.068, p_ankle[2]),
            0.064,
            0.048,
            10,
            [(j_shin, 0.85), (j_thigh, 0.15)],
            [(j_ankle, 0.65), (j_shin, 0.35)],
            cap_start=True,
            cap_end=True,
        )

    # ------------------------------------------------------------------
    # 3. SongInnerCollarSashPBR (Mat 2): Crossed Jiaoling Collar, Geidai Waist Sash & SashTail
    # ------------------------------------------------------------------
    # Crossed Jiaoling collar ring (y = 1.320 .. 1.448)
    collar_rings = []
    for cy, rx, rz, cinf in (
        (1.335, 0.140, 0.132, [(JOINT_INDEX_BY_NAME["Spine03"], 0.85), (JOINT_INDEX_BY_NAME["Neck01"], 0.15)]),
        (1.395, 0.120, 0.118, [(JOINT_INDEX_BY_NAME["Spine03"], 0.55), (JOINT_INDEX_BY_NAME["Neck01"], 0.45)]),
        (1.448, 0.072, 0.068, [(JOINT_INDEX_BY_NAME["Neck01"], 0.75), (JOINT_INDEX_BY_NAME["Spine03"], 0.25)]),
    ):
        ring = []
        v = (cy - 1.335) / (1.448 - 1.335)
        for si in range(20):
            u = si / 20.0
            th = u * 2.0 * math.pi
            # V-dip in anterior front for authentic Song jiaoling lapel
            dip = 0.045 * max(0.0, math.cos(th)) ** 2 * (1.0 - v)
            ring.append(((rx * math.sin(th), cy - dip, rz * math.cos(th)), (u, v), cinf))
        collar_rings.append(ring)
    collar_sash.add_loft_rings(collar_rings, flip_winding=True)

    # Waist Geidai Sash Belt (y = 0.925 .. 1.005)
    sash_rings = []
    for sy, rx, rz, sinf in (
        (0.925, 0.168, 0.136, [(JOINT_INDEX_BY_NAME["Pelvis"], 0.75), (JOINT_INDEX_BY_NAME["Spine01"], 0.25)]),
        (0.965, 0.172, 0.140, [(JOINT_INDEX_BY_NAME["Pelvis"], 0.50), (JOINT_INDEX_BY_NAME["Spine01"], 0.50)]),
        (1.005, 0.167, 0.135, [(JOINT_INDEX_BY_NAME["Spine01"], 0.75), (JOINT_INDEX_BY_NAME["Pelvis"], 0.25)]),
    ):
        ring = []
        v = (sy - 0.925) / 0.080
        for si in range(24):
            u = si / 24.0
            th = u * 2.0 * math.pi
            ring.append(((rx * math.sin(th), sy, rz * math.cos(th)), (u, v), sinf))
        sash_rings.append(ring)
    collar_sash.add_loft_rings(sash_rings, flip_winding=True)

    # Hanging Gongtao Silk Sash Ribbon Tail (weighted to Pelvis + SashTail)
    j_pelvis = JOINT_INDEX_BY_NAME["Pelvis"]
    j_sash = JOINT_INDEX_BY_NAME["SashTail"]
    _add_tube_segment(
        collar_sash,
        (0.036, 0.935, 0.138),
        (0.044, 0.560, 0.156),
        0.022,
        0.018,
        8,
        [(j_pelvis, 0.65), (j_sash, 0.35)],
        [(j_sash, 0.90), (j_pelvis, 0.10)],
        cap_start=True,
        cap_end=True,
    )

    # ------------------------------------------------------------------
    # 4. SongFootwearLeatherPBR (Mat 3): Grounded Song Cloud-Toe Boots (`min_y == 0.0000 m`)
    # ------------------------------------------------------------------
    for side, sign_x in (("L", 1.0), ("R", -1.0)):
        cx = 0.0980 * sign_x
        j_ankle = JOINT_INDEX_BY_NAME[f"Ankle{side}"]
        j_ball = JOINT_INDEX_BY_NAME[f"FootBall{side}"]
        j_toe = JOINT_INDEX_BY_NAME[f"ToeTip{side}"]

        # Sculpted boot shell from exact y = 0.0000 sole plate up to y = 0.092 ankle cuff
        boot_levels: list[tuple[float, float, float, float]] = [
            # (y, half_width_x, z_heel, z_toe)
            (0.0000, 0.044, -0.056, 0.172),  # Exact grounded sole plane y == 0.0000 m!
            (0.0180, 0.046, -0.058, 0.178),  # Sole welt / upturned Song cloud-toe rim
            (0.0460, 0.044, -0.054, 0.150),  # Instep / vamp
            (0.0720, 0.042, -0.050, 0.062),  # Ankle transition
            (0.0920, 0.044, -0.048, 0.038),  # Boot collar cuff
        ]
        foot_segs = 16
        foot_rings = []
        for fy, hwx, z_heel, z_toe in boot_levels:
            v = fy / 0.0920
            z_mid = 0.5 * (z_heel + z_toe)
            hz = 0.5 * (z_toe - z_heel)
            ring = []
            for si in range(foot_segs):
                u = si / float(foot_segs)
                th = u * 2.0 * math.pi
                px = cx + hwx * math.sin(th)
                pz = z_mid + hz * math.cos(th)
                # Skin foot along heel->ball->toe
                if pz < 0.045:
                    finf = [(j_ankle, 0.85), (j_ball, 0.15)]
                elif pz < 0.125:
                    t = (pz - 0.045) / 0.080
                    finf = [(j_ankle, 0.50 * (1.0 - t)), (j_ball, 0.50 + 0.35 * t), (j_toe, 0.15 * t)]
                else:
                    t = _clamp((pz - 0.125) / 0.055, 0.0, 1.0)
                    finf = [(j_ball, 0.55 * (1.0 - t)), (j_toe, 0.45 + 0.55 * t)]
                ring.append(((px, fy, pz), (u, v), finf))
            foot_rings.append(ring)

        footwear.add_loft_rings(
            foot_rings,
            cap_bottom=True,
            cap_top=True,
            bottom_center=((cx, 0.0000, 0.058), (0.5, 0.0), [(j_ankle, 0.45), (j_ball, 0.45), (j_toe, 0.10)]),
            top_center=((cx, 0.0920, -0.005), (0.5, 1.0), [(j_ankle, 1.0)]),
            flip_winding=True,
        )

    # ------------------------------------------------------------------
    # 5. SongHairCoiffurePBR (Mat 4): Song Hair Cap & Topknot Crown (`max_y == 1.7200 m`)
    # ------------------------------------------------------------------
    j_head = JOINT_INDEX_BY_NAME["Head"]
    j_topknot = JOINT_INDEX_BY_NAME["TopknotHair"]
    # Hair cap hugging upper cranium (y = 1.622 .. 1.718)
    cap_rings = []
    cap_levels = [
        (1.624, 0.086, 0.098, 0.001),
        (1.658, 0.084, 0.095, 0.003),
        (1.688, 0.070, 0.079, 0.005),
        (1.708, 0.044, 0.048, 0.006),
    ]
    for cy, rx, rz, cz_off in cap_levels:
        ring = []
        v = (cy - 1.624) / (1.716 - 1.624)
        for si in range(20):
            u = si / 20.0
            th = u * 2.0 * math.pi
            px = rx * math.sin(th)
            pz = cz_off + rz * math.cos(th)
            # Keep forehead clear at lower front rim
            y_adj = cy + (0.018 * max(0.0, math.cos(th)) ** 2 if cy < 1.66 else 0.0)
            ring.append(((px, y_adj, pz), (u, v), [(j_head, 0.85), (j_topknot, 0.15)]))
        cap_rings.append(ring)
    hair.add_loft_rings(
        cap_rings,
        cap_bottom=False,
        cap_top=True,
        top_center=((0.0, 1.7160, 0.006), (0.5, 1.0), [(j_head, 0.50), (j_topknot, 0.50)]),
        flip_winding=True,
    )

    # Compact Northern Song Topknot Bun reaching EXACT AR7 1.7200 m apex!
    bun_rings = []
    bun_levels = [
        (1.6960, 0.026, 0.026),
        (1.7060, 0.032, 0.032),
        (1.7145, 0.024, 0.024),
        (1.7185, 0.012, 0.012),
    ]
    for by, rx, rz in bun_levels:
        ring = []
        v = (by - 1.6960) / (AR7_TARGET_STATURE_M - 1.6960)
        for si in range(14):
            u = si / 14.0
            th = u * 2.0 * math.pi
            ring.append(((rx * math.sin(th), by, 0.006 + rz * math.cos(th)), (u, v), [(j_topknot, 0.75), (j_head, 0.25)]))
        bun_rings.append(ring)
    hair.add_loft_rings(
        bun_rings,
        cap_bottom=True,
        cap_top=True,
        bottom_center=((0.0, 1.6960, 0.006), (0.5, 0.0), [(j_head, 0.65), (j_topknot, 0.35)]),
        top_center=((0.0, AR7_TARGET_STATURE_M, 0.006), (0.5, 1.0), [(j_topknot, 0.90), (j_head, 0.10)]),
        flip_winding=True,
    )

    return [skin, outer_robe, collar_sash, footwear, hair]


# ---------------------------------------------------------------------------
# 8 Real Vertex Morph Targets (Somatotype + Age + FACS)
# ---------------------------------------------------------------------------


def compute_morph_target_deltas(
    prim_name: str,
    positions: list[tuple[float, float, float]],
) -> dict[str, list[tuple[float, float, float]]]:
    """Compute all 8 real finite vertex POSITION deltas for a primitive."""
    is_skin = prim_name == "SongSkin"
    jaw_pivot_y, jaw_pivot_z = 1.560, 0.028
    jaw_angle = math.radians(14.0)
    ca_jaw, sa_jaw = math.cos(jaw_angle), math.sin(jaw_angle)

    deltas: dict[str, list[tuple[float, float, float]]] = {name: [] for name in REQUIRED_MORPH_TARGET_NAMES}
    for x, y, z in positions:
        # 1. stature_tall: Progressive vertical stretch above pinned ground sole (`y <= 0.015` -> 0)
        h_mask = _smoothstep(0.015, 0.120, y)
        d_tall = (0.0, 0.120 * (y / AR7_TARGET_STATURE_M) * h_mask, 0.0)
        deltas["stature_tall"].append(d_tall)

        # 2. shoulder_broad: Outward shoulder/upper-chest/sleeve breadth around y=1.38 m
        sh_g = math.exp(-((y - 1.380) / 0.180) ** 2)
        if abs(x) > 0.010:
            dx_sh = math.copysign(0.048 * _smoothstep(0.010, 0.140, abs(x)), x) * sh_g
        else:
            dx_sh = 0.0
        dz_sh = 0.012 * _clamp(z / 0.130, -1.0, 1.0) * sh_g
        deltas["shoulder_broad"].append((dx_sh, 0.0, dz_sh))

        # 3. waist_full: Radial torso/waist/sash expansion peaking around y=0.98 m
        w_g = math.exp(-((y - 0.980) / 0.240) ** 2)
        r_xz = math.sqrt(x * x + z * z)
        if r_xz > 0.015 and abs(x) < 0.260:
            # Keep arms outside torso clear of waist inflation
            arm_cut = 1.0 - _smoothstep(0.210, 0.260, abs(x))
            rad_scale = 0.044 * w_g * arm_cut
            d_waist = ((x / r_xz) * rad_scale, 0.0, (z / r_xz) * rad_scale)
        else:
            d_waist = (0.0, 0.0, 0.0)
        deltas["waist_full"].append(d_waist)

        # 4. age_stoop: Thoracic kyphosis forward lean (+Z) and elder height compression (-Y)
        if y > 0.920:
            st = _smoothstep(0.920, 1.660, y)
            d_stoop = (0.0, -0.032 * st, 0.056 * st)
        else:
            d_stoop = (0.0, 0.0, 0.0)
        deltas["age_stoop"].append(d_stoop)

        # 5-8. Craniofacial FACS targets (localized strictly onto facial vertices of SongSkin)
        if is_skin and z > 0.015 and 1.500 <= y <= 1.675:
            # 5. facs_smile: Zygomatic lip-corner lift + cheek puff
            if z > 0.045 and 1.545 <= y <= 1.615:
                corner_l = math.exp(-(((abs(x) - 0.028) / 0.020) ** 2 + ((y - 1.568) / 0.018) ** 2))
                cheek_l = math.exp(-(((abs(x) - 0.042) / 0.022) ** 2 + ((y - 1.592) / 0.018) ** 2))
                w_sm = _smoothstep(0.045, 0.072, z)
                dx_sm = (math.copysign(0.007 * corner_l, x) if abs(x) > 0.004 else 0.0) * w_sm
                dy_sm = (0.009 * corner_l + 0.004 * cheek_l) * w_sm
                dz_sm = (0.005 * cheek_l - 0.002 * corner_l) * w_sm
                deltas["facs_smile"].append((dx_sm, dy_sm, dz_sm))
            else:
                deltas["facs_smile"].append((0.0, 0.0, 0.0))

            # 6. facs_brow_furrow: Corrugator supercilii inward & downward brow knit
            if z > 0.050 and 1.622 <= y <= 1.670:
                brow_g = math.exp(-(((abs(x) - 0.024) / 0.024) ** 2 + ((y - 1.644) / 0.014) ** 2))
                w_bf = _smoothstep(0.050, 0.075, z) * brow_g
                dx_bf = (-math.copysign(0.005, x) if abs(x) > 0.004 else 0.0) * w_bf
                dy_bf = -0.008 * w_bf
                dz_bf = 0.004 * w_bf
                deltas["facs_brow_furrow"].append((dx_bf, dy_bf, dz_bf))
            else:
                deltas["facs_brow_furrow"].append((0.0, 0.0, 0.0))

            # 7. facs_blink: Upper eyelid closure across both left and right eye sockets
            if z > 0.055 and 1.606 <= y <= 1.642:
                lid_g = math.exp(-(((abs(x) - 0.032) / 0.016) ** 2 + ((y - 1.626) / 0.011) ** 2))
                w_bl = _smoothstep(0.055, 0.075, z) * lid_g
                deltas["facs_blink"].append((0.0, -0.011 * w_bl, 0.0025 * w_bl))
            else:
                deltas["facs_blink"].append((0.0, 0.0, 0.0))

            # 8. facs_jaw_open: Mandibular rotational drop around Jaw joint pivot
            if y <= 1.578:
                jaw_mask = _smoothstep(1.578, 1.542, y) * _smoothstep(0.015, 0.050, z)
                ry_local = y - jaw_pivot_y
                rz_local = z - jaw_pivot_z
                # Rotate downward (+X rotation moves +Z downward to -Y)
                rot_y = ry_local * ca_jaw - rz_local * sa_jaw
                rot_z = ry_local * sa_jaw + rz_local * ca_jaw
                dy_j = (rot_y - ry_local) * jaw_mask
                dz_j = (rot_z - rz_local) * jaw_mask
                deltas["facs_jaw_open"].append((0.0, dy_j, dz_j))
            else:
                deltas["facs_jaw_open"].append((0.0, 0.0, 0.0))
        else:
            deltas["facs_smile"].append((0.0, 0.0, 0.0))
            deltas["facs_brow_furrow"].append((0.0, 0.0, 0.0))
            deltas["facs_blink"].append((0.0, 0.0, 0.0))
            deltas["facs_jaw_open"].append((0.0, 0.0, 0.0))

    return deltas


# ---------------------------------------------------------------------------
# glTF 2.0 Binary (.glb) Writer (Pure Stdlib)
# ---------------------------------------------------------------------------


class GlbBufferWriter:
    """Packs 4-byte aligned binary bufferViews and glTF 2.0 accessors."""

    def __init__(self) -> None:
        self.blob = bytearray()
        self.buffer_views: list[dict[str, Any]] = []
        self.accessors: list[dict[str, Any]] = []

    def _align4(self) -> None:
        rem = len(self.blob) % 4
        if rem:
            self.blob.extend(b"\x00" * (4 - rem))

    def append_buffer_view(self, raw_bytes: bytes) -> int:
        """Append raw binary bytes (such as embedded PNG image payloads) as a 4-byte-aligned bufferView."""
        self._align4()
        byte_offset = len(self.blob)
        self.blob.extend(raw_bytes)
        bv_idx = len(self.buffer_views)
        self.buffer_views.append(
            {
                "buffer": 0,
                "byteOffset": byte_offset,
                "byteLength": len(raw_bytes),
            }
        )
        return bv_idx

    def append_accessor(
        self,
        raw_bytes: bytes,
        *,
        component_type: int,
        acc_type: str,
        count: int,
        target: int | None = None,
        min_vals: list[float] | None = None,
        max_vals: list[float] | None = None,
        name: str | None = None,
    ) -> int:
        self._align4()
        byte_offset = len(self.blob)
        self.blob.extend(raw_bytes)
        bv: dict[str, Any] = {
            "buffer": 0,
            "byteOffset": byte_offset,
            "byteLength": len(raw_bytes),
        }
        if target is not None:
            bv["target"] = target
        bv_idx = len(self.buffer_views)
        self.buffer_views.append(bv)

        acc: dict[str, Any] = {
            "bufferView": bv_idx,
            "byteOffset": 0,
            "componentType": component_type,
            "count": count,
            "type": acc_type,
        }
        if min_vals is not None:
            acc["min"] = min_vals
        if max_vals is not None:
            acc["max"] = max_vals
        if name is not None:
            acc["name"] = name
        acc_idx = len(self.accessors)
        self.accessors.append(acc)
        return acc_idx


def _vec3_min_max(vecs: list[tuple[float, float, float]]) -> tuple[list[float], list[float]]:
    xs = [v[0] for v in vecs]
    ys = [v[1] for v in vecs]
    zs = [v[2] for v in vecs]
    return [min(xs), min(ys), min(zs)], [max(xs), max(ys), max(zs)]


# ---------------------------------------------------------------------------
# Pure-Stdlib Deterministic PoT PNG & Northern Song Citizen PBR Texture Baker
# ---------------------------------------------------------------------------

PBR_TEX_SIZE = 256


def _encode_png_rgb(width: int, height: int, rgb_rows: list[bytes]) -> bytes:
    """Pure-stdlib deterministic 8-bit RGB PNG encoder (bit-exact across OS/Python versions)."""
    def chunk(tag: bytes, payload: bytes) -> bytes:
        crc = zlib.crc32(tag + payload) & 0xFFFFFFFF
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)

    raw = b"".join(b"\x00" + row for row in rgb_rows)
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    idat = zlib.compress(raw, level=6)
    return (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", idat)
        + chunk(b"IEND", b"")
    )


def _hash2d_tile(ix: int, iy: int, period: int, seed: int) -> float:
    x = ix % period
    y = iy % period
    h = (x * 374761393 + y * 668265263 + seed * 1442695041) & 0xFFFFFFFF
    h = ((h ^ (h >> 13)) * 1274126177) & 0xFFFFFFFF
    h = (h ^ (h >> 16)) & 0xFFFFFFFF
    return (h & 0xFFFFFF) / 16777216.0


def _vnoise_tile(u: float, v: float, period: int, seed: int) -> float:
    fx = u * period
    fy = v * period
    ix = int(math.floor(fx))
    iy = int(math.floor(fy))
    tx = fx - ix
    ty = fy - iy
    sx = tx * tx * (3.0 - 2.0 * tx)
    sy = ty * ty * (3.0 - 2.0 * ty)
    c00 = _hash2d_tile(ix, iy, period, seed)
    c10 = _hash2d_tile(ix + 1, iy, period, seed)
    c01 = _hash2d_tile(ix, iy + 1, period, seed)
    c11 = _hash2d_tile(ix + 1, iy + 1, period, seed)
    top = c00 + (c10 - c00) * sx
    bot = c01 + (c11 - c01) * sx
    return top + (bot - top) * sy


def _fbm_tile(u: float, v: float, base_period: int, seed: int) -> float:
    n0 = _vnoise_tile(u, v, base_period, seed)
    n1 = _vnoise_tile(u, v, base_period * 2, seed + 17)
    n2 = _vnoise_tile(u, v, base_period * 4, seed + 43)
    return n0 * 0.56 + n1 * 0.30 + n2 * 0.14


def _build_sobel_normal_png(heights: list[float], size: int, strength: float) -> bytes:
    """Convert seamless tileable heightfield into OpenGL (+Y up) tangent-space RGB normal PNG."""
    rows: list[bytes] = []
    for y in range(size):
        ym = (y - 1) % size
        yp = (y + 1) % size
        row = bytearray(size * 3)
        for x in range(size):
            xm = (x - 1) % size
            xp = (x + 1) % size
            tl = heights[ym * size + xm]
            t = heights[ym * size + x]
            tr = heights[ym * size + xp]
            l_ = heights[y * size + xm]
            r_ = heights[y * size + xp]
            bl = heights[yp * size + xm]
            b = heights[yp * size + x]
            br = heights[yp * size + xp]
            dx = (tr + 2.0 * r_ + br) - (tl + 2.0 * l_ + bl)
            dy = (bl + 2.0 * b + br) - (tl + 2.0 * t + tr)
            gx = _clamp(-dx * strength, -2.4, 2.4)
            gy = _clamp(dy * strength, -2.4, 2.4)
            inv = 1.0 / math.sqrt(gx * gx + gy * gy + 1.0)
            nx, ny, nz = gx * inv, gy * inv, inv
            o = x * 3
            row[o] = int(_clamp((nx * 0.5 + 0.5) * 255.0 + 0.5, 0.0, 255.0))
            row[o + 1] = int(_clamp((ny * 0.5 + 0.5) * 255.0 + 0.5, 0.0, 255.0))
            row[o + 2] = int(_clamp((nz * 0.5 + 0.5) * 255.0 + 0.5, 0.0, 255.0))
        rows.append(bytes(row))
    return _encode_png_rgb(size, size, rows)


def _synthesize_song_citizen_pbr_set(kind: str, seed: int) -> tuple[bytes, bytes, bytes]:
    """Synthesize PoT 256x256 (albedo_png, normal_png, orm_png) with neutral high-key albedo
    modulation so runtime `ResidentDNA` pigment tinting stays vibrant and faithful."""
    size = PBR_TEX_SIZE
    inv = 1.0 / float(size)
    tau = 2.0 * math.pi
    alb_rows: list[bytes] = []
    orm_rows: list[bytes] = []
    heights: list[float] = [0.5] * (size * size)

    normal_strength = {
        "skin": 1.15,
        "silk_robe": 1.85,
        "silk_sash": 2.10,
        "leather": 2.35,
        "hair": 2.05,
    }[kind]

    for y in range(size):
        v = (y + 0.5) * inv
        alb_row = bytearray(size * 3)
        orm_row = bytearray(size * 3)
        for x in range(size):
            u = (x + 0.5) * inv
            nc = _fbm_tile(u, v, 8, seed)
            nf = _vnoise_tile(u, v, 32, seed + 91)

            if kind == "skin":
                pore = _vnoise_tile(u, v, 64, seed + 131)
                h = 0.50 + (nc - 0.5) * 0.20 + (nf - 0.5) * 0.14 + (pore - 0.5) * 0.12
                warm = (nc - 0.5) * 0.045
                val = 0.935 + (nf - 0.5) * 0.055 + (pore - 0.5) * 0.030
                cr, cg, cb = val + warm * 0.8, val + warm * 0.15, val - warm * 0.55
                ao = 0.91 + 0.09 * _clamp(h, 0.0, 1.0)
                rgh = 0.90 + (0.5 - pore) * 0.12 + (0.5 - nc) * 0.06
                met = 0.0
            elif kind == "silk_robe":
                # Authentic Northern Song diagonal silk twill + subtle damask cloud medallion (`暗花团云`)
                twill = 0.5 + 0.5 * math.sin((u * 48.0 + v * 48.0) * tau)
                weft = 0.5 + 0.5 * math.sin(v * 64.0 * tau)
                warp = 0.5 + 0.5 * math.sin(u * 64.0 * tau)
                weave = twill * 0.42 + weft * 0.30 + warp * 0.28
                # Seamless 4x4 Song cloud-scroll damask motif
                du = (u * 4.0) % 1.0 - 0.5
                dv = (v * 4.0) % 1.0 - 0.5
                rad = math.sqrt(du * du + dv * dv)
                ang = math.atan2(dv, du)
                ring = math.exp(-((rad - 0.26 - 0.045 * math.cos(ang * 4.0)) / 0.075) ** 2)
                core = math.exp(-((rad / 0.12) ** 2))
                damask = _clamp(ring * 0.85 + core * 0.55, 0.0, 1.0)
                drape = 0.5 + 0.5 * math.sin((u * 6.0 + nc * 0.35) * tau)
                h = 0.42 + weave * 0.24 + damask * 0.20 + (drape - 0.5) * 0.14
                val = 0.875 + weave * 0.065 + damask * 0.055 + (nc - 0.5) * 0.045
                cr, cg, cb = val * 1.005, val, val * 0.992
                ao = 0.82 + 0.12 * weave + 0.06 * damask
                rgh = 0.96 - damask * 0.14 + (0.5 - weave) * 0.08
                met = 0.78 + damask * 0.22
            elif kind == "silk_sash":
                # Crisp ribbed Song brocade trim & geometric fret border
                rib = 0.5 + 0.5 * math.sin(v * 56.0 * tau)
                warp = 0.5 + 0.5 * math.sin(u * 72.0 * tau)
                fret_u = abs(((u * 8.0) % 1.0) - 0.5)
                fret_v = abs(((v * 8.0) % 1.0) - 0.5)
                fret = 1.0 if (0.18 < max(fret_u, fret_v) < 0.28) else 0.0
                h = 0.38 + rib * 0.26 + warp * 0.14 + fret * 0.22
                val = 0.855 + rib * 0.065 + fret * 0.085 + (nc - 0.5) * 0.04
                cr, cg, cb = val * 1.015, val * 0.995, val * 0.965
                ao = 0.80 + 0.14 * rib + 0.06 * fret
                rgh = 0.95 - fret * 0.16 + (0.5 - rib) * 0.08
                met = 0.74 + fret * 0.26
            elif kind == "leather":
                # Pebbled full-grain Song boot leather + stitched welt ridge
                pebble = _vnoise_tile(u, v, 24, seed + 29)
                grain = _vnoise_tile(u, v, 48, seed + 67)
                welt = math.exp(-(((v - 0.18) / 0.025) ** 2))
                stitch = welt * (0.5 + 0.5 * math.sin(u * 40.0 * tau))
                h = 0.36 + pebble * 0.32 + grain * 0.14 + stitch * 0.22
                val = 0.82 + pebble * 0.10 + (nc - 0.5) * 0.09 + stitch * 0.06
                cr, cg, cb = val * 1.02, val * 0.99, val * 0.95
                ao = 0.78 + 0.18 * pebble + 0.04 * nc
                rgh = 0.94 - pebble * 0.12 - stitch * 0.08
                met = 0.85 + 0.15 * pebble
            else:
                # Combed obsidian Song hair strands along V with specular sheen bands
                strand_a = 0.5 + 0.5 * math.sin((u * 80.0 + (nc - 0.5) * 2.2) * tau)
                strand_b = 0.5 + 0.5 * math.sin((u * 140.0 + (nf - 0.5) * 1.4) * tau)
                sheen_band = math.exp(-(((v - 0.55) / 0.18) ** 2))
                h = 0.35 + strand_a * 0.38 + strand_b * 0.18 + (nc - 0.5) * 0.12
                val = 0.80 + strand_a * 0.11 + strand_b * 0.04 + sheen_band * 0.06
                cr, cg, cb = val * 0.97, val * 0.985, val * 1.03
                ao = 0.72 + 0.22 * strand_a + 0.06 * strand_b
                rgh = 0.96 - sheen_band * 0.16 - strand_a * 0.08
                met = 0.85 + sheen_band * 0.15

            heights[y * size + x] = _clamp(h, 0.0, 1.0)
            o = x * 3
            alb_row[o] = int(_clamp(cr * 255.0 + 0.5, 0.0, 255.0))
            alb_row[o + 1] = int(_clamp(cg * 255.0 + 0.5, 0.0, 255.0))
            alb_row[o + 2] = int(_clamp(cb * 255.0 + 0.5, 0.0, 255.0))

            orm_row[o] = int(_clamp(ao * 255.0 + 0.5, 0.0, 255.0))
            orm_row[o + 1] = int(_clamp(rgh * 255.0 + 0.5, 0.0, 255.0))
            orm_row[o + 2] = int(_clamp(met * 255.0 + 0.5, 0.0, 255.0))
        alb_rows.append(bytes(alb_row))
        orm_rows.append(bytes(orm_row))

    albedo_png = _encode_png_rgb(size, size, alb_rows)
    normal_png = _build_sobel_normal_png(heights, size, normal_strength)
    orm_png = _encode_png_rgb(size, size, orm_rows)
    return albedo_png, normal_png, orm_png


def pack_glb_bytes(doc: dict[str, Any], bin_blob: bytes) -> bytes:
    """Serialize a glTF 2.0 JSON dict + binary buffer into a spec-compliant 4-byte-aligned .glb."""
    bin_padded = bytearray(bin_blob)
    if len(bin_padded) % 4:
        bin_padded.extend(b"\x00" * (4 - (len(bin_padded) % 4)))

    # Ensure buffers[0].byteLength matches exact binary chunk payload length
    doc_out = copy.deepcopy(doc)
    if doc_out.get("buffers"):
        doc_out["buffers"][0]["byteLength"] = len(bin_padded)

    json_bytes = bytearray(json.dumps(doc_out, separators=(",", ":"), ensure_ascii=True).encode("utf-8"))
    if len(json_bytes) % 4:
        json_bytes.extend(b" " * (4 - (len(json_bytes) % 4)))

    total_len = 12 + 8 + len(json_bytes) + 8 + len(bin_padded)
    header = struct.pack("<III", 0x46546C67, 2, total_len)
    c0_hdr = struct.pack("<II", len(json_bytes), 0x4E4F534A)
    c1_hdr = struct.pack("<II", len(bin_padded), 0x004E4942)
    return bytes(header + c0_hdr + json_bytes + c1_hdr + bin_padded)


def generate_chargen_v2_rig_glb(out_path: Path = DEFAULT_GLB_PATH) -> Path:
    """Generate the CC0-procedural 72-joint, 8-morph-target Song citizen base rig GLB."""
    primitives_built = build_song_citizen_primitives()
    writer = GlbBufferWriter()

    # 1. Build 72 joint nodes (indices 0..71) + inverseBindMatrices (column-major MAT4)
    children_map: dict[int, list[int]] = {i: [] for i in range(EXPECTED_JOINT_COUNT)}
    for j in SONG_RIG_72_SCHEMA:
        p = j["parent"]
        if p >= 0:
            children_map[p].append(j["index"])

    nodes: list[dict[str, Any]] = []
    ibm_floats: list[float] = []
    for j in SONG_RIG_72_SCHEMA:
        idx = j["index"]
        p = j["parent"]
        wx, wy, wz = j["world_pos"]
        if p >= 0:
            px, py, pz = SONG_RIG_72_SCHEMA[p]["world_pos"]
            tx, ty, tz = wx - px, wy - py, wz - pz
        else:
            tx, ty, tz = wx, wy, wz
        node: dict[str, Any] = {
            "name": j["name"],
            "translation": [round(tx, 6), round(ty, 6), round(tz, 6)],
            "rotation": [0.0, 0.0, 0.0, 1.0],
            "scale": [1.0, 1.0, 1.0],
            "extras": {"song_joint_group": j["group"], "song_joint_index": idx},
        }
        if children_map[idx]:
            node["children"] = children_map[idx]
        nodes.append(node)
        # Column-major MAT4 inverse bind matrix = T(-world_pos)
        ibm_floats.extend(
            [
                1.0, 0.0, 0.0, 0.0,
                0.0, 1.0, 0.0, 0.0,
                0.0, 0.0, 1.0, 0.0,
                -wx, -wy, -wz, 1.0,
            ]
        )

    ibm_bytes = struct.pack(f"<{len(ibm_floats)}f", *ibm_floats)
    ibm_accessor = writer.append_accessor(
        ibm_bytes,
        component_type=5126,  # FLOAT
        acc_type="MAT4",
        count=EXPECTED_JOINT_COUNT,
        name="SongCitizen72J_InverseBindMatrices",
    )

    # Skinned mesh node (node index 72)
    mesh_node_idx = len(nodes)
    nodes.append(
        {
            "name": "SongCitizen72JMesh",
            "mesh": 0,
            "skin": 0,
        }
    )

    # 2. Pack all 5 PBR primitives + 8 morph targets per primitive
    gltf_primitives: list[dict[str, Any]] = []
    for pb in primitives_built:
        vcount = len(pb.positions)
        normals = pb.compute_smooth_normals()
        assert len(normals) == vcount
        assert len(pb.indices) % 3 == 0

        pos_flat = [c for v in pb.positions for c in v]
        pos_min, pos_max = _vec3_min_max(pb.positions)
        pos_acc = writer.append_accessor(
            struct.pack(f"<{len(pos_flat)}f", *pos_flat),
            component_type=5126,
            acc_type="VEC3",
            count=vcount,
            target=34962,
            min_vals=pos_min,
            max_vals=pos_max,
            name=f"{pb.name}_POSITION",
        )

        nrm_flat = [c for v in normals for c in v]
        nrm_acc = writer.append_accessor(
            struct.pack(f"<{len(nrm_flat)}f", *nrm_flat),
            component_type=5126,
            acc_type="VEC3",
            count=vcount,
            target=34962,
            name=f"{pb.name}_NORMAL",
        )

        tangents = pb.compute_smooth_tangents(normals)
        tan_flat = [c for v in tangents for c in v]
        tan_acc = writer.append_accessor(
            struct.pack(f"<{len(tan_flat)}f", *tan_flat),
            component_type=5126,
            acc_type="VEC4",
            count=vcount,
            target=34962,
            name=f"{pb.name}_TANGENT",
        )

        uv_flat = [c for v in pb.uvs for c in v]
        uv_acc = writer.append_accessor(
            struct.pack(f"<{len(uv_flat)}f", *uv_flat),
            component_type=5126,
            acc_type="VEC2",
            count=vcount,
            target=34962,
            name=f"{pb.name}_TEXCOORD_0",
        )

        jnt_flat = [c for v in pb.joints for c in v]
        jnt_acc = writer.append_accessor(
            struct.pack(f"<{len(jnt_flat)}H", *jnt_flat),
            component_type=5123,  # UNSIGNED_SHORT (u16)
            acc_type="VEC4",
            count=vcount,
            target=34962,
            name=f"{pb.name}_JOINTS_0",
        )

        wgt_flat = [c for v in pb.weights for c in v]
        wgt_acc = writer.append_accessor(
            struct.pack(f"<{len(wgt_flat)}f", *wgt_flat),
            component_type=5126,  # FLOAT
            acc_type="VEC4",
            count=vcount,
            target=34962,
            name=f"{pb.name}_WEIGHTS_0",
        )

        idx_acc = writer.append_accessor(
            struct.pack(f"<{len(pb.indices)}H", *pb.indices),
            component_type=5123,  # UNSIGNED_SHORT
            acc_type="SCALAR",
            count=len(pb.indices),
            target=34963,
            min_vals=[min(pb.indices)],
            max_vals=[max(pb.indices)],
            name=f"{pb.name}_INDICES",
        )

        # Pack 8 morph targets (glTF 2.0 requires min/max on every morph target POSITION accessor)
        morph_map = compute_morph_target_deltas(pb.name, pb.positions)
        prim_targets: list[dict[str, int]] = []
        for tname in REQUIRED_MORPH_TARGET_NAMES:
            dvecs = morph_map[tname]
            dflat = [c for v in dvecs for c in v]
            dmin, dmax = _vec3_min_max(dvecs)
            d_acc = writer.append_accessor(
                struct.pack(f"<{len(dflat)}f", *dflat),
                component_type=5126,
                acc_type="VEC3",
                count=vcount,
                target=34962,
                min_vals=dmin,
                max_vals=dmax,
                name=f"{pb.name}_MORPH_{tname}",
            )
            prim_targets.append({"POSITION": d_acc})

        gltf_primitives.append(
            {
                "attributes": {
                    "POSITION": pos_acc,
                    "NORMAL": nrm_acc,
                    "TANGENT": tan_acc,
                    "TEXCOORD_0": uv_acc,
                    "JOINTS_0": jnt_acc,
                    "WEIGHTS_0": wgt_acc,
                },
                "indices": idx_acc,
                "material": pb.material_index,
                "mode": 4,
                "targets": prim_targets,
            }
        )

    # 3. 5 Distinct Northern Song PBR Materials with Embedded PoT 256x256 Albedo/Normal/ORM PNGs
    samplers: list[dict[str, Any]] = [
        {
            "magFilter": 9729,  # LINEAR
            "minFilter": 9987,  # LINEAR_MIPMAP_LINEAR
            "wrapS": 10497,     # REPEAT
            "wrapT": 10497,     # REPEAT
        }
    ]
    images: list[dict[str, Any]] = []
    textures: list[dict[str, Any]] = []

    def add_png_texture(img_name: str, png_bytes: bytes) -> int:
        bv_idx = writer.append_buffer_view(png_bytes)
        img_idx = len(images)
        images.append(
            {
                "name": img_name,
                "mimeType": "image/png",
                "bufferView": bv_idx,
            }
        )
        tex_idx = len(textures)
        textures.append({"sampler": 0, "source": img_idx, "name": img_name})
        return tex_idx

    mat_specs: list[tuple[str, str, int, list[float], float, float, float]] = [
        ("SongSkinPBR", "skin", 101, [0.835, 0.670, 0.560, 1.0], 0.0, 0.58, 0.45),
        ("SongOuterSilkRobePBR", "silk_robe", 202, [0.518, 0.659, 0.682, 1.0], 0.04, 0.52, 0.80),
        ("SongInnerCollarSashPBR", "silk_sash", 303, [0.620, 0.255, 0.245, 1.0], 0.06, 0.48, 0.85),
        ("SongFootwearLeatherPBR", "leather", 404, [0.215, 0.190, 0.175, 1.0], 0.08, 0.46, 0.90),
        ("SongHairCoiffurePBR", "hair", 505, [0.140, 0.138, 0.148, 1.0], 0.02, 0.44, 0.75),
    ]
    materials: list[dict[str, Any]] = []
    for mat_name, kind, seed, base_col, met_f, rgh_f, nrm_scale in mat_specs:
        alb_png, nrm_png, orm_png = _synthesize_song_citizen_pbr_set(kind, seed)
        alb_tex = add_png_texture(f"{mat_name}_Albedo", alb_png)
        nrm_tex = add_png_texture(f"{mat_name}_Normal", nrm_png)
        orm_tex = add_png_texture(f"{mat_name}_ORM", orm_png)
        materials.append(
            {
                "name": mat_name,
                "pbrMetallicRoughness": {
                    "baseColorFactor": base_col,
                    "baseColorTexture": {"index": alb_tex},
                    "metallicFactor": met_f,
                    "roughnessFactor": rgh_f,
                    "metallicRoughnessTexture": {"index": orm_tex},
                },
                "normalTexture": {"index": nrm_tex, "scale": nrm_scale},
                "occlusionTexture": {"index": orm_tex, "strength": 0.65},
                "doubleSided": False,
            }
        )

    doc: dict[str, Any] = {
        "asset": {
            "version": "2.0",
            "generator": "Xingzhe Jianghu M103 CC0 Procedural 72J Multi-Morph Rig Generator",
            "copyright": "CC0-1.0 Procedural Northern Song Citizen Base Rig",
        },
        "scene": 0,
        "scenes": [{"name": "SongCitizen72JScene", "nodes": [0, mesh_node_idx]}],
        "nodes": nodes,
        "skins": [
            {
                "name": "SongCitizen72JSkin",
                "skeleton": 0,
                "joints": list(range(EXPECTED_JOINT_COUNT)),
                "inverseBindMatrices": ibm_accessor,
            }
        ],
        "meshes": [
            {
                "name": "SongCitizen72JBaseMesh",
                "weights": [0.0] * len(REQUIRED_MORPH_TARGET_NAMES),
                "extras": {
                    "targetNames": list(REQUIRED_MORPH_TARGET_NAMES),
                    "song_rig_joint_count": EXPECTED_JOINT_COUNT,
                    "ar7_stature_m": AR7_TARGET_STATURE_M,
                },
                "primitives": gltf_primitives,
            }
        ],
        "materials": materials,
        "textures": textures,
        "images": images,
        "samplers": samplers,
        "accessors": writer.accessors,
        "bufferViews": writer.buffer_views,
        "buffers": [{"byteLength": len(writer.blob)}],
    }

    glb_bytes = pack_glb_bytes(doc, bytes(writer.blob))
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_bytes(glb_bytes)
    return out_path


# ---------------------------------------------------------------------------
# Independent Pure-Stdlib Binary GLB Inspector & Validator (Zero Generator Trust!)
# ---------------------------------------------------------------------------

_COMPONENT_FMT: dict[int, tuple[str, int]] = {
    5120: ("b", 1),
    5121: ("B", 1),
    5122: ("h", 2),
    5123: ("H", 2),
    5125: ("I", 4),
    5126: ("f", 4),
}

_TYPE_COMPS: dict[str, int] = {
    "SCALAR": 1,
    "VEC2": 2,
    "VEC3": 3,
    "VEC4": 4,
    "MAT2": 4,
    "MAT3": 9,
    "MAT4": 16,
}


def read_glb_chunks(path: Path) -> tuple[dict[str, Any], bytes, int, str]:
    """Parse and validate a glTF 2.0 binary container header, JSON chunk, BIN chunk, and SHA-256."""
    raw = path.read_bytes()
    sha256_hex = hashlib.sha256(raw).hexdigest()
    if len(raw) < 20:
        raise ValueError(f"{path.name}: file too small ({len(raw)} bytes) for glTF 2.0 header")
    magic, version, total_length = struct.unpack_from("<III", raw, 0)
    if magic != 0x46546C67:
        raise ValueError(f"{path.name}: invalid glTF magic 0x{magic:08x}")
    if version != 2:
        raise ValueError(f"{path.name}: unsupported glTF version {version}")
    if total_length != len(raw):
        raise ValueError(f"{path.name}: header length {total_length} != actual size {len(raw)}")

    c0_len, c0_type = struct.unpack_from("<II", raw, 12)
    if c0_type != 0x4E4F534A:
        raise ValueError(f"{path.name}: first chunk is not JSON (0x{c0_type:08x})")
    json_end = 20 + c0_len
    if json_end > len(raw):
        raise ValueError(f"{path.name}: JSON chunk overflows file")
    doc = json.loads(raw[20:json_end].decode("utf-8"))

    bin_blob = b""
    if json_end + 8 <= len(raw):
        c1_len, c1_type = struct.unpack_from("<II", raw, json_end)
        if c1_type != 0x004E4942:
            raise ValueError(f"{path.name}: second chunk is not BIN (0x{c1_type:08x})")
        bin_start = json_end + 8
        bin_end = bin_start + c1_len
        if bin_end > len(raw):
            raise ValueError(f"{path.name}: BIN chunk overflows file")
        bin_blob = raw[bin_start:bin_end]
    return doc, bin_blob, len(raw), sha256_hex


def read_accessor_tuples(doc: dict[str, Any], bin_blob: bytes, accessor_idx: int) -> list[tuple[Any, ...]]:
    """Decode any glTF 2.0 binary accessor strictly via Python `struct`."""
    acc = doc["accessors"][accessor_idx]
    bv = doc["bufferViews"][acc["bufferView"]]
    fmt_char, comp_bytes = _COMPONENT_FMT[int(acc["componentType"])]
    num_comps = _TYPE_COMPS[str(acc["type"])]
    count = int(acc["count"])
    base_offset = int(bv.get("byteOffset", 0)) + int(acc.get("byteOffset", 0))
    elem_bytes = comp_bytes * num_comps
    stride = int(bv.get("byteStride", elem_bytes))
    elem_fmt = f"<{num_comps}{fmt_char}"
    if base_offset + (count - 1) * stride + elem_bytes > len(bin_blob) if count > 0 else False:
        raise ValueError(f"accessor[{accessor_idx}] overruns BIN buffer")

    out: list[tuple[Any, ...]] = []
    for i in range(count):
        out.append(struct.unpack_from(elem_fmt, bin_blob, base_offset + i * stride))
    return out


def _mat4_det_col_major(m: tuple[float, ...]) -> float:
    """Compute exact 4x4 determinant of a glTF column-major MAT4."""
    # Column-major: element at (row r, col c) is m[c * 4 + r]
    a = [[m[c * 4 + r] for c in range(4)] for r in range(4)]

    def det3(r_idx: tuple[int, int, int], c_idx: tuple[int, int, int]) -> float:
        r0, r1, r2 = r_idx
        c0, c1, c2 = c_idx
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


def _node_local_mat4_col_major(node: dict[str, Any]) -> list[list[float]]:
    if "matrix" in node:
        m = node["matrix"]
        return [[float(m[c * 4 + r]) for c in range(4)] for r in range(4)]
    tx, ty, tz = [float(v) for v in node.get("translation", [0.0, 0.0, 0.0])]
    qx, qy, qz, qw = [float(v) for v in node.get("rotation", [0.0, 0.0, 0.0, 1.0])]
    sx, sy, sz = [float(v) for v in node.get("scale", [1.0, 1.0, 1.0])]
    r00 = (1.0 - 2.0 * (qy * qy + qz * qz)) * sx
    r01 = (2.0 * (qx * qy - qz * qw)) * sy
    r02 = (2.0 * (qx * qz + qy * qw)) * sz
    r10 = (2.0 * (qx * qy + qz * qw)) * sx
    r11 = (1.0 - 2.0 * (qx * qx + qz * qz)) * sy
    r12 = (2.0 * (qy * qz - qx * qw)) * sz
    r20 = (2.0 * (qx * qz - qy * qw)) * sx
    r21 = (2.0 * (qy * qz + qx * qw)) * sy
    r22 = (1.0 - 2.0 * (qx * qx + qy * qy)) * sz
    return [
        [r00, r01, r02, tx],
        [r10, r11, r12, ty],
        [r20, r21, r22, tz],
        [0.0, 0.0, 0.0, 1.0],
    ]


def _mat4_mul(a: list[list[float]], b: list[list[float]]) -> list[list[float]]:
    out = [[0.0] * 4 for _ in range(4)]
    for r in range(4):
        for c in range(4):
            out[r][c] = sum(a[r][k] * b[k][c] for k in range(4))
    return out


def inspect_rig_glb(path: Path) -> dict[str, Any]:
    """Independently parse and audit every binary buffer of a 72-joint multi-morph GLB from disk."""
    doc, bin_blob, file_bytes, sha256_hex = read_glb_chunks(path)
    nodes = doc.get("nodes", [])
    skins = doc.get("skins", [])
    meshes = doc.get("meshes", [])
    materials = doc.get("materials", [])

    # Parent lookup for full glTF node tree
    parent_by_node: dict[int, int] = {}
    for ni, node in enumerate(nodes):
        for ch in node.get("children", []):
            parent_by_node[int(ch)] = ni

    def world_mat4(node_idx: int) -> list[list[float]]:
        chain: list[int] = []
        cur = node_idx
        visited: set[int] = set()
        while cur not in visited:
            visited.add(cur)
            chain.append(cur)
            if cur in parent_by_node:
                cur = parent_by_node[cur]
            else:
                break
        m = [[1.0 if r == c else 0.0 for c in range(4)] for r in range(4)]
        for n_i in reversed(chain):
            m = _mat4_mul(m, _node_local_mat4_col_major(nodes[n_i]))
        return m

    # 1. Skin & 72-joint hierarchy inspection
    skin_joint_nodes: list[int] = []
    joint_names: list[str] = []
    joint_parents_match = False
    joint_names_match = False
    group_counts: dict[str, int] = {}
    ibm_count = 0
    ibm_all_finite = True
    ibm_min_abs_det = 0.0
    ibm_max_identity_err = 0.0

    if skins:
        skin = skins[0]
        skin_joint_nodes = [int(j) for j in skin.get("joints", [])]
        joint_names = [str(nodes[ni].get("name", "")) for ni in skin_joint_nodes]
        node_to_joint_idx = {ni: ji for ji, ni in enumerate(skin_joint_nodes)}

        for ni in skin_joint_nodes:
            grp = str(nodes[ni].get("extras", {}).get("song_joint_group", "Unknown"))
            group_counts[grp] = group_counts.get(grp, 0) + 1

        if len(skin_joint_nodes) == EXPECTED_JOINT_COUNT:
            joint_names_match = all(
                joint_names[i] == SONG_RIG_72_SCHEMA[i]["name"] for i in range(EXPECTED_JOINT_COUNT)
            )
            parent_ok = True
            for i, ni in enumerate(skin_joint_nodes):
                exp_parent = SONG_RIG_72_SCHEMA[i]["parent"]
                if exp_parent == -1:
                    if ni in parent_by_node and parent_by_node[ni] in node_to_joint_idx:
                        parent_ok = False
                else:
                    actual_parent_node = parent_by_node.get(ni, -1)
                    if node_to_joint_idx.get(actual_parent_node, -2) != exp_parent:
                        parent_ok = False
            joint_parents_match = parent_ok

        if "inverseBindMatrices" in skin:
            ibms = read_accessor_tuples(doc, bin_blob, int(skin["inverseBindMatrices"]))
            ibm_count = len(ibms)
            dets: list[float] = []
            max_id_err = 0.0
            for ji, m in enumerate(ibms):
                if not all(math.isfinite(v) for v in m):
                    ibm_all_finite = False
                    continue
                dets.append(abs(_mat4_det_col_major(m)))
                if ji < len(skin_joint_nodes):
                    wm = world_mat4(skin_joint_nodes[ji])
                    ibm_rm = [[m[c * 4 + r] for c in range(4)] for r in range(4)]
                    prod = _mat4_mul(wm, ibm_rm)
                    for r in range(4):
                        for c in range(4):
                            target = 1.0 if r == c else 0.0
                            max_id_err = max(max_id_err, abs(prod[r][c] - target))
            ibm_min_abs_det = min(dets) if dets else 0.0
            ibm_max_identity_err = max_id_err

    # 2. Mesh primitives, skinning weights, normals, UVs, and binary morph targets
    total_verts = 0
    total_tris = 0
    primitives_count = 0
    min_xyz = [float("inf"), float("inf"), float("inf")]
    max_xyz = [float("-inf"), float("-inf"), float("-inf")]

    all_positions_finite = True
    all_normals_finite = True
    all_uvs_finite = True
    has_normals = True
    has_uvs = True
    has_skin_attrs = True
    indices_in_bounds = True
    normal_err_max = 0.0

    joints_in_range = True
    joints_component_u16 = True
    weights_finite_nonneg = True
    weight_sum_err_max = 0.0
    skinned_joints_used: set[int] = set()

    target_names: list[str] = []
    primitive_target_counts: list[int] = []
    morph_stats: dict[int, dict[str, Any]] = {}

    if meshes:
        mesh0 = meshes[0]
        target_names = [str(t) for t in mesh0.get("extras", {}).get("targetNames", [])]
        for prim in mesh0.get("primitives", []):
            primitives_count += 1
            attrs = prim.get("attributes", {})
            pos = read_accessor_tuples(doc, bin_blob, int(attrs["POSITION"]))
            vcount = len(pos)
            total_verts += vcount
            for x, y, z in pos:
                if not (math.isfinite(x) and math.isfinite(y) and math.isfinite(z)):
                    all_positions_finite = False
                else:
                    min_xyz[0] = min(min_xyz[0], x)
                    min_xyz[1] = min(min_xyz[1], y)
                    min_xyz[2] = min(min_xyz[2], z)
                    max_xyz[0] = max(max_xyz[0], x)
                    max_xyz[1] = max(max_xyz[1], y)
                    max_xyz[2] = max(max_xyz[2], z)

            if "indices" in prim:
                idxs = [t[0] for t in read_accessor_tuples(doc, bin_blob, int(prim["indices"]))]
                if len(idxs) % 3 != 0:
                    indices_in_bounds = False
                for ii in idxs:
                    if ii < 0 or ii >= vcount:
                        indices_in_bounds = False
                total_tris += len(idxs) // 3
            else:
                total_tris += vcount // 3

            if "NORMAL" in attrs:
                nrms = read_accessor_tuples(doc, bin_blob, int(attrs["NORMAL"]))
                for nx, ny, nz in nrms:
                    if not (math.isfinite(nx) and math.isfinite(ny) and math.isfinite(nz)):
                        all_normals_finite = False
                    else:
                        nlen = math.sqrt(nx * nx + ny * ny + nz * nz)
                        normal_err_max = max(normal_err_max, abs(nlen - 1.0))
            else:
                has_normals = False

            if "TEXCOORD_0" in attrs:
                uvs = read_accessor_tuples(doc, bin_blob, int(attrs["TEXCOORD_0"]))
                for u, v in uvs:
                    if not (math.isfinite(u) and math.isfinite(v)):
                        all_uvs_finite = False
            else:
                has_uvs = False

            if "JOINTS_0" in attrs and "WEIGHTS_0" in attrs:
                j_acc_meta = doc["accessors"][int(attrs["JOINTS_0"])]
                if int(j_acc_meta["componentType"]) != 5123:
                    joints_component_u16 = False
                jnts = read_accessor_tuples(doc, bin_blob, int(attrs["JOINTS_0"]))
                wgts = read_accessor_tuples(doc, bin_blob, int(attrs["WEIGHTS_0"]))
                joint_upper = max(1, len(skin_joint_nodes))
                for j4, w4 in zip(jnts, wgts):
                    wsum = 0.0
                    for j_val, w_val in zip(j4, w4):
                        if j_val < 0 or j_val >= joint_upper:
                            joints_in_range = False
                        if not math.isfinite(w_val) or w_val < -1e-6:
                            weights_finite_nonneg = False
                        else:
                            wsum += w_val
                            if w_val > 1e-4:
                                skinned_joints_used.add(int(j_val))
                    weight_sum_err_max = max(weight_sum_err_max, abs(wsum - 1.0))
            else:
                has_skin_attrs = False

            targets = prim.get("targets", [])
            primitive_target_counts.append(len(targets))
            for ti, tdict in enumerate(targets):
                st = morph_stats.setdefault(
                    ti,
                    {
                        "index": ti,
                        "name": target_names[ti] if ti < len(target_names) else f"target_{ti}",
                        "all_finite": True,
                        "affected_verts": 0,
                        "max_delta_m": 0.0,
                        "sum_sq": 0.0,
                    },
                )
                if "POSITION" not in tdict:
                    st["all_finite"] = False
                    continue
                dpos = read_accessor_tuples(doc, bin_blob, int(tdict["POSITION"]))
                for dx, dy, dz in dpos:
                    if not (math.isfinite(dx) and math.isfinite(dy) and math.isfinite(dz)):
                        st["all_finite"] = False
                        continue
                    mag = math.sqrt(dx * dx + dy * dy + dz * dz)
                    if mag > 1e-6:
                        st["affected_verts"] += 1
                        st["sum_sq"] += mag * mag
                        if mag > st["max_delta_m"]:
                            st["max_delta_m"] = mag

    morph_summary: list[dict[str, Any]] = []
    for ti in sorted(morph_stats.keys()):
        st = morph_stats[ti]
        aff = st["affected_verts"]
        rms = math.sqrt(st["sum_sq"] / aff) if aff > 0 else 0.0
        morph_summary.append(
            {
                "index": ti,
                "name": st["name"],
                "all_finite": st["all_finite"],
                "affected_verts": aff,
                "max_delta_mm": round(st["max_delta_m"] * 1000.0, 3),
                "rms_delta_mm": round(rms * 1000.0, 3),
                "non_zero": aff > 0 and st["max_delta_m"] > 1e-4,
            }
        )

    material_names = [str(m.get("name", f"mat_{i}")) for i, m in enumerate(materials)]
    bounds_m = [round(max_xyz[k] - min_xyz[k], 4) for k in range(3)] if total_verts > 0 else [0.0, 0.0, 0.0]

    return {
        "file": path.name,
        "path": str(path),
        "bytes": file_bytes,
        "sha256": sha256_hex,
        "skin_count": len(skins),
        "joint_count": len(skin_joint_nodes),
        "joint_names_match_schema": joint_names_match,
        "joint_parents_match_schema": joint_parents_match,
        "group_counts": group_counts,
        "skinned_joints_active": len(skinned_joints_used),
        "ibm_count": ibm_count,
        "ibm_all_finite": ibm_all_finite,
        "ibm_min_abs_det": round(ibm_min_abs_det, 6),
        "ibm_max_identity_err": round(ibm_max_identity_err, 8),
        "primitives": primitives_count,
        "verts": total_verts,
        "tris": total_tris,
        "min_m": [round(v, 4) for v in min_xyz],
        "max_m": [round(v, 4) for v in max_xyz],
        "bounds_m": bounds_m,
        "min_y_m": round(min_xyz[1], 4),
        "max_y_m": round(max_xyz[1], 4),
        "all_positions_finite": all_positions_finite,
        "has_normals": has_normals,
        "all_normals_finite": all_normals_finite,
        "normal_unit_err_max": round(normal_err_max, 8),
        "has_uvs": has_uvs,
        "all_uvs_finite": all_uvs_finite,
        "indices_in_bounds": indices_in_bounds,
        "has_skin_attrs": has_skin_attrs,
        "joints_component_u16": joints_component_u16,
        "joints_in_range": joints_in_range,
        "weights_finite_nonneg": weights_finite_nonneg,
        "weight_sum_err_max": round(weight_sum_err_max, 8),
        "morph_target_count": len(morph_summary),
        "target_names": target_names,
        "primitive_target_counts": primitive_target_counts,
        "morph_targets": morph_summary,
        "materials_count": len(materials),
        "material_names": material_names,
    }


def validate_rig_glb(info: dict[str, Any]) -> tuple[bool, list[str]]:
    """Enforce all M103 72-joint, morph-target, skinning, PBR material, and AR7 1.72 m gates."""
    errors: list[str] = []

    if info["skin_count"] < 1:
        errors.append("missing glTF skin")
    if info["joint_count"] != EXPECTED_JOINT_COUNT:
        errors.append(f"joint count {info['joint_count']} != expected {EXPECTED_JOINT_COUNT}")
    if not info["joint_names_match_schema"]:
        errors.append("joint names do not match resident_dna::SONG_RIG_72_SCHEMA")
    if not info["joint_parents_match_schema"]:
        errors.append("joint parent hierarchy does not match resident_dna::SONG_RIG_72_SCHEMA")
    for grp, exp_n in EXPECTED_GROUP_COUNTS.items():
        actual_n = info["group_counts"].get(grp, 0)
        if actual_n != exp_n:
            errors.append(f"joint group {grp} count {actual_n} != {exp_n}")

    if info["ibm_count"] != EXPECTED_JOINT_COUNT:
        errors.append(f"inverseBindMatrices count {info['ibm_count']} != {EXPECTED_JOINT_COUNT}")
    if not info["ibm_all_finite"]:
        errors.append("non-finite inverseBindMatrices entries")
    if info["ibm_min_abs_det"] < 0.5:
        errors.append(f"singular/degenerate inverseBindMatrices min |det|={info['ibm_min_abs_det']}")
    if info["ibm_max_identity_err"] > 1e-4:
        errors.append(f"world*IBM identity mismatch err={info['ibm_max_identity_err']}")

    if not info["all_positions_finite"]:
        errors.append("non-finite vertex positions")
    if not info["has_normals"] or not info["all_normals_finite"]:
        errors.append("missing or non-finite vertex normals")
    if info["normal_unit_err_max"] > 1e-3:
        errors.append(f"non-unit normals max_err={info['normal_unit_err_max']}")
    if not info["has_uvs"] or not info["all_uvs_finite"]:
        errors.append("missing or non-finite TEXCOORD_0 UVs")
    if not info["indices_in_bounds"]:
        errors.append("invalid or out-of-bounds triangle indices")

    if not info["has_skin_attrs"]:
        errors.append("missing JOINTS_0 or WEIGHTS_0 attributes")
    if not info["joints_component_u16"]:
        errors.append("JOINTS_0 componentType must be UNSIGNED_SHORT (5123)")
    if not info["joints_in_range"]:
        errors.append("JOINTS_0 contains out-of-range joint index")
    if not info["weights_finite_nonneg"]:
        errors.append("WEIGHTS_0 contains non-finite or negative weights")
    if info["weight_sum_err_max"] >= 1e-4:
        errors.append(f"WEIGHTS_0 unit-sum error {info['weight_sum_err_max']} >= 1e-4")

    if info["morph_target_count"] < len(REQUIRED_MORPH_TARGET_NAMES):
        errors.append(
            f"morph target count {info['morph_target_count']} < required {len(REQUIRED_MORPH_TARGET_NAMES)}"
        )
    if list(info["target_names"])[: len(REQUIRED_MORPH_TARGET_NAMES)] != list(REQUIRED_MORPH_TARGET_NAMES):
        errors.append(f"extras.targetNames mismatch: {info['target_names']}")
    if any(c != info["morph_target_count"] for c in info["primitive_target_counts"]):
        errors.append(f"inconsistent primitive morph target counts: {info['primitive_target_counts']}")
    for mt in info["morph_targets"]:
        if not mt["all_finite"]:
            errors.append(f"morph target '{mt['name']}' contains non-finite deltas")
        if not mt["non_zero"]:
            errors.append(f"morph target '{mt['name']}' has all-zero binary POSITION deltas")

    if info["materials_count"] < 4:
        errors.append(f"PBR material count {info['materials_count']} < 4")
    if abs(info["min_y_m"]) > 0.002:
        errors.append(f"ungrounded AR7 base |min_y|={abs(info['min_y_m']):.4f} m > 0.002 m")
    if not (1.70 <= info["max_y_m"] <= 1.74):
        errors.append(f"AR7 stature max_y={info['max_y_m']:.4f} m outside [1.70, 1.74] m")

    return (len(errors) == 0), errors


# ---------------------------------------------------------------------------
# Anti-Tautology Negative Controls (Binary GLB Mutation Probes)
# ---------------------------------------------------------------------------


def mutate_glb_zero_morph_target(src_glb: Path, dst_glb: Path, target_index: int = 4) -> None:
    """Negative Control A: zero out all binary POSITION deltas of morph target `target_index`."""
    doc, bin_blob, _, _ = read_glb_chunks(src_glb)
    mut_bin = bytearray(bin_blob)
    for prim in doc["meshes"][0]["primitives"]:
        acc_idx = int(prim["targets"][target_index]["POSITION"])
        acc = doc["accessors"][acc_idx]
        bv = doc["bufferViews"][int(acc["bufferView"])]
        start = int(bv.get("byteOffset", 0)) + int(acc.get("byteOffset", 0))
        byte_len = int(acc["count"]) * 3 * 4
        mut_bin[start : start + byte_len] = b"\x00" * byte_len
        acc["min"] = [0.0, 0.0, 0.0]
        acc["max"] = [0.0, 0.0, 0.0]
    dst_glb.write_bytes(pack_glb_bytes(doc, bytes(mut_bin)))


def mutate_glb_truncate_to_27_joints(src_glb: Path, dst_glb: Path) -> None:
    """Negative Control B: truncate glTF skin from 72 joints down to legacy 27-joint HM08 count."""
    doc, bin_blob, _, _ = read_glb_chunks(src_glb)
    skin = doc["skins"][0]
    skin["joints"] = skin["joints"][:27]
    ibm_acc = doc["accessors"][int(skin["inverseBindMatrices"])]
    ibm_acc["count"] = 27
    dst_glb.write_bytes(pack_glb_bytes(doc, bin_blob))


def run_negative_controls(valid_glb: Path) -> list[dict[str, Any]]:
    """Run both binary anti-tautology negative controls in E:\\tmp\\jianghu scratch space."""
    AUDIT_SCRATCH_DIR.mkdir(parents=True, exist_ok=True)
    tmp_dir = Path(tempfile.mkdtemp(prefix="m103_neg_", dir=str(AUDIT_SCRATCH_DIR)))
    try:
        results: list[dict[str, Any]] = []

        # Negative Control A: zero-delta morph target
        zero_glb = tmp_dir / "neg_zero_morph.glb"
        mutate_glb_zero_morph_target(valid_glb, zero_glb, target_index=4)
        z_info = inspect_rig_glb(zero_glb)
        z_ok, z_errs = validate_rig_glb(z_info)
        results.append(
            {
                "name": "Zero-Delta Morph Target Corruption (`facs_smile` -> 0.0)",
                "name_zh": "变形目标清零破坏反例",
                "rejected": (not z_ok),
                "errors": z_errs,
            }
        )

        # Negative Control B: 27-joint truncation
        j27_glb = tmp_dir / "neg_27j_skin.glb"
        mutate_glb_truncate_to_27_joints(valid_glb, j27_glb)
        j_info = inspect_rig_glb(j27_glb)
        j_ok, j_errs = validate_rig_glb(j_info)
        results.append(
            {
                "name": "Legacy 27-Joint Skin Truncation (72 -> 27 joints)",
                "name_zh": "骨骼截断至27关节反例",
                "rejected": (not j_ok),
                "errors": j_errs,
            }
        )
        return results
    finally:
        shutil.rmtree(tmp_dir, ignore_errors=True)


# ---------------------------------------------------------------------------
# Audit Markdown Report Generator (EN-First / ZH-Aux)
# ---------------------------------------------------------------------------


def write_audit_markdown(
    info: dict[str, Any],
    passed: bool,
    errors: list[str],
    neg_controls: list[dict[str, Any]],
    report_path: Path = DEFAULT_AUDIT_MD,
) -> Path:
    """Emit bilingual (EN-first / ZH-aux) binary rig & morph audit report."""
    verdict = "PASS" if (passed and all(nc["rejected"] for nc in neg_controls)) else "FAIL"
    lines: list[str] = [
        "# Xingzhe Jianghu — M103 72-Joint Multi-Morph Song Citizen Rig & Calibration Audit (`七十二关节多变形目标骨骼与头饰校准审计报告`)",
        "",
        f"- **Audit Verdict (综合结论)**: **`{verdict}`** | **Asset (资产文件)**: `rust/assets/models/chargen_v2/{info['file']}`",
        f"- **Binary Size / SHA-256 (体积与摘要)**: `{info['bytes']:,}` bytes (`{info['bytes'] / 1024.0:.1f} KiB`) | `{info['sha256']}`",
        "- **Report-70 Anchor (对标基准)**: Closes High Gap #3 (`CHARGEN_BIOMECH_V2` — replacing 27-joint HM08-only base rigs with a genuine CC0-procedural 72-joint + 8-morph-target Northern Song citizen base rig, live `CharGenMorphWeights` ECS driver, and centered per-`HeadgearKind` crown calibration).",
        "- **Verification Discipline (审计原则)**: Independently re-parsed from the serialized `.glb` binary chunks on disk via pure Python `struct` decoders (never trusting generator memory variables).",
        "",
        "## 1. Binary Container, 72-Joint Skin & AR7 Metric Parity (`二进制结构、72关节蒙皮与AR7尺度校验`)",
        "",
        "| Gate Check (核验项) | Measured from Binary Disk Buffer (磁盘二进制实测) | Gate Threshold (门禁要求) | Status |",
        "|---|---|---|:---:|",
        f"| glTF 2.0 Skin Joint Count (`骨骼关节总数`) | **`{info['joint_count']}`** (`names_match={info['joint_names_match_schema']}`, `parents_match={info['joint_parents_match_schema']}`) | Exact `72` (`SONG_RIG_72_SCHEMA`) | **{'PASS' if info['joint_count'] == 72 and info['joint_names_match_schema'] and info['joint_parents_match_schema'] else 'FAIL'}** |",
        f"| `inverseBindMatrices` Validity (`逆绑定矩阵`) | `{info['ibm_count']}` MAT4s · finite=`{info['ibm_all_finite']}` · min `|det|={info['ibm_min_abs_det']:.6f}` · max `||W*IBM-I||={info['ibm_max_identity_err']:.2e}` | `72` finite, `|det| >= 0.5`, err `<= 1e-4` | **{'PASS' if info['ibm_count'] == 72 and info['ibm_all_finite'] and info['ibm_min_abs_det'] >= 0.5 and info['ibm_max_identity_err'] <= 1e-4 else 'FAIL'}** |",
        f"| Skinning Attributes (`JOINTS_0` / `WEIGHTS_0`) | `u16={info['joints_component_u16']}` · in_range=`{info['joints_in_range']}` · max `|sum-1|={info['weight_sum_err_max']:.2e}` · active_joints=`{info['skinned_joints_active']}/72` | `u16` in `0..72`, `|sum-1| < 1e-4` | **{'PASS' if info['has_skin_attrs'] and info['joints_component_u16'] and info['joints_in_range'] and info['weights_finite_nonneg'] and info['weight_sum_err_max'] < 1e-4 else 'FAIL'}** |",
        f"| AR7 `1.72 m` Grounded Human Anchor (`人因基准高度`) | `min_y = {info['min_y_m']:.4f} m` · `max_y = {info['max_y_m']:.4f} m` · dims=`{info['bounds_m']}` m | `|min_y| <= 0.002 m`, `1.70 <= max_y <= 1.74 m` | **{'PASS' if abs(info['min_y_m']) <= 0.002 and 1.70 <= info['max_y_m'] <= 1.74 else 'FAIL'}** |",
        f"| Geometry, Normals & UVs (`网格法线与UV`) | `{info['verts']:,}` verts · `{info['tris']:,}` tris · `{info['primitives']}` prims · max normal err=`{info['normal_unit_err_max']:.2e}` | All finite, unit normals (`<= 1e-3`), valid UVs | **{'PASS' if info['all_positions_finite'] and info['has_normals'] and info['all_normals_finite'] and info['has_uvs'] and info['all_uvs_finite'] and info['indices_in_bounds'] and info['normal_unit_err_max'] <= 1e-3 else 'FAIL'}** |",
        f"| Distinct PBR Material Slots (`独立PBR材质槽`) | **`{info['materials_count']}`** ({', '.join(info['material_names'])}) | `>= 4` PBR materials | **{'PASS' if info['materials_count'] >= 4 else 'FAIL'}** |",
        "",
        "## 2. Exact 72-Joint Anatomical Group Breakdown (`七十二关节解剖分组对照`)",
        "",
        "| Anatomical Joint Group (解剖分组) | Schema Expected (规范数) | Binary GLB Measured (实测数) | Status |",
        "|---|---:|---:|:---:|",
    ]
    for grp, exp_n in EXPECTED_GROUP_COUNTS.items():
        got = info["group_counts"].get(grp, 0)
        lines.append(f"| `{grp}` | `{exp_n}` | **`{got}`** | **{'PASS' if got == exp_n else 'FAIL'}** |")
    lines.append(f"| **Total (`合计`)** | **`72`** | **`{info['joint_count']}`** | **{'PASS' if info['joint_count'] == 72 else 'FAIL'}** |")

    lines.extend(
        [
            "",
            "## 3. Binary Vertex Morph Target (`TARGETS`) Verification (`八通道实时顶点变形目标实测`)",
            "",
            "| Index | `extras.targetNames` | Affected Verts (`受影响顶点数`) | Max Delta (mm) | RMS Delta (mm) | Finite & Non-Zero | Status |",
            "|---:|---|---:|---:|---:|:---:|:---:|",
        ]
    )
    for mt in info["morph_targets"]:
        ok_mt = mt["all_finite"] and mt["non_zero"]
        lines.append(
            f"| `{mt['index']}` | `{mt['name']}` | `{mt['affected_verts']:,}` | `{mt['max_delta_mm']:.3f}` | `{mt['rms_delta_mm']:.3f}` | `{ok_mt}` | **{'PASS' if ok_mt else 'FAIL'}** |"
        )

    lines.extend(
        [
            "",
            "## 4. Anti-Tautology Negative Controls (`反套娃破坏性反例校验`)",
            "",
            "| Negative Control Mutation (破坏性反例) | Validator Rejected? (`门禁成功拦截`) | Sample Diagnostic Error (`拦截报错`) | Status |",
            "|---|:---:|---|:---:|",
        ]
    )
    for nc in neg_controls:
        sample_err = nc["errors"][0] if nc["errors"] else "NONE (FALSE PASS!)"
        lines.append(
            f"| {nc['name']} ({nc['name_zh']}) | **`{nc['rejected']}`** | `{sample_err}` | **{'PASS' if nc['rejected'] else 'FAIL'}** |"
        )

    if errors:
        lines.extend(["", "## Validation Errors (`失败详情`)", ""])
        for err in errors:
            lines.append(f"- `{err}`")

    lines.extend(
        [
            "",
            "---",
            "*Generated deterministically by `python tools/gen_chargen_v2_rig_glb.py --audit` (pure stdlib binary audit).* ",
        ]
    )
    report_path.parent.mkdir(parents=True, exist_ok=True)
    report_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return report_path


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Generate and independently audit the M103 72-joint, 8-morph-target Song citizen base rig GLB."
    )
    parser.add_argument("--out", type=Path, default=DEFAULT_GLB_PATH, help="Output GLB file path.")
    parser.add_argument("--audit", action="store_true", help="Generate (unless --audit-only) and run full disk binary audit + markdown report.")
    parser.add_argument("--audit-only", action="store_true", help="Audit an existing GLB on disk without regenerating.")
    parser.add_argument("--report", type=Path, default=DEFAULT_AUDIT_MD, help="Output markdown audit report path.")
    args = parser.parse_args(argv)

    if not args.audit_only:
        generate_chargen_v2_rig_glb(args.out)

    info = inspect_rig_glb(args.out)
    passed, errors = validate_rig_glb(info)

    if args.audit or args.audit_only:
        neg_controls = run_negative_controls(args.out)
        write_audit_markdown(info, passed, errors, neg_controls, args.report)
        neg_all_rejected = all(nc["rejected"] for nc in neg_controls)
        overall_ok = passed and neg_all_rejected
        print(
            f"[M103 Rig Audit / 骨骼变形审计] {'PASS' if overall_ok else 'FAIL'} | "
            f"file={args.out.name} ({info['bytes']:,} B) | joints={info['joint_count']}/72 "
            f"(active={info['skinned_joints_active']}) | morphs={info['morph_target_count']}/8 | "
            f"mats={info['materials_count']} | verts={info['verts']:,} tris={info['tris']:,} | "
            f"Y=[{info['min_y_m']:.4f}, {info['max_y_m']:.4f}] m | "
            f"neg_controls={sum(1 for n in neg_controls if n['rejected'])}/{len(neg_controls)} rejected | "
            f"report={args.report}"
        )
        if not overall_ok:
            for e in errors:
                print(f"  ERROR: {e}", file=sys.stderr)
            return 1
        return 0

    print(
        f"[M103 Rig Gen / 骨骼网格生成] OK | file={args.out} ({info['bytes']:,} B) | "
        f"joints={info['joint_count']} | morphs={info['morph_target_count']} | "
        f"Y=[{info['min_y_m']:.4f}, {info['max_y_m']:.4f}] m"
    )
    return 0 if passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
