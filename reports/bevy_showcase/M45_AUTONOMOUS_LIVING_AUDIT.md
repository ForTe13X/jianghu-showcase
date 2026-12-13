# M45 Autonomous Living Engine Audit — Northern Song Adaptation of `<bevy-survival-lab>` (`v27d/v28` Reports 39–41)

- **Date**: 2026-12-13
- **Reference Source (Read-Only)**: `E:\Dev\Bevy\survival-lab-audit\reports\{39,40,41}-*.md` & `bevy-survival-lab/crates/sandbox_world/src/{desiring_machine.rs, coupled_life_cohort.rs}`
- **Design Study**: [AUTONOMOUS_LIVING_ADAPTATION_STUDY.md](../../docs/design/AUTONOMOUS_LIVING_ADAPTATION_STUDY.md)
- **Implementation**: [desiring_living.rs](../../rust/crates/jianghu_sim/src/desiring_living.rs) · [sim.rs](../../rust/crates/jianghu_sim/src/sim.rs) · [showcase.rs](../../rust/crates/jianghu_client/src/showcase.rs)
- **Showcase Video**: `jianghu_m45_autonomous_living.mp4` *(local capture — see contact sheet)* (`1920×1080 @ 30 fps`, `720` frames / `24.0 s`, `55.72 MiB`, `52` spatial SFX cues, `0 / 720` track anomalies, **`90.1 / 100` composite photorealism**)

---

## 1. Architectural Invariants & `<bevy-survival-lab>` v27d/v28 Transfers

| Invariant / Mechanism | `<bevy-survival-lab>` Source (`v27d/v28`) | Northern Song Jianghu M45 Realization | Verification |
|---|---|---|---|
| **13-Thinker Desiring-Function** | Deleuze/Guattari, Spinoza, Lacan, Freud, Foucault, Nietzsche, Leibniz, Bergson, Derrida, Hegel, Sontag | Fixed-point basis-point (`0..=10_000`) evaluator over 7 Song assemblages (`百工造物`, `静心养生`, `逐名竞贵`, `逆境淬剑`, `嫉妒暗算`, `雅韵游赏`, `知音共饮`) | **PASS** (`6/6` unit tests) |
| **Drive-Dominant Psychic Fusion** | Report 40 `0.82 * max + 0.38 * residual_mean` (eliminates additive multi-perk steamroll) | Integer fixed-point `(82 * top + 38 * res_mean) / 100`, keeping all 7 assemblages & >=5 psychic drivers simultaneously active | **PASS** (`7/7` active assemblages, `>=5` drivers, entropy `>= 1.950 bits`) |
| **Spinozan Allostatic `Conatus`** | Report 40 homeostatic pull preventing `Conatus -> 0.99` saturation | Above-baseline joy delta `(joy - 4200)/16` minus burnout/panoptic strain drag plus `20%` pull toward personal equilibrium | **PASS** (`4500 <= mean_conatus <= 8400 bps`) |
| **Apperception Discharge & Derrida Decay** | Report 40 `× 0.25` Leibniz discharge + `× 0.80` exponential trace decay | Exact integer discharge (`* 25 / 100`) and decay (`* 80 / 100`), preventing permanent lock & A-B ping-pong | **PASS** (`0` locks, ping-pong `< 16%`) |
| **Live Song Commonsense Grounding** | Report 40 affordability, sickness, frost, circadian curfew & venue-hours veto | Grounded in Yuanfeng copper wages, `food_price_index_bps`, `temp_c_tenths`, `has_winter_cloak`, `shichen`, and `sick_days` | **PASS** (`0` violations across `730,000` resident-days) |
| **Zero-Heap POD Memory Cone** | Report 41 `CompactDesiringAgent` (`Copy`, `<= 256 B`, 8-slot deduplicated `MemoryConeSlot`) | `CompactSongResident` (`Copy`, `<= 256 B`, zero heap `Vec`s, 8-slot `8 B` `MemoryConeSlot`) | **PASS** (`size_of <= 256 B`) |
| **Tasteful *Guofeng* Aesthetic Guardrail** | Pillar 3 user requirement (blending *Guofeng* elegance while rejecting obsequious/licentious excess) | `couture_dignity_bps` boosts Sontag joy & Hegel recognition, while `gaudy_excess_bps` incurs alienation & panoptic fatigue penalty | **PASS** (verified in live whispers & cohort) |

---

## 2. Verification & Full HD Visual Inspection

- **Workspace Tests & Lint**: `.\tools\bevy_dev.ps1 -Action Verify` → **`59 / 59` unit tests PASS** (`11` `jianghu_core` + `38` `jianghu_sim` + `10` `jianghu_world`) & **`0` clippy warnings** (`-D warnings`).
- **2,000-Resident × 365-Day Closed-Loop Cohort (`730,000` resident-days, with Grand Canal price shock Days `120–160`)**:
  - `100%` bit-exact deterministic (`r1 == r2`, BLAKE3 `StateHash`).
  - `0` commonsense violations, `0` apperception locks, `7/7` active assemblages, `>= 5` active philosophical drivers, Shannon entropy `>= 1.950 bits`, organic stratified allostatic `Conatus`, verified burnout healing, Nietzschean `Amor Fati` vs `Ressentiment` bifurcation, Foucault self-care balancers, and dignified *Guofeng* aesthetes.
- **Live `SimWorld` Coupling & Direct Pixel Inspection (`m45_contact_sheet.jpg`, `m45_01.png`, `m45_14.png`)**:
  - Qinghe's `32` living citizens step their 13-thinker Desiring-Function continuously against live ambient weather, Yuanfeng market flux, and circadian *Shichen*, emitting crisp HUD whispers (directly verified on `m45_01.png`: `【自驱民生·自存互认】陆清泉择【知音共饮】（自存63% · 雅韵73%）`).
  - Composite Photorealism **`90.1 / 100`** (Detail `98.2`, Naturalism `81.1`, Lighting `84.9`, Flat `19.8%`, Neon `0.08%`, `0 / 720` track anomalies across `6` regions & `4` biomes).
