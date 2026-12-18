# Xingzhe Jianghu — M99 ZeroClip v14/v15 Exact Triangle-BVH, 4x CCD, OGC Cloth, Whole-Scene FurnAffordanceSDF & 6-DoF Slope Settling Audit (`精确零穿模与全场景刚柔物理审计报告`)

- **Audit Verdict (综合结论)**: **`PASS`** | **Determinism Replay (复现校验)**: **`BIT-EXACT 2/2 PASS`** | **Canonical `StateHash`**: `337249d0dc92dcf6`
- **Report-70 Anchor (对标基准)**: Closes Critical Gap #2 (`ZEROCLIP_PHYSICS_SDF`: Struggle 2 *Proxy-Critic Illusion*, Struggle 3 *Conservation of Penetration*, Law 1 *Exact Geometry*, Law 4 *Whole-Scene Multi-Obstacle SDF + Single-Sided OGC + 4x CCD*, and Report 54 *Offline 6-DoF Slope Settling*).
- **Engine Boundary (架构约束)**: Pure deterministic Rust (`jianghu_world::zeroclip_v15`, right-handed `Y`-up meters), zero SceneTree dependency, zero global `rand`/`thread_rng`.

## 1. Anti-Tautology Negative Control (a): Legacy 3-Capsule Proxy vs. Exact `TriangleBvh` (`三胶囊代理盲区反例`)

A Northern Song scholar's wide silk sleeve (`大袖衫`) drapes `11.5 cm` below the forearm while reaching across a lacquer dining table. The inner bone proxy capsules stay `+75.00 mm` clear above the tabletop, exposing the Struggle-2 *Proxy-Critic Illusion*:

| Auditor / Stage (审计器与阶段) | Reported Collisions / Overlaps | Min Clearance / Penetration | Verdict (结论) |
|---|---:|---:|:---:|
| Legacy 3-Capsule Bone Proxy (`传统三胶囊代理`) | `0` capsule hits | `+75.00 mm` | **FALSE PASS (BLIND!)** |
| Exact `TriangleBvh` BEFORE Fix (`精确三角面BVH·修复前`) | **`14` tri pairs** | `-16.49 mm` max depth | **CAUGHT REAL CLIP** |
| Exact `TriangleBvh` AFTER Single-Sided OGC (`单面OGC修复后`) | **`0` tri pairs** | `+13.65 mm` (`> 0.8 mm`, `0` folds) | **VERIFIED PASS** |

## 2. Anti-Tautology Negative Control (b): Whole-Scene `FurnAffordanceSDF` Northern Song Dining Set (`北宋方桌官帽椅全场景拉椅入座`)

Simultaneously models **21 live obstacles** (tabletop, carved apron `牙条`, 4 table legs, 4 table stretchers `罗锅枨`, pleated hanging tablecloth `桌帷`, chair seat, 4 splayed chair legs, 4 step-up `管脚枨` stretchers, and backrest) audited with exact Möller `TriangleBvh`, `4x` sub-frame swept-capsule CCD, and single-sided OGC robe-hem projection:

| Exact Whole-Scene Metric (全场景精确指标) | Naive Zero-Pullback Sit (`零拉椅基线·反例`) | Whole-Scene `FurnAffordanceSDF` + Pull-Back + 4x CCD + OGC (`全场景解算`) | Delta (改善) |
|---|---:|---:|:---:|
| Max / Final Chair Pull-Back (`拉椅行程/落定距`) | `0.0 mm` / `0.0 mm` | **`+380.0 mm`** / **`+240.0 mm`** | Ergonomic corridor opened |
| Mid-Sit Frame `f19` Exact `TriangleBvh` Overlaps (`入座中段穿模三角面`) | **`344` tris** | **`0` tris** | **-100.0%** |
| Seated Equilibrium `f31` Exact `TriangleBvh` Overlaps (`稳态就座穿模三角面`) | **`179` tris** | **`0` tris** | **-100.0%** |
| Full `32`-Frame Cumulative / Peak Overlaps (`全程累计/峰值穿模`) | `4883` / `361` tris | **`0` / `0` tris** | **-100.0%** |
| `4x` Sub-Frame Swept-Capsule CCD Tunnels (`4倍子步扫掠隧穿`) | **`648` tunnels** (`-130.63 mm`) | **`0` tunnels** (`+26.13 mm`) | **-100.0%** |
| Single-Sided OGC Robe Hem Clearance / Folds (`袍摆OGC净空/翻转面`) | `-8.43 mm` (unsolved) | **`+4.90 mm`** (`0` folds) | **> 0.8 mm PASS** |

## 3. Standalone `4x` Swept-Capsule CCD & Single-Sided OGC Cloth Safety-Bubble Proof (`4x连续CCD与单面OGC布料验证`)

| Kernel Verification (核心验证项) | Measured Result (实测数据) | Gate Threshold (门禁标准) | Status |
|---|---|---|:---:|
| `4x` Swept-Capsule Thin-Rail Tunneling Neg-Ctrl (`细横枨隧穿反例`) | `caught=true` (`min_clr = -57.00 mm`) | `caught == true` | **PASS** |
| Single-Sided OGC Silk Robe (`1066` verts sunk `-12.00 mm` inside torso) | `pushed=1066/1066` · `final_clr=+4.37 mm` · `folds=0` · `guard_hits=0` | `clr > 0.80 mm` & `folds == 0` | **PASS** |
| Single-Thread OGC Throughput (`单线程吞吐`) | `308.3 us / 1k verts` | Real-time LOD0 budget | **INFO** |

## 4. Offline 6-DoF Rigid-Body Alpine Slope Settling (`0°..=35° 离线六自由度坡面落位解算`)

Zero runtime CPU overhead (`0.000 ms` live frame cost): settles Song mountain props onto `0°..=35°` terrain normals before chunk baking.

| Prop Archetype (山野道具) | Slope | Naive Flat Sink / Hover (`未落位穿地/悬空`) | 6-DoF Settled Sink / Hover (`落位后穿地/悬空`) | Tilt Error (`法向倾角误差`) | Grounded Corners | Status |
|---|---:|---:|---:|---:|:---:|:---:|
| Alpine Granite Boulder (太行山花岗巨石) | `0°` | `0.0 mm` / `0.0 mm` | **`0.00 mm`** / **`0.01 mm`** | `0.000°` | `4/4` | **PASS** |
| Song Stone Wayside Lantern (北宋山道石灯笼) | `12°` | `79.5 mm` / `79.5 mm` | **`0.00 mm`** / **`0.17 mm`** | `0.020°` | `4/4` | **PASS** |
| Mountain Earth-God Shrine (山崖土地神龛) | `24°` | `326.0 mm` / `326.0 mm` | **`0.00 mm`** / **`0.36 mm`** | `0.020°` | `4/4` | **PASS** |
| Merchant Timber Supply Cart (行商松木货箱) | `30°` | `339.0 mm` / `339.0 mm` | **`0.00 mm`** / **`0.25 mm`** | `0.000°` | `4/4` | **PASS** |
| Summit Cairn Monolith (35 deg Max) (绝巅界碑石台(35度极坡)) | `35°` | `298.5 mm` / `298.5 mm` | **`0.00 mm`** / **`0.62 mm`** | `0.028°` | `4/4` | **PASS** |

---
*Generated deterministically by `jianghu_bench --m99-zeroclip-audit` | Canonical `StateHash`: `337249d0dc92dcf6293c45bebbe0d74584e8297e9753283793a70a97d701145b`.*
