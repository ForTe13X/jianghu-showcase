#!/usr/bin/env python3
"""
M100 Track 3 — Offline 6-DoF Alpine Slope Prop-Settling Solver & Ground-Contact Validator.

Implements Report-70 Stage S1 / Priority #6 (Offline 6-DoF PCG Settling, 0.000 ms runtime cost):
  - Extracts real bottom support footprints from upgraded Wave 5A/5B GLBs (or custom prop hulls).
  - Solves exact 6-DoF rigid-body terrain-tangent orientation (pitch, roll, yaw-preserving) and
    ground-contact elevation across 0..35 deg alpine slopes (both analytical planar slopes and
    curved compound alpine heightfields).
  - Independently validates every placement for zero floating gaps, zero sinking penetration,
    and surface-normal tangent alignment.
  - Includes explicit anti-tautology negative controls proving that naive level placements,
    floating props, and sunk props are deterministically caught and rejected.
"""

from __future__ import annotations

import argparse
import dataclasses
import json
import math
import sys
from pathlib import Path
from typing import Any, Callable

import numpy as np

if __package__ in (None, ""):
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from tools.upgrade_wave5_hero_glbs import (
    REPO_ROOT,
    WAVE5_BEFORE_BASELINE,
    _read_accessor,
    read_glb_chunks,
)


@dataclasses.dataclass(frozen=True)
class TerrainSample:
    height: float
    normal: tuple[float, float, float]  # unit outward normal (Y-up)
    slope_deg: float


class AlpineTerrain:
    """Deterministic differentiable heightfield supporting exact planar slopes and curved ridges."""

    def __init__(
        self,
        *,
        slope_deg: float = 0.0,
        azimuth_deg: float = 0.0,
        undulation_amp: float = 0.0,
        undulation_freq: float = 0.18,
        base_height: float = 0.0,
    ) -> None:
        self.slope_deg = float(slope_deg)
        self.azimuth_deg = float(azimuth_deg)
        self.undulation_amp = float(undulation_amp)
        self.undulation_freq = float(undulation_freq)
        self.base_height = float(base_height)
        slope_rad = math.radians(self.slope_deg)
        az_rad = math.radians(self.azimuth_deg)
        self._tan_slope = math.tan(slope_rad)
        self._dir_x = math.cos(az_rad)
        self._dir_z = math.sin(az_rad)

    def sample(self, x: float, z: float) -> TerrainSample:
        # Height along planar tilt
        s = x * self._dir_x + z * self._dir_z
        h = self.base_height + s * self._tan_slope
        dh_dx = self._dir_x * self._tan_slope
        dh_dz = self._dir_z * self._tan_slope

        if self.undulation_amp != 0.0:
            w = self.undulation_freq
            # Smooth compound mountain curvature (zero high-frequency spikes)
            h += self.undulation_amp * (
                math.sin(w * x) * math.cos(w * z) + 0.35 * math.cos(0.6 * w * x + 0.8 * w * z)
            )
            dh_dx += self.undulation_amp * (
                w * math.cos(w * x) * math.cos(w * z)
                - 0.35 * 0.6 * w * math.sin(0.6 * w * x + 0.8 * w * z)
            )
            dh_dz += self.undulation_amp * (
                -w * math.sin(w * x) * math.sin(w * z)
                - 0.35 * 0.8 * w * math.sin(0.6 * w * x + 0.8 * w * z)
            )

        nx, ny, nz = -dh_dx, 1.0, -dh_dz
        inv = 1.0 / math.sqrt(nx * nx + ny * ny + nz * nz)
        nx, ny, nz = nx * inv, ny * inv, nz * inv
        local_slope_deg = math.degrees(math.acos(max(-1.0, min(1.0, ny))))
        return TerrainSample(height=h, normal=(nx, ny, nz), slope_deg=local_slope_deg)


