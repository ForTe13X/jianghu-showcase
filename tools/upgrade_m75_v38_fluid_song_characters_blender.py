#!/usr/bin/env python3
"""M75 — Survival-Lab `v38` + `SOTA_CHARGEN_V2` Fluid 3-Rocker Biomechanical Upgrade
for ALL 6 Northern Song 27-Joint + 10-FACS HM08 Character GLBs (Parallel Blender 5.3.0).

Upgrades all 6 Northern Song character GLBs IN-PLACE under `rust/assets/models/m38_chars/`:
  - `song_hero_xingzhe_27j.glb`    (179.0 cm, Male)
  - `song_heroine_linwan_27j.glb`  (162.5 cm, Female)
  - `song_scholar_su_27j.glb`      (176.0 cm, Male)
  - `song_merchant_zhang_27j.glb`  (171.5 cm, Male)
  - `song_constable_zhan_27j.glb`  (183.0 cm, Male)
  - `song_warlord_hu_27j.glb`      (191.0 cm, Male)

Preserves 100% of their Song Dynasty historical geometry, packed PBR woven-silk/armor textures,
skin weights, tangents, AND all 10 FACS facial morph targets (`export_morph=True`), while replacing
the legacy animations with 6 biomechanically calibrated `30 fps` NLA clips (`0..=5`):
  - Clip 0: `Idle_Relaxed` (96f / 3.20s) — Asymmetric contrapposto stance (+11 deg relaxed knee,
            +4.2 deg stance knee, +3.6 deg pelvic obliquity, breathing, clavicle lift, gaze)
  - Clip 1: `Walk_Natural` (36f / 1.20s) — Perry & Burnfield 3-Rocker Clinical Gait:
            double-peaked knee flexion (16.5 deg loading / 62.2 deg swing), dorsiflexed heel-strike
            (-10.5 deg) -> plantarflexed toe-off (+21.0 deg), -32.0 deg MTP forefoot toe roll,
            opposing pelvis/thorax counter-twist (r = -1.000), phase-lagged arm/wrist swing,
            and SOTA_CHARGEN_V2 rest-foot yaw cancellation (zero duck-foot splay!)
  - Clip 2: `Run_Strut_Fluid` (Hero/Constable/Warlord) / `Converse_Natural` (Lin Wan/Scholar/Merchant)
  - Clip 3: `Martial_Wuxia_Flow` (Hero/Constable/Warlord) / `Work_Tending` (Lin Wan/Scholar/Merchant)
  - Clip 4: `Warm_Bow_Greeting` (Hero) / `Sit_Table` (Citizens & Warriors — 84 deg natural seated fold)
  - Clip 5: `Climb_Stairs` (40f / 1.33s) — High-knee alpine stair climb (-54 deg thigh, +76 deg shin,
            -14 deg dorsiflexed riser clearance, +13 deg forward mountain-ascent lean!)

Run:
  python tools/upgrade_m75_v38_fluid_song_characters_blender.py
"""
from __future__ import annotations

import json
import math
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent
MODELS_DIR = REPO_ROOT / "rust" / "assets" / "models" / "m38_chars"
BLENDER_EXE = Path(r"E:\Tools\blender\blender-5.3.0-windows-x64\blender.exe")
TELEMETRY_JSON = MODELS_DIR / "m75_v38_biomech_telemetry.json"

CHARACTERS: list[dict[str, Any]] = [
    {"stem": "song_hero_xingzhe_27j", "is_male": True, "is_martial": True, "is_hero": True, "height_m": 1.790, "natural_stride_m": 1.43},
    {"stem": "song_heroine_linwan_27j", "is_male": False, "is_martial": False, "is_hero": False, "height_m": 1.625, "natural_stride_m": 1.32},
    {"stem": "song_scholar_su_27j", "is_male": True, "is_martial": False, "is_hero": False, "height_m": 1.760, "natural_stride_m": 1.40},
    {"stem": "song_merchant_zhang_27j", "is_male": True, "is_martial": False, "is_hero": False, "height_m": 1.715, "natural_stride_m": 1.37},
    {"stem": "song_constable_zhan_27j", "is_male": True, "is_martial": True, "is_hero": False, "height_m": 1.830, "natural_stride_m": 1.46},
    {"stem": "song_warlord_hu_27j", "is_male": True, "is_martial": True, "is_hero": False, "height_m": 1.910, "natural_stride_m": 1.50},
]

UNIFIED_BONES = [
    "Hips", "Spine", "Chest", "Neck", "Head", "Eye.L", "Eye.R",
    "L_Shoulder", "L_UpperArm", "L_Forearm", "L_Hand", "L_Fingers", "L_Thumb",
    "R_Shoulder", "R_UpperArm", "R_Forearm", "R_Hand", "R_Fingers", "R_Thumb",
    "L_Thigh", "L_Shin", "L_Foot", "L_Toe",
    "R_Thigh", "R_Shin", "R_Foot", "R_Toe",
]


def _periodic_cubic_hermite(phase: float, knots: list[tuple[float, float]]) -> float:
    """Smooth C1 periodic Catmull-Rom spline over phase in [0, 1)."""
    u = phase % 1.0
    n = len(knots)
    i = n - 1
    for k in range(n):
        t0 = knots[k][0]
        t1 = knots[(k + 1) % n][0] if k + 1 < n else knots[0][0] + 1.0
        u_cmp = u if u >= knots[0][0] else u + 1.0
        if t0 <= u_cmp <= t1:
            i = k
            break
    im1 = (i - 1) % n
    ip1 = (i + 1) % n
    ip2 = (i + 2) % n

    t_i = knots[i][0]
    t_ip1 = knots[ip1][0] + (1.0 if ip1 == 0 else 0.0)
    t_im1 = knots[im1][0] - (1.0 if i == 0 else 0.0)
    t_ip2 = knots[ip2][0] + (1.0 if ip2 <= i else 0.0)

    y_im1, y_i, y_ip1, y_ip2 = knots[im1][1], knots[i][1], knots[ip1][1], knots[ip2][1]
    u_eff = u if u >= t_i else u + 1.0
    dt = max(1e-6, t_ip1 - t_i)
    s = max(0.0, min(1.0, (u_eff - t_i) / dt))

    m0 = (y_ip1 - y_im1) / max(1e-6, t_ip1 - t_im1)
    m1 = (y_ip2 - y_i) / max(1e-6, t_ip2 - t_i)

    s2 = s * s
    s3 = s2 * s
    h00 = 2.0 * s3 - 3.0 * s2 + 1.0
    h10 = s3 - 2.0 * s2 + s
    h01 = -2.0 * s3 + 3.0 * s2
    h11 = s3 - s2
    return h00 * y_i + h10 * dt * m0 + h01 * y_ip1 + h11 * dt * m1


