# B01 world-skill damage probe

**Date:** 2026-10-05

**Measured checkout head:** `c509c96` (`codex/jianghu-next-stage`)

**Engine:** Godot 4.6.2, connected editor for this Jianghu worktree
**Scope:** formula comparison only; no world battle was started.

**Historical note:** this report records the original `/10` hypothesis before the owner selected fixed-median `/5` mapping. The current mapper state, candidate values and setup hashes are recorded in the [accepted scale-matrix follow-up](world_sparring_damage_scale_matrix_2026-10-05.md).

The repeatable probe is [world_sparring_damage_probe.gd](../../../godot/game/battle/world_sparring_damage_probe.gd). It loads the real validated `SkillDef`s and both real Chen Yu loadouts. The control build is unlocked through `LtLootLedger.learn` and `Reducer.apply`, then selected with `SkeletonGameState.set_loadout`. Both mapper inspections still return `ok: false`.

The player fixture comes from `SkeletonGameState.new_game(SkeletonGameState.BASE_SEED)` and projects to HP `120/120`, attack `24`, defense `12`, and Qi `60`. The controlled target is `sparring_thug` from the real `encounter.qinghe.duel_standoff` content: HP `110`, defense `10`.

For each source skill, the probe calls the legacy `DamagePipeline.resolve` once for every integer variance roll from `9000` through `11000` inclusive (2,001 values). It then evaluates the candidate flat value with the current RT hit equation `max(1, candidate damage + attack - defense)`. The legacy global scale is `2000` basis points; internal damage divides defense by two. Hit chance, statuses, shields, critical hits, and pincer modifiers are neutralized so this isolates hit damage.

| Source skill | Build slots | Legacy median (range) | Candidate RT hit | Delta vs median |
|---|---|---:|---:|---:|
| `hengsao_qianjun` | starting, control | 18 (16–20) | 22 | +4 |
| `hantan_zhang` | starting, control | 27 (25–30) | 26 | −1 |
| `liuye_feidao` | starting | 14 (13–16) | 20 | +6 |
| `pofeng_dao` | starting, control | 20 (18–22) | 23 | +3 |
| `leiyin_quan` | control | 6 (6–7) | 16 | +10 |

This probe shows that the catalog's uniform `floor(power / 10)` candidate does not track the legacy single-hit median consistently under the actual starting stats: four candidates exceed it, by 3–10 damage, while one is 1 below. This is a calibration signal, not a demand for identical legacy and realtime combat or an approved balance target. Damage channels, effect semantics, area targeting, cooldowns, range topology, world poise, and the world deck remain unresolved. The candidates remain outside `RtContentLoader` and must not enable B02.

The detached mapper identities at measurement time were:

| Build | `source_hash` | `setup_hash` | `mapper_ok` |
|---|---|---|---|
| `npc.qinghe.chen_yu` | `854bb15f5e8c8854e8b85d2d2796074df2769c4eba195d89a8c3c5ad30bb3051` | `65b3bd33ce594781d45ab115deca55443a13d3aca38b1ee4ab66c4c257ba368b` | `false` |
| `npc.qinghe.chen_yu.control` | `3f7b7c0db6fca9bd403fcb55909223bcc40f315b2dea5c1c0bf5aa3d1153c8c8` | `854494f304c8e80dca3d8b664559c067ab73b5f198ef86c0cb27141f1579accb` | `false` |

## Verification

- **PASS:** Godot MCP `validate_script` compiled the probe.
- **PASS:** Godot MCP executed the probe against the connected project and returned all five skill rows and both blocked build inspections.
- **PASS:** `check_lab_boundary.py` scanned 141 files with 0 violations.
- **PASS:** `check_rng.py` reported no violations for the changed probe; the probe contains no random-stream calls.
- **NOT_RUN:** the full GUT suite and ordinary-input gameplay. This diagnostic does not change runtime behavior.