@dataclasses.dataclass
class SettlingResult:
    prop_name: str
    terrain_slope_deg: float
    pos_world: tuple[float, float, float]
    rot_matrix: list[list[float]]
    euler_pitch_yaw_roll_deg: tuple[float, float, float]
    quaternion_xyzw: tuple[float, float, float, float]
    terrain_normal: tuple[float, float, float]
    prop_up: tuple[float, float, float]
    normal_align_err_deg: float
    min_clearance_mm: float
    max_clearance_mm: float
    max_sink_mm: float
    max_float_mm: float
    contact_ratio: float
    passed: bool
    failure_reasons: list[str]


def _normalize(v: np.ndarray) -> np.ndarray:
    n = float(np.linalg.norm(v))
    if n < 1e-12:
        return np.array([0.0, 1.0, 0.0], dtype=np.float64)
    return v / n


def build_tangent_rotation(surface_normal: np.ndarray, yaw_rad: float) -> np.ndarray:
    """Build a right-handed 3x3 rotation matrix aligning local +Y to surface_normal with given yaw."""
    up = _normalize(surface_normal)
    # Reference forward vector in XZ plane from yaw
    ref_fwd = np.array([math.sin(yaw_rad), 0.0, math.cos(yaw_rad)], dtype=np.float64)
    # Project forward onto tangent plane orthogonal to up
    fwd = ref_fwd - np.dot(ref_fwd, up) * up
    if float(np.linalg.norm(fwd)) < 1e-6:
        ref_fwd = np.array([1.0, 0.0, 0.0], dtype=np.float64)
        fwd = ref_fwd - np.dot(ref_fwd, up) * up
    fwd = _normalize(fwd)
    right = _normalize(np.cross(up, fwd))
    fwd = _normalize(np.cross(right, up))
    # Columns are [right (+X), up (+Y), forward (+Z)]
    return np.column_stack([right, up, fwd])


def rot_matrix_to_quaternion_xyzw(R: np.ndarray) -> tuple[float, float, float, float]:
    tr = float(R[0, 0] + R[1, 1] + R[2, 2])
    if tr > 0.0:
        s = math.sqrt(tr + 1.0) * 2.0
        qw = 0.25 * s
        qx = (R[2, 1] - R[1, 2]) / s
        qy = (R[0, 2] - R[2, 0]) / s
        qz = (R[1, 0] - R[0, 1]) / s
    elif R[0, 0] > R[1, 1] and R[0, 0] > R[2, 2]:
        s = math.sqrt(1.0 + R[0, 0] - R[1, 1] - R[2, 2]) * 2.0
        qw = (R[2, 1] - R[1, 2]) / s
        qx = 0.25 * s
        qy = (R[0, 1] + R[1, 0]) / s
        qz = (R[0, 2] + R[2, 0]) / s
    elif R[1, 1] > R[2, 2]:
        s = math.sqrt(1.0 + R[1, 1] - R[0, 0] - R[2, 2]) * 2.0
        qw = (R[0, 2] - R[2, 0]) / s
        qx = (R[0, 1] + R[1, 0]) / s
        qy = 0.25 * s
        qz = (R[1, 2] + R[2, 1]) / s
    else:
        s = math.sqrt(1.0 + R[2, 2] - R[0, 0] - R[1, 1]) * 2.0
        qw = (R[1, 0] - R[0, 1]) / s
        qx = (R[0, 2] + R[2, 0]) / s
        qy = (R[1, 2] + R[2, 1]) / s
        qz = 0.25 * s
    norm = math.sqrt(qx * qx + qy * qy + qz * qz + qw * qw)
    return (
        round(qx / norm, 6),
        round(qy / norm, 6),
        round(qz / norm, 6),
        round(qw / norm, 6),
    )


def rot_matrix_to_pitch_yaw_roll_deg(R: np.ndarray) -> tuple[float, float, float]:
    """Extract intuitive (pitch_x, yaw_y, roll_z) in degrees from Y-up rotation matrix."""
    sy = max(-1.0, min(1.0, float(-R[1, 2])))
    pitch = math.degrees(math.asin(sy))
    yaw = math.degrees(math.atan2(float(R[0, 2]), float(R[2, 2])))
    roll = math.degrees(math.atan2(float(R[1, 0]), float(R[1, 1])))
    return (round(pitch, 3), round(yaw, 3), round(roll, 3))