# Perry & Burnfield Clinical Human Gait Curves (phase 0.0 = Heel Strike, 0.50 = Opposite Heel Strike)
WALK_THIGH_KNOTS = [
    (0.00, -25.0),  # Heel strike: thigh forward
    (0.12, -16.0),  # Loading response
    (0.28,  +1.0),  # Midstance passing vertical
    (0.45, +17.5),  # Terminal stance hip extension
    (0.56, +12.5),  # Pre-swing push-off
    (0.72, -14.0),  # Mid-swing forward drive
    (0.88, -28.5),  # Terminal swing reach
]

WALK_SHIN_KNOTS = [
    (0.00,  +6.5),  # Heel strike: poised unlocked knee (never stiff 0 deg peg-leg!)
    (0.10, +16.5),  # Peak 1: loading-response shock absorption
    (0.28,  +4.5),  # Midstance controlled extension
    (0.45,  +8.0),  # Terminal stance knee unlock
    (0.60, +38.0),  # Pre-swing initiation
    (0.74, +62.2),  # Peak 2: supple mid-swing clearance!
    (0.89, +19.0),  # Terminal swing deceleration
]

WALK_FOOT_KNOTS = [
    (0.00, -10.5),  # Rocker 1: dorsiflexed heel-strike (toes up!)
    (0.09,  +5.0),  # Foot flat controlled plantarflexion
    (0.28,  -3.0),  # Rocker 2: midstance tibial progression
    (0.46,  -8.5),  # Heel-rise dorsiflexion before push-off
    (0.58, +21.0),  # Rocker 3: vigorous plantarflexed push-off (toe-off!)
    (0.74,  -6.5),  # Mid-swing dorsiflexion clearance
    (0.90,  -8.0),  # Pre-heel-strike cocked ankle
]

WALK_TOE_KNOTS = [
    (0.00,  -3.0),
    (0.15,   0.0),
    (0.36,  -2.0),
    (0.52, -26.0),  # Heel lifts -> strong metatarsal roll!
    (0.60, -32.0),  # Peak MTP toe-off bend!
    (0.72,  -4.0),
    (0.88,  -2.0),
]

# Athletic Wuxia Run / Strut Curves (energetic sprint / brisk patrol)
RUN_THIGH_KNOTS = [
    (0.00, -34.0),
    (0.14, -18.0),
    (0.30,  +5.0),
    (0.48, +24.0),
    (0.62, +10.0),
    (0.76, -24.0),
    (0.90, -38.0),
]

RUN_SHIN_KNOTS = [
    (0.00, +10.5),
    (0.12, +24.0),
    (0.30,  +8.5),
    (0.48, +14.0),
    (0.64, +54.0),
    (0.76, +74.0),
    (0.90, +24.0),
]

RUN_FOOT_KNOTS = [
    (0.00, -12.0),
    (0.10,  +6.0),
    (0.30,  -4.0),
    (0.52, +24.0),
    (0.76,  -9.0),
]

# Steep Mountain Stone Stair Ascent Curves (`Mount Tai 18-Bends`, `Huashan`, `Emei`, `Winehouse 2F`)
CLIMB_THIGH_KNOTS = [
    (0.00, -48.0),
    (0.18, -32.0),
    (0.38,  -7.0),
    (0.54,  +7.0),
    (0.74, -36.0),
    (0.88, -54.0),
]

CLIMB_SHIN_KNOTS = [
    (0.00, +52.0),
    (0.20, +32.0),
    (0.42,  +8.0),
    (0.60, +36.0),
    (0.76, +76.0),
    (0.90, +60.0),
]

CLIMB_FOOT_KNOTS = [
    (0.00,  -6.0),
    (0.22,  -8.0),
    (0.48, +18.0),
    (0.74, -14.0),
    (0.90,  -9.0),
]

CLIMB_TOE_KNOTS = [
    (0.00,  -2.0),
    (0.30,  -4.0),
    (0.50, -24.0),
    (0.75,  -4.0),
]


