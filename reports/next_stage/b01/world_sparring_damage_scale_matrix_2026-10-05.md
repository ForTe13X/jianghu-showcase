# B01 fixed-median damage mapping matrix

**Date:** 2026-10-05

**Measured code revision:** `1275402` (`codex/jianghu-next-stage`)
**Engine:** Godot 4.6.2; headless runner and focused GUT test
**Scope:** accepted fixed-median `/5` damage preview; no world battle was started.

The owner selected fixed-median mapping. The mapper now scales detached player attack and defense by five, and the candidate catalog maps each skill power by five. Raw source/equipment stats remain available in the preview. Legacy per-hit variance is intentionally discarded; no RT random draw or save format change was added.

The probe loads the validated starting and reducer-unlocked control builds, then compares all five source skills against four real encounter targets. It evaluates all 2,001 legacy variance rolls per skill/target pair through `DamagePipeline.resolve`. Legacy calculations use raw source values; the RT candidate calculation uses mapped actor and target stats. Internal damage applies the RT internal defense divisor after mapping.

The fixed-median formula is:

```text
max(MIN_DAMAGE, floor(power/5) + floor(attack/5) - floor(max(floor(defense/5) - floor(armor_pen/5), 0) / channel_defense_divisor))
```

The sampled matrix matches all **20/20 medians**, with mean absolute median delta **0.0**. Candidate skill values are hengsao 16, hantan 24, liuye 12, pofeng 18 and leiyin 4. The separate `/10` comparator in the machine output uses the now-mapped actor/target stats and is not the earlier raw-stat `/10` run; the historical probe report preserves that original measurement.

## Build identities

| Build | `source_hash` | `setup_hash` | mapped attack/defense | mapper `ok` |
|---|---|---|---:|---|
| `npc.qinghe.chen_yu` | `854bb15f5e8c8854e8b85d2d2796074df2769c4eba195d89a8c3c5ad30bb3051` | `a7e427c2bc4683c1b2ce7ece8f55670c466b2a738c110676edb1b26d14dc2227` | 4/2 | `false` |
| `npc.qinghe.chen_yu.control` | `3f7b7c0db6fca9bd403fcb55909223bcc40f315b2dea5c1c0bf5aa3d1153c8c8` | `6e688d2f84db14a7194f5539558a1779f84ceabade3095cfbec8c5e20da05c87` | 4/2 | `false` |

The player fixture has source attack 24 and source defense 12; the detached RT preview is attack 4 and defense 2. Both build inspections remain blocked by unmapped skills/effects, stats and deck requirements.

## Median matrix

| Source skill | Target | Source defense | RT defense | Legacy median | Fixed-median hit | Delta |
|---|---|---:|---:|---:|---:|---:|
| `pofeng_dao` | Duel spar | 10 | 2 | 20 | 20 | +0 |
| `pofeng_dao` | Encircle thug | 7 | 1 | 21 | 21 | +0 |
| `pofeng_dao` | Chain-duel veteran | 14 | 2 | 20 | 20 | +0 |
| `pofeng_dao` | Stone arhat | 52 | 10 | 12 | 12 | +0 |
| `hengsao_qianjun` | Duel spar | 10 | 2 | 18 | 18 | +0 |
| `hengsao_qianjun` | Encircle thug | 7 | 1 | 19 | 19 | +0 |
| `hengsao_qianjun` | Chain-duel veteran | 14 | 2 | 18 | 18 | +0 |
| `hengsao_qianjun` | Stone arhat | 52 | 10 | 10 | 10 | +0 |
| `leiyin_quan` | Duel spar | 10 | 2 | 6 | 6 | +0 |
| `leiyin_quan` | Encircle thug | 7 | 1 | 7 | 7 | +0 |
| `leiyin_quan` | Chain-duel veteran | 14 | 2 | 6 | 6 | +0 |
| `leiyin_quan` | Stone arhat | 52 | 10 | 1 | 1 | +0 |
| `liuye_feidao` | Duel spar | 10 | 2 | 14 | 14 | +0 |
| `liuye_feidao` | Encircle thug | 7 | 1 | 15 | 15 | +0 |
| `liuye_feidao` | Chain-duel veteran | 14 | 2 | 14 | 14 | +0 |
| `liuye_feidao` | Stone arhat | 52 | 10 | 6 | 6 | +0 |
| `hantan_zhang` | Duel spar | 10 | 2 | 27 | 27 | +0 |
| `hantan_zhang` | Encircle thug | 7 | 1 | 28 | 28 | +0 |
| `hantan_zhang` | Chain-duel veteran | 14 | 2 | 27 | 27 | +0 |
| `hantan_zhang` | Stone arhat | 52 | 10 | 23 | 23 | +0 |

## Variance comparison retained as diagnostic evidence

The comparison still applies each legacy variance basis-point value to the fixed base only to quantify what the chosen fixed policy drops. It is not a proposed live variance path.

| Target profile | Skill pairs | Exact ranked distributions | Mean absolute per-rank delta | Candidate mean minus legacy mean | Largest pair mean delta |
|---|---:|---:|---:|---:|---:|
| Duel spar (defense 10) | 5 | 0/5 | 0.815 | -0.815 | 0.853 |
| Encircle thug (defense 7) | 5 | 0/5 | 0.348 | -0.348 | 0.407 |
| Chain-duel veteran (defense 14) | 5 | 4/5 | 0.078 | -0.078 | 0.391 |
| Stone arhat (defense 52) | 5 | 1/5 | 0.350 | -0.350 | 0.584 |

Across all pairs, the fixed-base variance candidate matches the full ranked distribution in **5/20** pairs. Mean absolute per-rank delta is **0.398**, and the maximum rank difference is **1** point. This supports documenting the loss; the selected policy discards variance.

## Verification

- **PASS:** Godot 4.6.2 headless probe on code revision `1275402`; 20/20 exact fixed medians and both real builds remain blocked.
- **PASS:** `test_world_sparring_mapper` 8/8 (131 assertions).
- **PASS:** `test_world_sparring_skill_candidates` 2/2 (524 assertions).
- **PASS:** `test_world_sparring_damage_probe` 1/1 (115 assertions).
- **PASS:** `check_rng.py` (249 files, zero violations), `check_lab_boundary.py` (141 files, zero violations), `check_content.py` (240 files, zero violations), `check_docs.py`, and `check_status_freshness.py`.
- **NOT_RUN:** full GUT, ordinary-input world battle, runtime candidate loading, and full-battle equivalence. `check_gd.py` could not find the expected `godot` PATH shim; the changed scripts were loaded and parsed by the focused GUT runs and the headless probe.