def rect_footprint(width_x: float, depth_z: float, grid_n: int = 5) -> np.ndarray:
    """Create a deterministic Y=0 rectangular base support footprint (N x 3)."""
    xs = np.linspace(-width_x * 0.5, width_x * 0.5, grid_n)
    zs = np.linspace(-depth_z * 0.5, depth_z * 0.5, grid_n)
    pts = []
    for ix, x in enumerate(xs):
        for iz, z in enumerate(zs):
            # Include perimeter + interior support grid
            if ix in (0, grid_n - 1) or iz in (0, grid_n - 1) or (ix == grid_n // 2 and iz == grid_n // 2):
                pts.append([x, 0.0, z])
    return np.asarray(pts, dtype=np.float64)


def extract_glb_base_footprint(glb_path: Path, band_m: float = 0.04, max_points: int = 64) -> np.ndarray:
    """Extract true bottom support contact points from a glTF 2.0 binary (.glb) asset."""
    doc, bin_blob, _ = read_glb_chunks(glb_path)
    all_pos = []
    for mesh in doc.get("meshes", []):
        for prim in mesh.get("primitives", []):
            attrs = prim.get("attributes", {})
            if "POSITION" in attrs:
                pos = _read_accessor(doc, bin_blob, attrs["POSITION"]).astype(np.float64)
                all_pos.append(pos)
    if not all_pos:
        raise ValueError(f"{glb_path.name}: no POSITION vertices found")
    verts = np.vstack(all_pos)
    y_min = float(verts[:, 1].min())
    base = verts[verts[:, 1] <= y_min + band_m].copy()
    # Ground local y relative to y_min
    base[:, 1] -= y_min
    if len(base) <= max_points:
        return base
    # Deterministic spatial angular + radial thinning so extreme corners are always preserved
    cx, cz = float(base[:, 0].mean()), float(base[:, 2].mean())
    dx, dz = base[:, 0] - cx, base[:, 2] - cz
    angles = np.arctan2(dz, dx)
    radii = np.hypot(dx, dz)
    selected = []
    bins = max(16, max_points // 2)
    edges = np.linspace(-math.pi, math.pi, bins + 1)
    for b in range(bins):
        mask = (angles >= edges[b]) & (angles < edges[b + 1])
        idxs = np.nonzero(mask)[0]
        if len(idxs) > 0:
            # Keep outermost support point in each angular sector + one inner point
            outer_idx = idxs[int(np.argmax(radii[idxs]))]
            selected.append(outer_idx)
            if len(idxs) > 2:
                med_idx = idxs[int(np.argsort(radii[idxs])[len(idxs) // 2])]
                selected.append(med_idx)
    uniq = sorted(set(selected))[:max_points]
    return base[uniq]


def evaluate_placement(
    prop_name: str,
    footprint_local: np.ndarray,
    pos_world: tuple[float, float, float],
    rot_matrix: np.ndarray,
    terrain: AlpineTerrain,
    *,
    max_allowed_sink_mm: float = 15.0,
    max_allowed_float_mm: float = 15.0,
    max_normal_err_deg: float = 2.0,
    min_contact_ratio: float = 0.50,
    contact_band_mm: float = 10.0,
) -> SettlingResult:
    """Independently validate ground contact clearances and tangent alignment for any 6-DoF pose."""
    pos = np.asarray(pos_world, dtype=np.float64)
    world_pts = (footprint_local @ rot_matrix.T) + pos[None, :]

    clearances_mm = np.empty(len(world_pts), dtype=np.float64)
    normals = np.empty((len(world_pts), 3), dtype=np.float64)
    for i, wp in enumerate(world_pts):
        ts = terrain.sample(float(wp[0]), float(wp[2]))
        clearances_mm[i] = (float(wp[1]) - ts.height) * 1000.0
        normals[i] = ts.normal

    center_sample = terrain.sample(float(pos[0]), float(pos[2]))
    mean_n = _normalize(normals.mean(axis=0))
    prop_up = _normalize(rot_matrix[:, 1])
    cos_err = max(-1.0, min(1.0, float(np.dot(prop_up, mean_n))))
    normal_err_deg = math.degrees(math.acos(cos_err))

    min_c = float(clearances_mm.min())
    max_c = float(clearances_mm.max())
    max_sink_mm = max(0.0, -min_c)
    max_float_mm = max(0.0, max_c)
    in_contact = np.abs(clearances_mm) <= contact_band_mm
    contact_ratio = float(np.mean(in_contact))

    reasons: list[str] = []
    if max_sink_mm > max_allowed_sink_mm:
        reasons.append(f"sunk/clipping {max_sink_mm:.2f} mm > {max_allowed_sink_mm:.2f} mm")
    if max_float_mm > max_allowed_float_mm:
        reasons.append(f"floating air-gap {max_float_mm:.2f} mm > {max_allowed_float_mm:.2f} mm")
    if normal_err_deg > max_normal_err_deg:
        reasons.append(f"normal misalignment {normal_err_deg:.2f} deg > {max_normal_err_deg:.2f} deg")
    if contact_ratio < min_contact_ratio:
        reasons.append(f"insufficient contact ratio {contact_ratio:.2f} < {min_contact_ratio:.2f}")

    return SettlingResult(
        prop_name=prop_name,
        terrain_slope_deg=round(center_sample.slope_deg, 3),
        pos_world=(round(float(pos[0]), 5), round(float(pos[1]), 5), round(float(pos[2]), 5)),
        rot_matrix=[[round(float(v), 6) for v in row] for row in rot_matrix],
        euler_pitch_yaw_roll_deg=rot_matrix_to_pitch_yaw_roll_deg(rot_matrix),
        quaternion_xyzw=rot_matrix_to_quaternion_xyzw(rot_matrix),
        terrain_normal=tuple(round(float(v), 6) for v in mean_n),
        prop_up=tuple(round(float(v), 6) for v in prop_up),
        normal_align_err_deg=round(normal_err_deg, 4),
        min_clearance_mm=round(min_c, 3),
        max_clearance_mm=round(max_c, 3),
        max_sink_mm=round(max_sink_mm, 3),
        max_float_mm=round(max_float_mm, 3),
        contact_ratio=round(contact_ratio, 4),
        passed=(len(reasons) == 0),
        failure_reasons=reasons,
    )


def settle_prop_6dof(
    prop_name: str,
    footprint_local: np.ndarray,
    x_world: float,
    z_world: float,
    yaw_deg: float,
    terrain: AlpineTerrain,
    *,
    iterations: int = 8,
    max_allowed_sink_mm: float = 15.0,
    max_allowed_float_mm: float = 15.0,
    max_normal_err_deg: float = 2.0,
) -> SettlingResult:
    """
    Offline 6-DoF rigid-body slope settling solver.

    Iteratively fits the support footprint's contact plane and world elevation against the
    underlying alpine heightfield so pitch, roll, and vertical elevation achieve exact tangent
    grounding (0.000 mm error on planar slopes 0..35 deg; minimal balanced residual on curved terrain).
    """
    yaw_rad = math.radians(yaw_deg)
    c_sample = terrain.sample(x_world, z_world)
    n_est = np.array(c_sample.normal, dtype=np.float64)
    R = build_tangent_rotation(n_est, yaw_rad)
    y_est = c_sample.height

    for _ in range(iterations):
        pos = np.array([x_world, y_est, z_world], dtype=np.float64)
        world_pts = (footprint_local @ R.T) + pos[None, :]
        # Sample true terrain height & normal beneath every support point
        h_terr = np.empty(len(world_pts), dtype=np.float64)
        n_terr = np.empty((len(world_pts), 3), dtype=np.float64)
        for i, wp in enumerate(world_pts):
            ts = terrain.sample(float(wp[0]), float(wp[2]))
            h_terr[i] = ts.height
            n_terr[i] = ts.normal

        # Least-squares best-fit plane y = a*(x-x0) + b*(z-z0) + c over support points
        dx = world_pts[:, 0] - x_world
        dz = world_pts[:, 2] - z_world
        A = np.column_stack([dx, dz, np.ones_like(dx)])
        coeffs, *_ = np.linalg.lstsq(A, h_terr, rcond=None)
        a_fit, b_fit, c_fit = float(coeffs[0]), float(coeffs[1]), float(coeffs[2])
        n_plane = _normalize(np.array([-a_fit, 1.0, -b_fit], dtype=np.float64))

        # Blend exact plane normal with footprint mean normal for stability
        n_mean = _normalize(n_terr.mean(axis=0))
        n_est = _normalize(0.75 * n_plane + 0.25 * n_mean)
        R = build_tangent_rotation(n_est, yaw_rad)

        # Recompute exact vertical elevation so max_sink and max_float are strictly balanced (minimax L_inf)
        world_pts_rot = (footprint_local @ R.T) + np.array([x_world, 0.0, z_world], dtype=np.float64)
        diffs = np.array(
            [terrain.sample(float(wp[0]), float(wp[2])).height - float(wp[1]) for wp in world_pts_rot],
            dtype=np.float64,
        )
        # Minimax center minimizes max(|clearance|) across all support points
        y_est = 0.5 * (float(diffs.min()) + float(diffs.max()))

    return evaluate_placement(
        prop_name,
        footprint_local,
        (x_world, y_est, z_world),
        R,
        terrain,
        max_allowed_sink_mm=max_allowed_sink_mm,
        max_allowed_float_mm=max_allowed_float_mm,
        max_normal_err_deg=max_normal_err_deg,
    )


def run_slope_sweep_and_negative_controls() -> dict[str, Any]:
    """
    Run the complete M100 offline 6-DoF slope settling benchmark + Wave 5A/5B GLB footprint check
    + mandatory anti-tautology negative controls.
    """
    angles_deg = [0.0, 5.0, 10.0, 15.0, 20.0, 25.0, 30.0, 35.0]
    alpine_prop_fp = rect_footprint(1.40, 1.10, grid_n=5)

    # 1. Exact 0..35 deg planar slope sweep (settled vs naive)
    planar_sweep = []
    for ang in angles_deg:
        terr = AlpineTerrain(slope_deg=ang, azimuth_deg=27.0, undulation_amp=0.0, base_height=12.6)
        settled = settle_prop_6dof(
            f"alpine_prop_slope_{int(ang)}deg",
            alpine_prop_fp,
            x_world=14.0,
            z_world=-9.5,
            yaw_deg=35.0,
            terrain=terr,
            max_allowed_sink_mm=2.0,
            max_allowed_float_mm=2.0,
            max_normal_err_deg=0.5,
        )
        # Naive flat placement at center terrain height (pitch=0, roll=0)
        c_h = terr.sample(14.0, -9.5).height
        naive_R = build_tangent_rotation(np.array([0.0, 1.0, 0.0]), math.radians(35.0))
        naive = evaluate_placement(
            f"naive_flat_slope_{int(ang)}deg",
            alpine_prop_fp,
            (14.0, c_h, -9.5),
            naive_R,
            terr,
            max_allowed_sink_mm=2.0,
            max_allowed_float_mm=2.0,
            max_normal_err_deg=0.5,
        )
        planar_sweep.append(
            {
                "slope_deg": ang,
                "settled": dataclasses.asdict(settled),
                "naive": dataclasses.asdict(naive),
            }
        )

    # 2. Curved non-planar alpine ridge settling (realistic compound terrain curvature)
    curved_terrain = AlpineTerrain(slope_deg=24.0, azimuth_deg=42.0, undulation_amp=0.14, undulation_freq=0.22, base_height=18.0)
    curved_settled = settle_prop_6dof(
        "alpine_boulder_curved_ridge_24deg",
        alpine_prop_fp,
        x_world=6.2,
        z_world=4.8,
        yaw_deg=18.0,
        terrain=curved_terrain,
        max_allowed_sink_mm=15.0,
        max_allowed_float_mm=15.0,
        max_normal_err_deg=2.0,
    )
    c_h_curv = curved_terrain.sample(6.2, 4.8).height
    naive_curv = evaluate_placement(
        "naive_flat_curved_ridge_24deg",
        alpine_prop_fp,
        (6.2, c_h_curv, 4.8),
        build_tangent_rotation(np.array([0.0, 1.0, 0.0]), math.radians(18.0)),
        curved_terrain,
        max_allowed_sink_mm=15.0,
        max_allowed_float_mm=15.0,
        max_normal_err_deg=2.0,
    )
    clip_reduction_pct = (
        (1.0 - (curved_settled.max_sink_mm / max(naive_curv.max_sink_mm, 1e-6))) * 100.0
    )

    # 3. Real Wave 5A/5B GLB footprint settling on representative regional slopes (0..18 deg)
    glb_settling = []
    region_slopes = {
        "m94_jingdezhen_dragon_kiln_chimney.glb": 6.0,
        "m94_lushan_white_deer_stone_gate.glb": 16.0,
        "m94_yellow_crane_bronze_bell_tower.glb": 12.0,
        "m96_bianhe_double_sluice_winch.glb": 3.0,
        "m96_cangzhou_salt_granary_tower.glb": 4.0,
        "m96_luzhou_tea_horse_relay_arch.glb": 10.0,
        "m96_zigong_zhuotong_salt_derrick.glb": 18.0,
    }
    for fn, base in sorted(WAVE5_BEFORE_BASELINE.items()):
        glb_path = REPO_ROOT / base["rel_path"]
        fp = extract_glb_base_footprint(glb_path, band_m=0.005, max_points=64)
        ang = region_slopes.get(fn, 10.0)
        terr = AlpineTerrain(slope_deg=ang, azimuth_deg=15.0, undulation_amp=0.0, base_height=8.0)
        res = settle_prop_6dof(
            fn,
            fp,
            x_world=0.0,
            z_world=0.0,
            yaw_deg=12.0,
            terrain=terr,
            max_allowed_sink_mm=5.0,
            max_allowed_float_mm=5.0,
            max_normal_err_deg=1.0,
        )
        glb_settling.append(
            {
                "file": fn,
                "footprint_pts": int(len(fp)),
                "slope_deg": ang,
                "result": dataclasses.asdict(res),
            }
        )

    # 4. Mandatory Anti-Tautology Negative Controls (MUST FAIL validation!)
    nc_terr = AlpineTerrain(slope_deg=25.0, azimuth_deg=0.0, undulation_amp=0.0, base_height=5.0)
    good_pose = settle_prop_6dof("nc_base", alpine_prop_fp, 0.0, 0.0, 0.0, nc_terr)

    # NC-1: Floating prop (+85 mm above slope despite perfect tangent rotation)
    nc_floating = evaluate_placement(
        "neg_ctrl_floating_85mm",
        alpine_prop_fp,
        (good_pose.pos_world[0], good_pose.pos_world[1] + 0.085, good_pose.pos_world[2]),
        np.asarray(good_pose.rot_matrix, dtype=np.float64),
        nc_terr,
        max_allowed_sink_mm=2.0,
        max_allowed_float_mm=2.0,
        max_normal_err_deg=0.5,
    )
    # NC-2: Unsettled flat prop on 25-deg slope (massive uphill sink + downhill float)
    nc_unsettled = evaluate_placement(
        "neg_ctrl_unsettled_flat_25deg",
        alpine_prop_fp,
        (0.0, nc_terr.sample(0.0, 0.0).height, 0.0),
        np.eye(3, dtype=np.float64),
        nc_terr,
        max_allowed_sink_mm=2.0,
        max_allowed_float_mm=2.0,
        max_normal_err_deg=0.5,
    )
    # NC-3: Sunk/buried prop (-65 mm below slope)
    nc_sunk = evaluate_placement(
        "neg_ctrl_sunk_65mm",
        alpine_prop_fp,
        (good_pose.pos_world[0], good_pose.pos_world[1] - 0.065, good_pose.pos_world[2]),
        np.asarray(good_pose.rot_matrix, dtype=np.float64),
        nc_terr,
        max_allowed_sink_mm=2.0,
        max_allowed_float_mm=2.0,
        max_normal_err_deg=0.5,
    )

    neg_controls = [
        {"case": "floating_85mm", "caught": (not nc_floating.passed), "result": dataclasses.asdict(nc_floating)},
        {"case": "unsettled_flat_25deg", "caught": (not nc_unsettled.passed), "result": dataclasses.asdict(nc_unsettled)},
        {"case": "sunk_65mm", "caught": (not nc_sunk.passed), "result": dataclasses.asdict(nc_sunk)},
    ]

    all_planar_pass = all(row["settled"]["passed"] for row in planar_sweep)
    all_glb_pass = all(row["result"]["passed"] for row in glb_settling)
    all_nc_caught = all(nc["caught"] for nc in neg_controls)

    return {
        "all_pass": bool(all_planar_pass and curved_settled.passed and all_glb_pass and all_nc_caught),
        "planar_sweep": planar_sweep,
        "curved_alpine_test": {
            "settled": dataclasses.asdict(curved_settled),
            "naive": dataclasses.asdict(naive_curv),
            "clip_reduction_pct": round(clip_reduction_pct, 2),
        },
        "glb_settling": glb_settling,
        "negative_controls": neg_controls,
    }


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="M100 Offline 6-DoF Alpine Slope Prop-Settling Validator")
    parser.add_argument("--json-out", type=str, default="", help="Optional JSON report path")
    args = parser.parse_args(argv)

    report = run_slope_sweep_and_negative_controls()
    print("[m100_slope_settle] Offline 6-DoF Alpine Slope Settling Sweep (0..35 deg):")
    for row in report["planar_sweep"]:
        s = row["settled"]
        n = row["naive"]
        print(
            f"  slope={row['slope_deg']:4.1f} deg | "
            f"NAIVE sink={n['max_sink_mm']:6.1f}mm float={n['max_float_mm']:6.1f}mm err={n['normal_align_err_deg']:4.1f}deg -> "
            f"SETTLED sink={s['max_sink_mm']:5.2f}mm float={s['max_float_mm']:5.2f}mm err={s['normal_align_err_deg']:4.2f}deg [{'PASS' if s['passed'] else 'FAIL'}]"
        )
    ct = report["curved_alpine_test"]
    print(
        f"  curved_ridge_24deg | NAIVE sink={ct['naive']['max_sink_mm']:.1f}mm -> "
        f"SETTLED sink={ct['settled']['max_sink_mm']:.2f}mm (clip reduction {ct['clip_reduction_pct']:.1f}%) "
        f"[{'PASS' if ct['settled']['passed'] else 'FAIL'}]"
    )
    print("[m100_slope_settle] Negative Controls (anti-tautology, MUST catch):")
    for nc in report["negative_controls"]:
        r = nc["result"]
        print(
            f"  [{'CAUGHT' if nc['caught'] else 'MISSED'}] {nc['case']:24s} | "
            f"sink={r['max_sink_mm']:.1f}mm float={r['max_float_mm']:.1f}mm err={r['normal_align_err_deg']:.1f}deg | "
            f"reasons={'; '.join(r['failure_reasons'])}"
        )

    if args.json_out:
        out_p = Path(args.json_out)
        out_p.parent.mkdir(parents=True, exist_ok=True)
        out_p.write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")

    return 0 if report["all_pass"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