def _run_blender_worker(stem: str) -> None:
    import bpy
    from mathutils import Euler, Matrix, Quaternion, Vector

    spec = next(c for c in CHARACTERS if c["stem"] == stem)
    is_male = spec["is_male"]
    is_martial = spec["is_martial"]
    is_hero = spec["is_hero"]
    glb_path = MODELS_DIR / f"{stem}.glb"
    assert glb_path.exists(), f"Missing {glb_path}"

    def _char_rot_to_bone_quat(rest_mat3: Matrix, rx_deg: float, ry_deg: float, rz_deg: float) -> Quaternion:
        r_char = Euler((math.radians(rx_deg), math.radians(ry_deg), math.radians(rz_deg)), "XYZ").to_matrix()
        return (rest_mat3.transposed() @ r_char @ rest_mat3).to_quaternion()

    def _axis_angle_bone_quat(rest_mat3: Matrix, axis_char: Vector, deg: float) -> Quaternion:
        if abs(deg) < 1e-4 or axis_char.length < 1e-6:
            return Quaternion((1.0, 0.0, 0.0, 0.0))
        ax_local = (rest_mat3.transposed() @ axis_char.normalized()).normalized()
        return Quaternion(ax_local, math.radians(deg))

    def _compute_hand_curl_axes(arm_obj: bpy.types.Object) -> dict[str, Vector]:
        axes: dict[str, Vector] = {}
        for side, sgn in (("L", +1.0), ("R", -1.0)):
            b_fing = arm_obj.data.bones[f"{side}_Fingers"]
            fwd = (b_fing.tail_local - b_fing.head_local).normalized()
            palm_in = Vector((-sgn * 0.55, 0.78, -0.28)).normalized()
            curl_ax = fwd.cross(palm_in)
            if curl_ax.length < 1e-4:
                curl_ax = Vector((1.0, 0.0, 0.0))
            axes[f"{side}_Fingers"] = curl_ax.normalized()
            axes[f"{side}_Thumb"] = (curl_ax.normalized() * 0.55 + Vector((0.0, 0.0, sgn * 0.72))).normalized()
        return axes

    def _compute_rest_foot_yaw_deg(arm_obj: bpy.types.Object) -> tuple[float, float]:
        """SOTA_CHARGEN_V2 dynamic A-pose foot-turnout measurement so standing/walking never duck-foot splays."""
        out = []
        for bname in ("L_Foot", "R_Foot"):
            b = arm_obj.data.bones[bname]
            d = (b.tail_local - b.head_local)
            # Character faces -Y, +X is left
            yaw = math.degrees(math.atan2(d.x, -d.y)) if (abs(d.x) + abs(d.y)) > 1e-5 else 0.0
            out.append(yaw)
        return out[0], out[1]

    def eval_pose(clip_name: str, phase: float, rest_lyaw: float, rest_ryaw: float) -> tuple[dict[str, list[float]], dict[str, float], Vector]:
        w = (phase % 1.0) * math.tau
        s1, c1 = math.sin(w), math.cos(w)
        s2, c2 = math.sin(2.0 * w), math.cos(2.0 * w)

        arm_down = 33.5 if is_male else 34.5
        elb_ext = 34.0
        leg_in = 3.2 if is_male else 3.6

        # SOTA_CHARGEN_V2 exact foot turnout cancellation (locks to natural ±6.0 deg standing / ±4.0 deg walking)
        stand_lyaw = (+6.0 - rest_lyaw) * 0.65
        stand_ryaw = (-6.0 - rest_ryaw) * 0.65
        walk_lyaw = (+4.0 - rest_lyaw) * 0.65
        walk_ryaw = (-4.0 - rest_ryaw) * 0.65

        rot: dict[str, list[float]] = {b: [0.0, 0.0, 0.0] for b in UNIFIED_BONES}
        rot["L_Shoulder"] = [0.0, +2.0, 0.0]
        rot["R_Shoulder"] = [0.0, -2.0, 0.0]
        rot["L_UpperArm"] = [-2.0, +arm_down, +2.0]
        rot["R_UpperArm"] = [-2.0, -arm_down, -2.0]
        rot["L_Forearm"] = [elb_ext - 14.0, +2.0, 0.0]
        rot["R_Forearm"] = [elb_ext - 14.0, -2.0, 0.0]
        rot["L_Hand"] = [+3.0, +2.0, 0.0]
        rot["R_Hand"] = [+3.0, -2.0, 0.0]
        rot["L_Thigh"] = [0.0, +leg_in, -2.0]
        rot["R_Thigh"] = [0.0, -leg_in, +2.0]
        rot["L_Shin"] = [+4.2, 0.0, 0.0]
        rot["R_Shin"] = [+4.2, 0.0, 0.0]
        rot["L_Foot"] = [-1.5, -leg_in * 0.7, stand_lyaw]
        rot["R_Foot"] = [-1.5, +leg_in * 0.7, stand_ryaw]
        rot["L_Toe"] = [0.0, 0.0, 0.0]
        rot["R_Toe"] = [0.0, 0.0, 0.0]
        curls = {"L_Fingers": 36.0, "R_Fingers": 38.0, "L_Thumb": 20.0, "R_Thumb": 20.0}
        hips_loc = Vector((0.0, 0.0, 0.0))

        if clip_name == "Idle_Relaxed":
            breath = math.sin(2.0 * w)
            sway = math.sin(w)
            glance = math.sin(w - 0.55) + 0.35 * math.sin(2.0 * w + 0.4)
            hips_loc = Vector((-0.022 + 0.008 * sway, 0.004 * breath, 0.0))
            rot["Hips"] = [-1.0 + 0.4 * breath, +3.6 + 0.8 * sway, -3.0 + 0.9 * sway]
            rot["Spine"] = [+0.8 - 0.7 * breath, -2.0 - 0.4 * sway, +1.8 - 0.4 * sway]
            rot["Chest"] = [+1.4 + 1.3 * breath, -1.6 - 0.4 * sway, +2.2 - 0.4 * sway]
            rot["Neck"] = [-0.6 - 0.4 * breath, +0.4 * sway, +2.5 * glance]
            rot["Head"] = [-0.8 - 0.7 * breath + 0.9 * c1, +1.4 * sway, +5.2 * glance]
            rot["Eye.L"] = [0.0, 0.0, +4.0 * math.sin(2.0 * w + 0.3)]
            rot["Eye.R"] = [0.0, 0.0, +4.0 * math.sin(2.0 * w + 0.3)]
            rot["L_Shoulder"] = [-0.5 * breath, +2.2 - 1.0 * breath, -0.8]
            rot["R_Shoulder"] = [-0.5 * breath, -1.8 + 1.0 * breath, +1.2]
            rot["L_UpperArm"] = [-2.5 + 1.4 * sway, +(arm_down - 0.5), +2.5]
            rot["R_UpperArm"] = [-6.0 - 1.2 * sway, -(arm_down - 0.5), -3.0]
            rot["L_Forearm"] = [elb_ext - 15.0 - 2.0 * breath, +2.5, 0.0]
            rot["R_Forearm"] = [elb_ext - 21.0 - 2.4 * sway, -2.5, 0.0]
            # Supple asymmetric contrapposto legs (zero knock-knee, zero peg-leg lock!)
            rot["L_Thigh"] = [-7.0 - 1.0 * sway, +(leg_in - 1.4), -3.2]
            rot["L_Shin"] = [+11.5 + 1.4 * sway, 0.0, 0.0]
            rot["L_Foot"] = [-3.4, -(leg_in - 1.4), stand_lyaw + 2.0]
            rot["R_Thigh"] = [+1.0, -(leg_in + 1.0), +1.8]
            rot["R_Shin"] = [+4.2, 0.0, 0.0]
            rot["R_Foot"] = [-1.8, +(leg_in + 1.0), stand_ryaw]

        elif clip_name == "Walk_Natural":
            p_l = phase % 1.0
            p_r = (phase + 0.5) % 1.0
            l_th = _periodic_cubic_hermite(p_l, WALK_THIGH_KNOTS)
            r_th = _periodic_cubic_hermite(p_r, WALK_THIGH_KNOTS)
            l_sh = _periodic_cubic_hermite(p_l, WALK_SHIN_KNOTS)
            r_sh = _periodic_cubic_hermite(p_r, WALK_SHIN_KNOTS)
            l_ft = _periodic_cubic_hermite(p_l, WALK_FOOT_KNOTS)
            r_ft = _periodic_cubic_hermite(p_r, WALK_FOOT_KNOTS)
            l_to = _periodic_cubic_hermite(p_l, WALK_TOE_KNOTS)
            r_to = _periodic_cubic_hermite(p_r, WALK_TOE_KNOTS)

            hips_loc = Vector((0.022 * s1, 0.0, 0.0))
            pelvis_obliq = -3.8 * s1
            pelvis_yaw = -6.5 * c1
            rot["Hips"] = [+2.2 + 1.0 * c2, pelvis_obliq, pelvis_yaw]
            rot["Spine"] = [+1.4 - 0.5 * c2, -pelvis_obliq * 0.52, +3.6 * c1]
            rot["Chest"] = [+1.8 - 0.6 * c2, -pelvis_obliq * 0.48, +5.2 * c1]
            rot["Neck"] = [-1.4, +0.4 * s1, -1.8 * c1]
            rot["Head"] = [-1.6 + 0.7 * c2, +0.5 * s1, -1.4 * c1]

            rot["L_Thigh"] = [l_th, +leg_in + 0.7 * s1, -1.5]
            rot["R_Thigh"] = [r_th, -leg_in + 0.7 * s1, +1.5]
            rot["L_Shin"] = [l_sh, 0.0, 0.0]
            rot["R_Shin"] = [r_sh, 0.0, 0.0]
            rot["L_Foot"] = [l_ft, -leg_in * 0.6, walk_lyaw]
            rot["R_Foot"] = [r_ft, +leg_in * 0.6, walk_ryaw]
            rot["L_Toe"] = [l_to, 0.0, 0.0]
            rot["R_Toe"] = [r_to, 0.0, 0.0]

            c_arm = math.cos(((phase - 0.04) % 1.0) * math.tau)
            c_fore = math.cos(((phase - 0.13) % 1.0) * math.tau)
            c_wrist = math.cos(((phase - 0.19) % 1.0) * math.tau)

            rot["L_Shoulder"] = [+1.5 * c_arm, +2.0 - 1.0 * s1, +3.2 * c_arm]
            rot["R_Shoulder"] = [-1.5 * c_arm, -2.0 - 1.0 * s1, +3.2 * c_arm]
            amp_arm = 21.0 if is_male else 19.0
            rot["L_UpperArm"] = [+amp_arm * c_arm - 2.0, +(arm_down - 2.5), +1.5 + 2.5 * c_arm]
            rot["R_UpperArm"] = [-amp_arm * c_arm - 2.0, -(arm_down - 2.5), -1.5 + 2.5 * c_arm]
            l_elb = 14.0 + 18.0 * max(0.0, -c_fore) + 4.0 * max(0.0, c_fore)
            r_elb = 14.0 + 18.0 * max(0.0, +c_fore) + 4.0 * max(0.0, -c_fore)
            rot["L_Forearm"] = [elb_ext - l_elb, +2.5, -18.0]
            rot["R_Forearm"] = [elb_ext - r_elb, -2.5, +18.0]
            rot["L_Hand"] = [+2.5 + 7.5 * c_wrist, +1.5, -14.0]
            rot["R_Hand"] = [+2.5 - 7.5 * c_wrist, -1.5, +14.0]
            curls = {"L_Fingers": 48.0, "R_Fingers": 48.0, "L_Thumb": 22.0, "R_Thumb": 22.0}

        elif clip_name == "Run_Strut_Fluid":
            p_l = phase % 1.0
            p_r = (phase + 0.5) % 1.0
            hips_loc = Vector((0.025 * s1, 0.0, 0.0))
            pelvis_obliq = -4.5 * s1
            rot["Hips"] = [+5.0 + 1.4 * c2, pelvis_obliq, -8.5 * c1]
            rot["Spine"] = [+4.5 - 0.6 * c2, -pelvis_obliq * 0.52, +4.8 * c1]
            rot["Chest"] = [+4.2 - 0.6 * c2, -pelvis_obliq * 0.48, +7.2 * c1]
            rot["Neck"] = [-3.5, 0.0, -2.5 * c1]
            rot["Head"] = [-4.0 + 0.8 * c2, 0.0, -2.0 * c1]

            rot["L_Thigh"] = [_periodic_cubic_hermite(p_l, RUN_THIGH_KNOTS), +leg_in, -1.5]
            rot["R_Thigh"] = [_periodic_cubic_hermite(p_r, RUN_THIGH_KNOTS), -leg_in, +1.5]
            rot["L_Shin"] = [_periodic_cubic_hermite(p_l, RUN_SHIN_KNOTS), 0.0, 0.0]
            rot["R_Shin"] = [_periodic_cubic_hermite(p_r, RUN_SHIN_KNOTS), 0.0, 0.0]
            rot["L_Foot"] = [_periodic_cubic_hermite(p_l, RUN_FOOT_KNOTS), -leg_in * 0.5, walk_lyaw]
            rot["R_Foot"] = [_periodic_cubic_hermite(p_r, RUN_FOOT_KNOTS), +leg_in * 0.5, walk_ryaw]
            rot["L_Toe"] = [_periodic_cubic_hermite(p_l, WALK_TOE_KNOTS), 0.0, 0.0]
            rot["R_Toe"] = [_periodic_cubic_hermite(p_r, WALK_TOE_KNOTS), 0.0, 0.0]

            c_arm = math.cos(((phase - 0.04) % 1.0) * math.tau)
            c_fore = math.cos(((phase - 0.12) % 1.0) * math.tau)
            rot["L_Shoulder"] = [+2.5 * c_arm, +2.0, +4.5 * c_arm]
            rot["R_Shoulder"] = [-2.5 * c_arm, -2.0, +4.5 * c_arm]
            rot["L_UpperArm"] = [+32.0 * c_arm - 10.0, +(arm_down - 4.0), +2.0]
            rot["R_UpperArm"] = [-32.0 * c_arm - 10.0, -(arm_down - 4.0), -2.0]
            rot["L_Forearm"] = [elb_ext - (48.0 + 22.0 * max(0.0, -c_fore)), +2.5, -22.0]
            rot["R_Forearm"] = [elb_ext - (48.0 + 22.0 * max(0.0, +c_fore)), -2.5, +22.0]
            rot["L_Hand"] = [+3.0 + 8.0 * c_fore, +1.5, -14.0]
            rot["R_Hand"] = [+3.0 - 8.0 * c_fore, -1.5, +14.0]
            curls = {"L_Fingers": 62.0, "R_Fingers": 62.0, "L_Thumb": 28.0, "R_Thumb": 28.0}

        elif clip_name == "Martial_Wuxia_Flow":
            # Grounded Northern Song martial stance with flowing Tai-Chi / sword-arts spiral!
            fl = math.sin(w)
            fl2 = math.sin(w - 0.65)
            hips_loc = Vector((0.035 * fl, -0.025, -0.045))
            rot["Hips"] = [+3.5, +2.4 * fl, -12.0 * fl]
            rot["Spine"] = [+3.0, -1.8 * fl, +8.0 * fl]
            rot["Chest"] = [+2.8, -1.4 * fl, +14.0 * fl]
            rot["Neck"] = [-2.0, 0.0, -5.0 * fl]
            rot["Head"] = [-2.2, +1.5 * fl, -6.0 * fl]
            rot["L_Shoulder"] = [-2.5, +2.2, +3.5 * fl]
            rot["R_Shoulder"] = [-3.0, -2.2, -3.5 * fl]
            rot["R_UpperArm"] = [-36.0 - 16.0 * fl, -(arm_down - 4.0), +22.0 + 8.0 * fl]
            rot["R_Forearm"] = [elb_ext - 54.0 - 14.0 * fl2, -16.0, +16.0]
            rot["R_Hand"] = [-6.0 + 12.0 * fl2, -6.0, +8.0]
            rot["L_UpperArm"] = [-22.0 + 12.0 * fl, +(arm_down - 3.0), -18.0 - 6.0 * fl]
            rot["L_Forearm"] = [elb_ext - 52.0 + 12.0 * fl2, +16.0, -16.0]
            rot["L_Hand"] = [-4.0 - 10.0 * fl2, +6.0, -8.0]
            rot["L_Thigh"] = [-22.0 - 5.0 * fl, +6.5, -6.0]
            rot["L_Shin"] = [+28.0 + 6.0 * fl, 0.0, 0.0]
            rot["L_Foot"] = [-6.0, -5.0, stand_lyaw + 4.0]
            rot["R_Thigh"] = [-14.0 + 5.0 * fl, -6.5, +6.0]
            rot["R_Shin"] = [+20.0 - 5.0 * fl, 0.0, 0.0]
            rot["R_Foot"] = [-5.0, +5.0, stand_ryaw - 4.0]
            curls = {"L_Fingers": 32.0, "R_Fingers": 68.0, "L_Thumb": 18.0, "R_Thumb": 30.0}

        elif clip_name == "Converse_Natural":
            g1 = math.sin(w)
            g2 = math.sin(w - 0.55)
            nod = math.sin(2.0 * w + 0.3)
            hips_loc = Vector((-0.020 + 0.007 * g1, 0.0, 0.0))
            rot["Hips"] = [-1.0, +3.2 + 0.8 * g1, -4.0 + 1.1 * g1]
            rot["Spine"] = [+1.0, -1.8, +2.4 + 0.8 * g1]
            rot["Chest"] = [+1.2 + 1.2 * g1, -1.4, +3.6 + 2.0 * g1]
            rot["Neck"] = [-0.5 + 1.0 * nod, +1.0 * g2, +2.0 * g1]
            rot["Head"] = [-1.2 + 3.2 * nod, +2.6 * c1, +4.8 * g1]
            rot["L_Shoulder"] = [-0.8, +2.2, -1.0]
            rot["R_Shoulder"] = [-1.8 - 1.0 * g1, -2.0, +2.0 * g1]
            rot["R_UpperArm"] = [-26.0 - 7.0 * g1, -(arm_down + 1.0), +24.0 + 4.0 * g1]
            rot["R_Forearm"] = [elb_ext - 62.0 - 9.0 * g2, -18.0, +16.0 + 4.0 * g2]
            rot["R_Hand"] = [-4.0 - 7.0 * math.sin(w - 0.85), -6.0, +6.0]
            rot["L_UpperArm"] = [-8.0 - 3.0 * c1, +(arm_down - 0.5), -6.0]
            rot["L_Forearm"] = [elb_ext - 24.0 - 5.0 * math.sin(w + 1.1), +4.0, -4.0]
            rot["L_Hand"] = [+2.0 - 4.0 * c1, +2.0, 0.0]
            rot["L_Thigh"] = [-6.5, +(leg_in - 1.4), -3.5]
            rot["L_Shin"] = [+10.5, 0.0, 0.0]
            rot["L_Foot"] = [-3.0, -(leg_in - 1.4), stand_lyaw + 2.0]
            rot["R_Thigh"] = [+0.5, -(leg_in + 1.0), +1.8]
            rot["R_Shin"] = [+4.2, 0.0, 0.0]
            curls = {"L_Fingers": 36.0, "R_Fingers": 24.0 + 6.0 * g1, "L_Thumb": 18.0, "R_Thumb": 14.0}

        elif clip_name == "Warm_Bow_Greeting":
            # Authentic Northern Song cupped-fist `抱拳作揖` salute!
            bow = 0.5 - 0.5 * math.cos(w)
            rot["Hips"] = [+2.0 * bow, 0.0, 0.0]
            rot["Spine"] = [+8.0 * bow, 0.0, 0.0]
            rot["Chest"] = [+7.0 * bow, 0.0, 0.0]
            rot["Neck"] = [+3.0 * bow, 0.0, 0.0]
            rot["Head"] = [+4.0 * bow, 0.0, 0.0]
            rot["L_UpperArm"] = [-28.0 - 10.0 * bow, +(arm_down + 1.0), -28.0]
            rot["R_UpperArm"] = [-28.0 - 10.0 * bow, -(arm_down + 1.0), +28.0]
            rot["L_Forearm"] = [elb_ext - 66.0 - 8.0 * bow, +22.0, -18.0]
            rot["R_Forearm"] = [elb_ext - 66.0 - 8.0 * bow, -22.0, +18.0]
            rot["L_Thigh"] = [-4.0, +leg_in, -2.0]
            rot["L_Shin"] = [+7.5, 0.0, 0.0]
            rot["R_Thigh"] = [+1.0, -leg_in, +2.0]
            rot["R_Shin"] = [+4.2, 0.0, 0.0]
            curls = {"L_Fingers": 22.0, "R_Fingers": 74.0, "L_Thumb": 14.0, "R_Thumb": 30.0}

        elif clip_name == "Work_Tending":
            t_r = math.sin(w)
            t_l = math.sin(w + 1.85)
            rot["Hips"] = [+1.5, +1.6 * t_r, -2.2 * t_r]
            rot["Spine"] = [+4.8 + 0.8 * c1, -0.9 * t_r, +1.4 * t_r]
            rot["Chest"] = [+4.2 + 1.0 * t_r, -0.7 * t_r, +2.6 * t_r]
            rot["Neck"] = [+2.8, 0.0, +2.0 * t_r]
            rot["Head"] = [+5.2 + 1.6 * c1, +1.4 * t_r, +4.2 * t_r]
            rot["L_Shoulder"] = [-1.8, +2.2, +2.0 * t_l]
            rot["R_Shoulder"] = [-2.2, -2.2, -2.0 * t_r]
            rot["L_UpperArm"] = [-26.0 - 5.0 * t_l, +(arm_down + 1.0), -26.0 - 3.0 * t_l]
            rot["R_UpperArm"] = [-28.0 - 6.0 * t_r, -(arm_down + 1.0), +26.0 + 3.0 * t_r]
            rot["L_Forearm"] = [elb_ext - 58.0 - 8.0 * math.sin(w + 1.4), +20.0, -18.0]
            rot["R_Forearm"] = [elb_ext - 62.0 - 9.0 * math.sin(w - 0.35), -20.0, +18.0]
            rot["L_Hand"] = [-4.0 + 5.0 * t_l, +4.0, -8.0]
            rot["R_Hand"] = [-5.0 + 6.0 * t_r, -4.0, +8.0]
            rot["L_Thigh"] = [-3.0, +leg_in, -2.0]
            rot["L_Shin"] = [+5.5, 0.0, 0.0]
            rot["R_Thigh"] = [+1.0, -leg_in, +2.0]
            rot["R_Shin"] = [+4.2, 0.0, 0.0]
            curls = {"L_Fingers": 44.0, "R_Fingers": 42.0, "L_Thumb": 22.0, "R_Thumb": 20.0}

        elif clip_name == "Sit_Table":
            breath = math.sin(2.0 * w)
            gest = math.sin(w)
            hips_loc = Vector((0.0, +0.06, -0.41))
            rot["Hips"] = [-3.5, 0.0, +1.4 * gest]
            rot["Spine"] = [+4.5 + 0.6 * breath, -0.7 * gest, -1.0 * gest]
            rot["Chest"] = [+3.8 + 1.1 * breath, +0.7 * gest, +2.0 * gest]
            rot["Neck"] = [-1.5, +0.8 * gest, +1.8 * gest]
            rot["Head"] = [-1.8 + 2.0 * c1, +1.6 * gest, +4.8 * math.sin(w - 0.4)]
            rot["L_Shoulder"] = [-1.2, +2.0, 0.0]
            rot["R_Shoulder"] = [-1.5, -2.0, 0.0]
            rot["L_Thigh"] = [-83.0, -3.5, -4.5]
            rot["R_Thigh"] = [-85.5, +4.5, +3.5]
            rot["L_Shin"] = [+88.0, +2.0, 0.0]
            rot["R_Shin"] = [+80.0, -2.0, 0.0]
            rot["L_Foot"] = [-3.0, +2.0, stand_lyaw]
            rot["R_Foot"] = [+1.5, -2.0, stand_ryaw]
            rot["L_UpperArm"] = [-22.0 - 2.0 * gest, +(arm_down + 0.5), -20.0]
            rot["R_UpperArm"] = [-26.0 - 4.0 * c1, -(arm_down + 0.5), +20.0]
            rot["L_Forearm"] = [elb_ext - 62.0 - 3.0 * c1, +16.0, -14.0]
            rot["R_Forearm"] = [elb_ext - 66.0 - 6.0 * math.sin(w - 0.4), -16.0, +14.0]
            rot["L_Hand"] = [-4.0, +4.0, -6.0]
            rot["R_Hand"] = [-6.0 - 5.0 * gest, -4.0, +6.0]
            curls = {"L_Fingers": 36.0, "R_Fingers": 34.0, "L_Thumb": 18.0, "R_Thumb": 16.0}

        elif clip_name == "Climb_Stairs":
            p_l = phase % 1.0
            p_r = (phase + 0.5) % 1.0
            hips_loc = Vector((0.024 * s1, 0.0, 0.0))
            pelvis_obliq = -4.6 * s1
            rot["Hips"] = [+5.0 + 1.2 * c2, pelvis_obliq, -7.2 * c1]
            rot["Spine"] = [+6.5, -pelvis_obliq * 0.55, +4.0 * c1]
            rot["Chest"] = [+5.5, -pelvis_obliq * 0.45, +5.5 * c1]
            rot["Neck"] = [-6.0, 0.0, -2.0 * c1]
            rot["Head"] = [-7.0 + 1.0 * c2, 0.0, -1.5 * c1]

            rot["L_Thigh"] = [_periodic_cubic_hermite(p_l, CLIMB_THIGH_KNOTS), +leg_in + 0.8 * s1, -2.0]
            rot["R_Thigh"] = [_periodic_cubic_hermite(p_r, CLIMB_THIGH_KNOTS), -leg_in + 0.8 * s1, +2.0]
            rot["L_Shin"] = [_periodic_cubic_hermite(p_l, CLIMB_SHIN_KNOTS), 0.0, 0.0]
            rot["R_Shin"] = [_periodic_cubic_hermite(p_r, CLIMB_SHIN_KNOTS), 0.0, 0.0]
            rot["L_Foot"] = [_periodic_cubic_hermite(p_l, CLIMB_FOOT_KNOTS), -leg_in * 0.5, walk_lyaw]
            rot["R_Foot"] = [_periodic_cubic_hermite(p_r, CLIMB_FOOT_KNOTS), +leg_in * 0.5, walk_ryaw]
            rot["L_Toe"] = [_periodic_cubic_hermite(p_l, CLIMB_TOE_KNOTS), 0.0, 0.0]
            rot["R_Toe"] = [_periodic_cubic_hermite(p_r, CLIMB_TOE_KNOTS), 0.0, 0.0]

            c_arm = math.cos(((phase - 0.04) % 1.0) * math.tau)
            c_fore = math.cos(((phase - 0.12) % 1.0) * math.tau)
            rot["L_Shoulder"] = [+2.0 * c_arm, +2.0, +4.0 * c_arm]
            rot["R_Shoulder"] = [-2.0 * c_arm, -2.0, +4.0 * c_arm]
            rot["L_UpperArm"] = [+26.0 * c_arm - 12.0, +(arm_down - 4.0), +2.0]
            rot["R_UpperArm"] = [-26.0 * c_arm - 12.0, -(arm_down - 4.0), -2.0]
            rot["L_Forearm"] = [elb_ext - (42.0 + 22.0 * max(0.0, -c_fore)), +2.0, -24.0]
            rot["R_Forearm"] = [elb_ext - (42.0 + 22.0 * max(0.0, +c_fore)), -2.0, +24.0]
            rot["L_Hand"] = [+2.0 + 6.0 * c_fore, +1.5, -14.0]
            rot["R_Hand"] = [+2.0 - 6.0 * c_fore, -1.5, +14.0]
            curls = {"L_Fingers": 56.0, "R_Fingers": 56.0, "L_Thumb": 26.0, "R_Thumb": 26.0}

        return rot, curls, hips_loc

    def pin_feet_z(arm_obj: bpy.types.Object, sole_objs: list[bpy.types.Object], target_z: float = 0.0) -> float:
        bpy.context.view_layer.update()
        dg = bpy.context.evaluated_depsgraph_get()
        z_min = 1e9
        for obj in sole_objs:
            eo = obj.evaluated_get(dg)
            em = eo.to_mesh()
            mw = eo.matrix_world
            for v in em.vertices:
                vz = (mw @ v.co).z
                if vz < z_min:
                    z_min = vz
            eo.to_mesh_clear()
        dz = target_z - z_min
        pb = arm_obj.pose.bones["Hips"]
        pb.location += pb.bone.matrix_local.to_3x3().transposed() @ Vector((0.0, 0.0, dz))
        bpy.context.view_layer.update()
        return (arm_obj.matrix_world @ pb.head).z

    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.fps = 30
    bpy.ops.import_scene.gltf(filepath=str(glb_path))

    arm_obj = next(o for o in bpy.data.objects if o.type == "ARMATURE")
    mesh_objs = [o for o in bpy.data.objects if o.type == "MESH" and o.parent == arm_obj]
    sole_objs = [o for o in mesh_objs if "BootSole" in o.name or "Shoe" in o.name or "Boot" in o.name]
    if not sole_objs:
        sole_objs = [o for o in mesh_objs if "Body" in o.name]
    hand_axes = _compute_hand_curl_axes(arm_obj)
    rest_lyaw, rest_ryaw = _compute_rest_foot_yaw_deg(arm_obj)

    if arm_obj.animation_data is None:
        arm_obj.animation_data_create()
    arm_obj.animation_data.action = None
    for t in list(arm_obj.animation_data.nla_tracks):
        arm_obj.animation_data.nla_tracks.remove(t)
    for act in list(bpy.data.actions):
        bpy.data.actions.remove(act, do_unlink=True)

    if is_hero:
        clip_specs = [
            ("Idle_Relaxed", 96, 4),
            ("Walk_Natural", 36, 2),
            ("Run_Strut_Fluid", 32, 2),
            ("Martial_Wuxia_Flow", 64, 3),
            ("Warm_Bow_Greeting", 60, 3),
            ("Climb_Stairs", 40, 2),
        ]
    elif is_martial:
        clip_specs = [
            ("Idle_Relaxed", 96, 4),
            ("Walk_Natural", 36, 2),
            ("Run_Strut_Fluid", 32, 2),
            ("Martial_Wuxia_Flow", 64, 3),
            ("Sit_Table", 72, 4),
            ("Climb_Stairs", 40, 2),
        ]
    else:
        clip_specs = [
            ("Idle_Relaxed", 96, 4),
            ("Walk_Natural", 36, 2),
            ("Converse_Natural", 72, 3),
            ("Work_Tending", 72, 3),
            ("Sit_Table", 72, 4),
            ("Climb_Stairs", 40, 2),
        ]

    walk_hips_zs: list[float] = []
    walk_shin_deg: list[float] = []
    walk_foot_deg: list[float] = []
    walk_toe_deg: list[float] = []
    walk_pelvis_yaw: list[float] = []
    walk_chest_yaw: list[float] = []
    climb_thigh_deg: list[float] = []
    climb_shin_deg: list[float] = []

    for clip_name, n_frames, step in clip_specs:
        act = bpy.data.actions.new(name=clip_name)
        arm_obj.animation_data.action = act
        frames = list(range(1, n_frames + 1, step))
        if frames[-1] != n_frames + 1:
            frames.append(n_frames + 1)
        for fr in frames:
            phase = (fr - 1) / float(n_frames)
            rot, curls, hips_loc = eval_pose(clip_name, phase, rest_lyaw, rest_ryaw)
            for bname, pb in arm_obj.pose.bones.items():
                pb.rotation_mode = "QUATERNION"
                rest_m3 = pb.bone.matrix_local.to_3x3()
                if bname in curls and bname in hand_axes:
                    pb.rotation_quaternion = _axis_angle_bone_quat(rest_m3, hand_axes[bname], curls[bname])
                else:
                    rx, ry, rz = rot.get(bname, [0.0, 0.0, 0.0])
                    pb.rotation_quaternion = _char_rot_to_bone_quat(rest_m3, rx, ry, rz)
                if bname == "Hips":
                    pb.location = rest_m3.transposed() @ hips_loc
            hips_z = pin_feet_z(arm_obj, sole_objs, target_z=0.0)
            if clip_name == "Walk_Natural" and fr <= n_frames:
                walk_hips_zs.append(hips_z)
                walk_shin_deg.append(rot["L_Shin"][0])
                walk_foot_deg.append(rot["L_Foot"][0])
                walk_toe_deg.append(rot["L_Toe"][0])
                walk_pelvis_yaw.append(rot["Hips"][2])
                walk_chest_yaw.append(rot["Spine"][2] + rot["Chest"][2])
            elif clip_name == "Climb_Stairs" and fr <= n_frames:
                climb_thigh_deg.append(rot["L_Thigh"][0])
                climb_shin_deg.append(rot["L_Shin"][0])
            for pb in arm_obj.pose.bones:
                pb.keyframe_insert(data_path="rotation_quaternion", frame=fr)
                if pb.name == "Hips":
                    pb.keyframe_insert(data_path="location", frame=fr)
        arm_obj.animation_data.action = None
        trk = arm_obj.animation_data.nla_tracks.new()
        trk.name = clip_name
        st = trk.strips.new(clip_name, 1, act)
        if hasattr(st, "action_slot") and hasattr(act, "slots") and len(act.slots) > 0:
            st.action_slot = act.slots[0]
        st.frame_end = n_frames + 1

    # Neutral standing contrapposto before export
    rot0, curls0, hips0 = eval_pose("Idle_Relaxed", 0.0, rest_lyaw, rest_ryaw)
    for bname, pb in arm_obj.pose.bones.items():
        pb.rotation_mode = "QUATERNION"
        rest_m3 = pb.bone.matrix_local.to_3x3()
        if bname in curls0 and bname in hand_axes:
            pb.rotation_quaternion = _axis_angle_bone_quat(rest_m3, hand_axes[bname], curls0[bname])
        else:
            rx, ry, rz = rot0.get(bname, [0.0, 0.0, 0.0])
            pb.rotation_quaternion = _char_rot_to_bone_quat(rest_m3, rx, ry, rz)
        if bname == "Hips":
            pb.location = rest_m3.transposed() @ hips0
    pin_feet_z(arm_obj, sole_objs, target_z=0.0)

    facs_count = max(
        (len(o.data.shape_keys.key_blocks) - 1 if o.data.shape_keys else 0) for o in mesh_objs
    )

    bpy.ops.object.select_all(action="DESELECT")
    arm_obj.select_set(True)
    for m in mesh_objs:
        m.select_set(True)
    bpy.context.view_layer.objects.active = arm_obj

    bpy.ops.export_scene.gltf(
        filepath=str(glb_path),
        export_format="GLB",
        use_selection=True,
        export_apply=False,
        export_tangents=True,
        export_skins=True,
        export_morph=True,
        export_morph_normal=True,
        export_animations=True,
        export_animation_mode="NLA_TRACKS",
        export_bake_animation=True,
        export_nla_strips=True,
        export_image_format="AUTO",
        export_jpeg_quality=88,
        export_yup=True,
    )

    n = len(walk_pelvis_yaw)
    mp = sum(walk_pelvis_yaw) / n
    mc = sum(walk_chest_yaw) / n
    cov = sum((p - mp) * (c - mc) for p, c in zip(walk_pelvis_yaw, walk_chest_yaw))
    sp = math.sqrt(sum((p - mp) ** 2 for p in walk_pelvis_yaw))
    sc = math.sqrt(sum((c - mc) ** 2 for c in walk_chest_yaw))
    corr = cov / max(1e-6, sp * sc)
    com_bounce_mm = (max(walk_hips_zs) - min(walk_hips_zs)) * 1000.0
    size_kb = glb_path.stat().st_size / 1024.0

    info = {
        "stem": stem,
        "glb_kb": round(size_kb, 1),
        "joints": len(arm_obj.data.bones),
        "facs_targets": facs_count,
        "clips": [c[0] for c in clip_specs],
        "rest_foot_yaw_deg": [round(rest_lyaw, 1), round(rest_ryaw, 1)],
        "natural_walk_speed_mps": round(spec["natural_stride_m"] / 1.20, 3),
        "walk_com_bounce_mm": round(com_bounce_mm, 1),
        "walk_shin_rom_deg": [round(min(walk_shin_deg), 1), round(max(walk_shin_deg), 1)],
        "walk_foot_rom_deg": [round(min(walk_foot_deg), 1), round(max(walk_foot_deg), 1)],
        "walk_toe_min_deg": round(min(walk_toe_deg), 1),
        "pelvis_thorax_yaw_corr": round(corr, 3),
        "climb_thigh_min_deg": round(min(climb_thigh_deg), 1),
        "climb_shin_max_deg": round(max(climb_shin_deg), 1),
    }
    print(f"RESULT_JSON:{json.dumps(info)}", flush=True)


