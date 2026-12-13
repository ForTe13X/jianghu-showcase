# M51 — Zero-Pop-In Asset Barrier, Woven Song Silk `KeyC`, and Tier 2 Live GPU Autonomous Visual Patrol Audit

- **Date**: 2026-12-13
- **Showcase Video**: `jianghu_m51_visual_patrol.mp4` *(local capture — see contact sheet)* (`720` frames, `24.0 s @ 30 fps`, `1920×1080`, `48.46 MiB`, AAC `48 kHz` stereo, `148` live spatial SFX cues, `18.4 capture fps`)
- **Contact Sheets & CV Report**: [m51_contact_sheet.jpg](m51_contact_sheet.jpg) (`921.5 KiB`), [m51_annotated_sheet.jpg](m51_annotated_sheet.jpg) (`917.0 KiB`), [M51_VISUAL_PATROL_QA.md](M51_VISUAL_PATROL_QA.md)
- **Result**: **PASS — `15 / 16` keyframes PASS (`90.4 / 100` composite, Detail `98.2`, Naturalism `81.4`, Lighting `85.7`, Flat `19.6%`, Neon `0.07%`), `0 / 720` lifetime track anomalies, `68 / 68` Rust unit tests PASS, `0` clippy warnings**

## 1. Root-Cause Visual Fixes Verified Apples-to-Apples vs. M49

1. **Frame-0 Gray Texture Pop-In Permanently Eliminated (`textures.rs` + `capture.rs`)**:
   - **Root cause found**: `ProceduralTextures::all_critical_loaded()` previously checked only `.diffuse` of 40 out of 66 `PbrTriple`s (omitting `oak_timber`, `weathered_plank`, `plaster_wall`, `flagstone`, `red_brick`, `wood_floor`, etc.), omitted `.normal` & `.arm` channels, and omitted all 6 M38 HM08 27-joint character GLBs (`song_hero_xingzhe_27j.glb` et al.), while `capture.rs` gave up at `12s`.
   - **Fix**: Added `PbrTriple::is_loaded()` verifying all 3 channels (`diffuse`, `normal`, `arm`) across all `66` `PbrTriple`s + all `6` M38 HM08 character GLBs + weapon/hero/prop GLBs; raised `capture.rs` wait ceiling to `35s` with explicit readiness logging (`[capture] Asset barrier cleared (all_loaded=true) at 1.27s; draining 36 GPU upload settle frames`).
   - **Measured Result**: `m49_00` (`76.5/100 WARN`, `40.2%` flat gray Hongqiao timber & citizen silhouettes) → **`m51_00` = `91.2–97.1/100 PASS`** (`11.2–21.3%` flat, `+14.7..+20.6` points, zero gray textures on frame 0!).
2. **Woven Northern Song Obsidian-Silk Damask Backdrop on `KeyC` (`ui_icons.rs` + `character_ui.rs`)**:
   - **Root cause found**: `m49_14` (`KeyC` `侠客行卷`) triggered `WARN: FLAT_CARTOON_SURFACE (30.6% flat tiles)` due to a solid opaque background rectangle.
   - **Fix**: Synthesized a deterministic `512×512` procedural woven Northern Song obsidian-silk damask (`玄墨宋锦团花云纹` — warp/weft grain, `龟背锦纹` diamond brocade, `云纹暗花` watermarks, antique gold double key-fret frame) in `ui_icons.rs::bake_drawer_silk_backdrop` and layered semi-translucent cards (`alpha = 0.72..0.84`) over it in `character_ui.rs`.
   - **Measured Result**: `m49_14` (`83.2 WARN`, `30.6%` flat) → **`m51_14` = `87.6/100 PASS`** (`24.1%` flat, `-6.5%` flat tiles, **zero warnings**!).

## 2. Tier 2 Live GPU-Rendered Autonomous Visual Patrol (`ShowcaseM51`) — Real Bugs Caught & Fixed Live!

Wiring all 5 `jianghu_sim::playtester::AutonomousPlayerBot` personas directly into the live Bevy `0.20.1` RTX 4090 client (`ShowcaseKind::AutonomousVisualPatrolM51` / `--m51-visual-patrol`) immediately caught **two additional genuine defects**:

1. **4th Real `SimWorld` Bug (`try_breach_nearby_window` Warhorse-on-2F Leak)**:
   - Adding an obstacle-detour reflex (`90°` pivot + *Qinggong* hop after `8` blocked ticks) to `AutonomousPlayerBot` caused `ExplorerParkourist` (seed `5000`, tick `347`) to leap mid-air while mounted and vault straight through a 2nd-floor tavern window (`飞身破窗`), skipping the `else if !breached_window` dismount branch and landing mounted on a warhorse inside `清河酒楼 2F` (`floor_level = 1, bldg = Some(0)`).
   - **Fix**: Cleared `self.player.mounted_horse_idx = None` inside `try_breach_nearby_window()` AND added an unconditional post-branch spatial invariant guard in `sim.rs` enforcing both mount dismount and `floor_level == 0` when `active_building.is_none()`.
2. **Live Navigation Stall (`STUCK_MOTION 24f..25f` on Frames 88–89) Eliminated**:
   - First M51 patrol run flagged `2` frames (`STUCK_MOTION`) when `ExplorerParkourist` pressed against a Qinghe courtyard corner (`(5.3, 11.9)`). Adding the `AutonomousPlayerBot` 8-tick obstacle-detour reflex dropped live patrol anomalies from `2 / 720` → **`0 / 720`**!
3. **Remaining Observation for Future World Polish**:
   - Only `1 / 16` keyframes (`m51_11`, Windcliff outer gatehouse meadow apron `听风关驿 · 城门坪` while `CombatMenpaiFuzzer` fought live with *Feilong Zaitian* dragons) flagged `FLAT_CARTOON_SURFACE (50%)` due to the bare outer meadow paving — logged as an actionable future micro-foliage/flagstone breakup item.

## 3. Per-Keyframe Highlights (`15 / 16 PASS`, `0 / 720` Track Anomalies)

| Keyframe | Persona / Beat | Score | Flat% | Verdict |
|---|---|---:|---:|---|
| `m51_00` | Zero-Pop-In Proof + `ExplorerParkourist` Qinghe Arch | **`91.2`** | `21.3%` | **PASS** (was `76.5 WARN` in M49!) |
| `m51_01` | `ExplorerParkourist` Qinghe Porcelain & Jade Row | **`95.2`** | `11.7%` | **PASS** |
| `m51_02` | `ArtisanGastronomeBiopic` Winehouse 1F Hearth/Vault | **`87.9`** | `22.4%` | **PASS** |
| `m51_03` | `ArtisanGastronomeBiopic` Qinghe West Parasols & Pibo | **`96.5`** | `12.4%` | **PASS** |
| `m51_04` | `CombatMenpaiFuzzer` Bianjing Imperial Boulevard | **`96.8`** | `14.0%` | **PASS** |
| `m51_05` | `CombatMenpaiFuzzer` Live Chase-Cam Street Combat | **`88.0`** | `19.5%` | **PASS** |
| `m51_06` | `ArtisanGastronomeBiopic` Suzhou Peach-Blossom Terrace | **`92.4`** | `15.3%` | **PASS** |
| `m51_07` | `SocialOutlawChaosMonkey` Live Suzhou Social Patrol | **`90.4`** | `18.0%` | **PASS** |
| `m51_08`–`09` | `ExplorerParkourist` Qilian Dunes & Ecology | **`93.1` / `91.4`** | `12.6%` / `10.4%` | **PASS** |
| `m51_12`–`13` | `LongHorizonSoakBot` Zhouqiao Dusk & Qinghe Finale | **`91.2` / `93.0`** | `24.6%` / `21.4%` | **PASS** |
| `m51_14` | `KeyC` (`侠客行卷`) Woven Obsidian-Silk Damask | **`87.6`** | `24.1%` | **PASS** (was `83.2 WARN` in M49!) |
| `m51_15` | `KeyM` (`舆图大观`) SRTM Northern Song Atlas | **`93.6`** | `18.5%` | **PASS** |
