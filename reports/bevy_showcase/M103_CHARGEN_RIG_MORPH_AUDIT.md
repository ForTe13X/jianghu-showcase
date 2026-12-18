# Xingzhe Jianghu — M103 72-Joint Multi-Morph Song Citizen Rig & Calibration Audit (`七十二关节多变形目标骨骼与头饰校准审计报告`)

- **Audit Verdict (综合结论)**: **`PASS`** | **Asset (资产文件)**: `rust/assets/models/chargen_v2/song_citizen_72j_base.glb`
- **Binary Size / SHA-256 (体积与摘要)**: `332,452` bytes (`324.7 KiB`) | `eff4f0462d34477bb7680dc5c5f0b1f1421f876dbb3ffa28663e4d6471816a81`
- **Report-70 Anchor (对标基准)**: Closes High Gap #3 (`CHARGEN_BIOMECH_V2` — replacing 27-joint HM08-only base rigs with a genuine CC0-procedural 72-joint + 8-morph-target Northern Song citizen base rig, live `CharGenMorphWeights` ECS driver, and centered per-`HeadgearKind` crown calibration).
- **Verification Discipline (审计原则)**: Independently re-parsed from the serialized `.glb` binary chunks on disk via pure Python `struct` decoders (never trusting generator memory variables).

## 1. Binary Container, 72-Joint Skin & AR7 Metric Parity (`二进制结构、72关节蒙皮与AR7尺度校验`)

| Gate Check (核验项) | Measured from Binary Disk Buffer (磁盘二进制实测) | Gate Threshold (门禁要求) | Status |
|---|---|---|:---:|
| glTF 2.0 Skin Joint Count (`骨骼关节总数`) | **`72`** (`names_match=True`, `parents_match=True`) | Exact `72` (`SONG_RIG_72_SCHEMA`) | **PASS** |
| `inverseBindMatrices` Validity (`逆绑定矩阵`) | `72` MAT4s · finite=`True` · min `|det|=1.000000` · max `||W*IBM-I||=6.00e-08` | `72` finite, `|det| >= 0.5`, err `<= 1e-4` | **PASS** |
| Skinning Attributes (`JOINTS_0` / `WEIGHTS_0`) | `u16=True` · in_range=`True` · max `|sum-1|=3.00e-08` · active_joints=`71/72` | `u16` in `0..72`, `|sum-1| < 1e-4` | **PASS** |
| AR7 `1.72 m` Grounded Human Anchor (`人因基准高度`) | `min_y = 0.0000 m` · `max_y = 1.7200 m` · dims=`[1.124, 1.72, 0.3744]` m | `|min_y| <= 0.002 m`, `1.70 <= max_y <= 1.74 m` | **PASS** |
| Geometry, Normals & UVs (`网格法线与UV`) | `1,819` verts · `3,076` tris · `5` prims · max normal err=`4.00e-08` | All finite, unit normals (`<= 1e-3`), valid UVs | **PASS** |
| Distinct PBR Material Slots (`独立PBR材质槽`) | **`5`** (SongSkinPBR, SongOuterSilkRobePBR, SongInnerCollarSashPBR, SongFootwearLeatherPBR, SongHairCoiffurePBR) | `>= 4` PBR materials | **PASS** |

## 2. Exact 72-Joint Anatomical Group Breakdown (`七十二关节解剖分组对照`)

| Anatomical Joint Group (解剖分组) | Schema Expected (规范数) | Binary GLB Measured (实测数) | Status |
|---|---:|---:|:---:|
| `CoreSpine` | `7` | **`7`** | **PASS** |
| `CraniofacialEyeJawBrow` | `9` | **`9`** | **PASS** |
| `Arms` | `10` | **`10`** | **PASS** |
| `FingersLeft` | `15` | **`15`** | **PASS** |
| `FingersRight` | `15` | **`15`** | **PASS** |
| `LegsFeet` | `10` | **`10`** | **PASS** |
| `SongGarmentHair` | `6` | **`6`** | **PASS** |
| **Total (`合计`)** | **`72`** | **`72`** | **PASS** |

## 3. Binary Vertex Morph Target (`TARGETS`) Verification (`八通道实时顶点变形目标实测`)

| Index | `extras.targetNames` | Affected Verts (`受影响顶点数`) | Max Delta (mm) | RMS Delta (mm) | Finite & Non-Zero | Status |
|---:|---|---:|---:|---:|:---:|:---:|
| `0` | `stature_tall` | `1,785` | `120.000` | `81.671` | `True` | **PASS** |
| `1` | `shoulder_broad` | `1,464` | `48.325` | `11.482` | `True` | **PASS** |
| `2` | `waist_full` | `988` | `43.828` | `16.964` | `True` | **PASS** |
| `3` | `age_stoop` | `1,031` | `64.498` | `48.949` | `True` | **PASS** |
| `4` | `facs_smile` | `36` | `11.134` | `4.518` | `True` | **PASS** |
| `5` | `facs_brow_furrow` | `25` | `8.395` | `3.284` | `True` | **PASS** |
| `6` | `facs_blink` | `14` | `7.395` | `3.642` | `True` | **PASS** |
| `7` | `facs_jaw_open` | `22` | `15.373` | `10.112` | `True` | **PASS** |

## 4. Anti-Tautology Negative Controls (`反套娃破坏性反例校验`)

| Negative Control Mutation (破坏性反例) | Validator Rejected? (`门禁成功拦截`) | Sample Diagnostic Error (`拦截报错`) | Status |
|---|:---:|---|:---:|
| Zero-Delta Morph Target Corruption (`facs_smile` -> 0.0) (变形目标清零破坏反例) | **`True`** | `morph target 'facs_smile' has all-zero binary POSITION deltas` | **PASS** |
| Legacy 27-Joint Skin Truncation (72 -> 27 joints) (骨骼截断至27关节反例) | **`True`** | `joint count 27 != expected 72` | **PASS** |

---
*Generated deterministically by `python tools/gen_chargen_v2_rig_glb.py --audit` (pure stdlib binary audit).* 