def _orchestrate_parallel() -> None:
    t0 = time.perf_counter()
    assert BLENDER_EXE.exists(), f"Missing Blender 5.3.0 at {BLENDER_EXE}"
    script = Path(__file__).resolve()

    def run_one(spec: dict[str, Any]) -> dict[str, Any]:
        cmd = [
            str(BLENDER_EXE),
            "--background",
            "--factory-startup",
            "--python",
            str(script),
            "--",
            "--worker",
            spec["stem"],
        ]
        proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
        if proc.returncode != 0:
            raise RuntimeError(f"Blender worker failed for {spec['stem']}:\n{proc.stderr}\n{proc.stdout}")
        for line in proc.stdout.splitlines():
            if line.startswith("RESULT_JSON:"):
                return json.loads(line[len("RESULT_JSON:"):])
        raise RuntimeError(f"No RESULT_JSON emitted for {spec['stem']}:\n{proc.stdout}")

    with ThreadPoolExecutor(max_workers=6) as pool:
        results = list(pool.map(run_one, CHARACTERS))

    wall = time.perf_counter() - t0
    TELEMETRY_JSON.write_text(json.dumps(results, indent=2, ensure_ascii=False), encoding="utf-8")
    for r in results:
        print(
            f"[m75_v38_char] {r['stem']}: {r['glb_kb']:.1f} KiB | joints={r['joints']} facs={r['facs_targets']} "
            f"clips={len(r['clips'])} | knee={r['walk_shin_rom_deg']} foot={r['walk_foot_rom_deg']} "
            f"toe={r['walk_toe_min_deg']} corr={r['pelvis_thorax_yaw_corr']} COM={r['walk_com_bounce_mm']}mm"
        )
    print(f"[m75_v38_char DONE] Upgraded all {len(results)} Song HM08 rigs in {wall:.2f}s wall -> {TELEMETRY_JSON}")


if __name__ == "__main__":
    if "--worker" in sys.argv:
        idx = sys.argv.index("--worker")
        _run_blender_worker(sys.argv[idx + 1])
    else:
        _orchestrate_parallel()
