# B01 source action and contact review

Date: 2026-10-07; review baseline: `aa9f55d` (`evidence: add continuous B01 walkthrough`)

## Scope

Compared the six source skills used by Chen Yu's baseline/control builds and the Qinghe rival against their detached RT candidates. Reviewed the legacy spatial action gate, RT action/contact rules, the source skill/deck candidates, and the existing focused playtest cases. This is a static mapping review; no new GUT run was made for this note.

## Action profiles

Timings below are the current detached starting values at Chen Yu's reference speed 14. The rival's speed 13 scales its two blade profiles to 13/1/14 with counter window [9,13].

| Source skill | Source action and notable fields | Detached RT candidate | Existing contact evidence | Review result |
|---|---|---|---|---|
| Hengsao Qianjun | Attack; adjacent-all selector; range 1; cooldown 3; Qi 15; power 80 | `adjacent_all`, range 1, damage 16; 18/2/19; counter [12,18] | The center-approach test rejects the two-cell opening, then resolves one contact after moving adjacent in both alley projections. | Source and candidate both select adjacent opponents, but the cell-contact rule is an authored projection. For this exact 1v1 it yields one target. |
| Hantan Zhang | Attack; single selector; range 1; cooldown 2; Qi 10; internal power 120; chill for 2 turns at 35% | `single_adjacent`, damage 24 internal; action delay 60 ticks at 35%; 16/1/17; counter [10,16] | Focused case hits at tick 16, applies the selected delay through tick 76, then permits the next action at that deadline. | Chill becomes a fixed delay on the target's next action window. It does not dynamically apply the source −2 speed modifier. |
| Liuye Feidao | Attack; single selector; range 3; no cooldown or Qi cost; power 60 | `line_projectile`, range 3, damage 12; 10/1/12; no counter | The projectile crosses the two-cell opening and resolves against the rival in both alley projections. | The owner-selected cell-range rule deliberately reaches a start rejected by the legacy two-zone-edge action gate. |
| Pofeng Dao | Attack; single selector; range 1; cooldown 1; Qi 5; power 90 | `single_adjacent`, damage 18; 12/1/13; counter [8,12] | The focused source-blade case and viewport capture hit at tick 12 with 3242/7800; the rival shield absorbs 20 and candidate poise falls 35→32. | Candidate contact is exercised on the adjacent hold board; this does not establish source-arena contact timing or topology. |
| Pudao Kan | Attack; single selector; range 1; cooldown 1; Qi 4; power 90 | `single_adjacent`, damage 18; rival profile 13/1/14; counter [9,13] | The focused source-blade case and viewport capture hit at tick 13 with 2583/7700; Chen Yu's shield absorbs 20 and candidate poise falls 40→37. | Candidate contact is exercised on the adjacent hold board; this does not establish source-arena contact timing or topology. |
| Leiyin Quan | Control action; adjacent-all selector; range 1; cooldown 2; Qi 10; power 20; +2000 accuracy; stun for 2 turns at 95% | `adjacent_all` attack, damage 4; stun 60 ticks at 95%; 14/2/17; counter [9,14] | The Qinghe rival case applies the 60-tick stun. Against Jin'gang's exact source status, the seed-71904 contact passes the 95% effect roll but is resisted at 40/100 control toughness; the meter decays to 25 at tick 30. The Beiming comparison moves contact from tick 14 to 18 at speed 11 while preserving the seeded hit result. | This is an explicit control-to-attack action adaptation. The source has no RT startup or counter-window values. The Jin'gang result reflects the source-toughness candidate gate and selected cadence, not general Leiyin behavior. |

The two player source loadouts each contain four slots. The selected candidate uses two RT instances per source skill, producing eight-card player decks. The reference rival has two source slots and therefore receives a four-card candidate deck. These copy counts are owner-selected; source loadouts do not specify repeated-card frequency.

## Contact and authority findings

- Legacy spatial attacks use Manhattan distance within one source zone and permit a cross-zone action only across one authored portal edge. Chen Yu and the rival begin two zone edges apart. The accepted RT cell-range policy intentionally removes that cross-zone gate: Liuye's range 3 reaches the two-cell opening, while the range-1 melee profiles must approach first.
- RT attacks lock a target at action start. Melee contact resolves at the active phase; `adjacent_all` reads current cardinally adjacent opposing actors then, without a facing test. Projectiles advance through walkable cells and contact the first opposing occupant on their line. These are RT rules, not claims that the legacy spatial executor used the same contact timing.
- Focused cases cover candidate contact for all six source skills, including the Pofeng and Pudao blade assertions added after this review's original baseline. The continuous walkthrough records aggregate events; the new in-game captures provide per-skill evidence for these two contacts.
- Both legacy and candidate hit policies use the source skill accuracy modifier and target evasion. The legacy path also has surround, suppression and obstacle-cover modifiers; those are not represented by this exact 1v1 candidate. RT hit rolls use a separate versioned actor-local stream and checkpointed cursor. This review does not test loading a pre-change save.
- Fixed-median damage divided by five matches the sampled legacy medians in 20/20 skill pairs. It intentionally removes per-hit variance, so this is a selected conversion rather than full battle equivalence. Candidate poise 40/35 remains a duel-only tuning input, not a world stat.
- Speed scales the chosen RT action-cycle boundaries; it does not reproduce legacy turn initiative. Timing and counter windows have no source field and remain detached starting values.

## Mapping boundary

The real baseline and control build definitions and their two-copy candidate decks are present in the source review data. Both real-build inspections still fail closed on unresolved production mappings. Candidate skill/deck profiles remain outside the closed runtime content bundle. The source encounter also has no authored cell portal endpoints or passage width, so projection A and projection B remain provisional.

This review does not authorize a world battle entry, save mutation, settlement, or reward. The 2026-10-08 addendum records the direct Pofeng and Pudao contact evidence. Continue the source action/contact comparison while keeping both alley projections provisional.

## Evidence sources

- [`rt_world_sparring_skill_candidates_v1.json`](../../../game/battle/data/rt_world_sparring_skill_candidates_v1.json) and [`rt_world_sparring_deck_candidates_v1.json`](../../../game/battle/data/rt_world_sparring_deck_candidates_v1.json) — source snapshots, unit-labelled field audits, and candidate profiles.
- [`test_world_sparring_duel_playtest.gd`](../../../tests/unit/test_world_sparring_duel_playtest.gd) — contact, range, speed, effect and action-profile cases described above.
- [`b01_timing_profile_playtest_20261007.json`](b01_timing_profile_playtest_20261007.json) — detached phase-boundary exercise.
- [`b01_beiming_speed_contact_20261007.json`](b01_beiming_speed_contact_20261007.json) — speed 14/11 Leiyin contact comparison.
- [`b01_beiming_speed_action_profile_20261007.json`](b01_beiming_speed_action_profile_20261007.json) — latest recorded mapper gate result.
- [`b01_continuous_capture_report_20261007.json`](b01_continuous_capture_report_20261007.json) — aggregate events and viewport-capture route; not per-skill contact evidence.

## 2026-10-08 follow-up: direct source blade contact evidence

The current focused GUT suite now exercises the authored Pofeng Dao and Pudao Kan candidate cards from their exact baseline-hold decks. A fresh Godot 4.6.2 run passed 13 tests and 1,492 assertions; the [source-hashed test report](b01_source_blade_contact_gut_20261008.json) and [captured console output](b01_source_blade_contact_gut_20261008.log) preserve that run.

The [Godot in-game capture report](b01_source_blade_contact_capture_20261008.json) records both 1280×720 ViewportTexture screenshots, contact events, source-file hashes, and image hashes. Pofeng hits at tick 12 with roll 3242 against 7800 basis points; Pudao hits at tick 13 with roll 2583 against 7700. In both cases the opponent's 40-point `tiebushan` candidate shield absorbs the mapped 20 damage, while the 3-point candidate poise effect is visible in the report. See [Archived Pofeng](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-b00ef8d2cf92a970) and [Archived Pudao](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-094edd1c757d1cba).

**LIMITS:** These are deterministic detached candidate contacts on a one-cell-adjacent board. The two captures do not validate legacy contact timing, full action-shape parity, source portal cells, interior walls, balance, or world entry. B01 and B02 remain gated on the unresolved source geometry and other production mappings.

**Next:** Continue reviewing the real-build action/contact mapping beyond these two candidate contacts. Keep the alley projection detached until authoritative source geometry is supplied and reviewed.

### 2026-10-08 follow-up: exact Jin'gang Pudaokan source-card contact

Added a focused reducer case and a Godot live-viewport capture using the detached Jin'gang source-statline scenario. The boss begins at its source speed 10 with the source-derived two-copy Pudaokan deck. Its owner-selected 12/1/13 reference action profile scales to 17/2/18 ticks and counter window [12,17]. The prepared Pudaokan card resolves against adjacent Chen Yu at tick 17 with seed 71902, roll 4158 against 7700, 19 damage, and 3 poise damage; Chen Yu changes from 120 to 101 HP and 40 to 37 candidate poise. The [in-game capture report](b01_jingang_pudao_contact_capture_20261008.json) hashes the source inputs and [Archived viewport image](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-5c008e6446a59784).

**PASS:** The detached Jin'gang duel selection passed 2 tests and 1,331 assertions; the source-statline selection passed 4 tests and 131 assertions. The latter rechecks the owner-selected 30 RT ticks for both Qi regeneration and Jin'gang control-toughness decay, including the same-tick draft boundary and checkpoint restore. Godot MCP Pro compiled the capture probe, ran the scene, and reported zero editor errors. The GUT results and source hashes are in [the focused test report](b01_jingang_pudao_contact_gut_20261008.json).

**LIMITS:** The Pudaokan action is a scripted source command through the canonical RT reducer; the current NPC policy does not autonomously choose this source card. This is one fixed-seed detached candidate contact, not an NPC-policy, legacy-timing, balance, or world-entry result. The 3×3 open board does not resolve the held source portal and interior-wall geometry gate. B01 world entry and B02 remain closed.

**Next:** Continue production-deck mapping and the remaining real-build action/contact review outside the topology seam. Keep world entry and B02 closed until authoritative portal endpoints and interior walls are supplied and reviewed.

### 2026-10-08 follow-up: Chen Yu Benlei versus Jin'gang source statline

Added a focused reducer case and Godot in-game viewport capture for Chen Yu's conditional source Benlei Dao card against the detached Jin'gang source-statline scenario. With seed 71902 and the owner-selected source-speed ratio, the card uses a 12/1/13 tick action profile and contacts at tick 12 on deterministic roll 1724/8100. The event records thunder resistance −10000 bp (20000 bp factor), flat reduction 10, and Huiyan's 25000 bp critical; the mapped fold resolves 15 + 4 − 3 − 10 = 6, then thunder weakness doubles it to 12 and the critical to 30. Jin'gang moves from 280 to 250 HP and from 35 to 32 candidate poise. The [capture report](b01_jingang_benlei_contact_capture_20261008.json) pins source and image hashes; see the [Archived 1280×720 Godot viewport capture](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-1cebd54155c8de10).

**PASS:** Godot 4.6.2 / GUT 9.6.0 passed the focused reducer selection (1 test, 44 assertions). Godot MCP Pro compiled the capture probe, ran its scene through the game viewport, and reported zero editor errors. The [GUT output](b01_jingang_matchup_contact_gut_20261008.log) and [source-hashed evidence manifest](b01_jingang_matchup_contact_gut_20261008.json) preserve the run.

**LIMITS:** This is one scripted deterministic candidate contact on an open detached 3×3 board. The source conditional card is invoked through the reducer; the NPC policy did not choose it. The result establishes no legacy timing equivalence, balance, full battle equivalence, source arena topology, or world-entry readiness. Jin'gang's 35 poise is approved candidate tuning, not a world-source stat. B01 world entry and B02 remain closed pending authoritative portal endpoints and interior-wall geometry.

**Next:** Continue production-deck mapping and the remaining source action/contact review outside the topology seam. Keep world entry and B02 closed pending authoritative source geometry.

### 2026-10-08 follow-up: full detached Leiyin control duel

Ran the entire two-copy control build against Jin'gang on the detached open 3×3 candidate board, using the owner-selected 30 RT ticks for both Qi regeneration and control-toughness decay. The fixed seed 71904 resolves deterministically to defeat at tick 2,787: Chen Yu has 0/120 HP and Jin'gang 120/280. The trace records 127 actions, 122 hits, 39 misses, 38 Qi regeneration events, and 160 damage dealt by Chen Yu against 120 by Jin'gang. Leiyin's three chance-passing stun attempts occur at ticks 21, 711 and 2,510; each starts at zero toughness, adds 40 against a threshold of 100, and is resisted. The [GUT report](b01_jingang_leiyin_detached_duel_gut_20261008.json) reproduces the final state hash on a second run.

The [Godot capture report](leiyin_full_duel_20261008/capture_report.json) records 2,796 live `ViewportTexture` frames at 30 fps, the keyframe hashes and the matching terminal state hash. The [Archived narrated chapter](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-589158d49f40ea54) shows the continuous full duel; the [Archived refreshed walkthrough](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-c044fcd87f184904) and [evidence manifest](../../../../reports/next_stage/b01/leiyin_jingang_auto_duel_20261008/evidence_manifest.json) preserve narration, subtitles, source hashes and media metadata.

**PASS:** Godot 4.6.2 / GUT 9.6.0 passed 1 test and 5,645 assertions with 0 failures; two same-seed auto traces matched. Godot MCP Pro compiled and played the full capture scene with zero editor errors. The capture and media manifest verify the same final state hash and include the per-tick frame sequence.

**NOT_RUN:** Full GUT suite, human-input playtest, and player-controlled balance review. No world battle, persistent save, settlement, reward, or production encounter path ran.

**LIMITS:** This is one automated policy trace, not a human-input or balance result. The candidate action cycles, automatic policy, two-copy deck frequency, Qi/toughness cadence, poise and open board remain tuning choices; the loss does not isolate any one skill as the cause. B01 world entry and B02 remain closed pending authoritative portal endpoints and inner-wall geometry.

**Next:** Keep this loss as a reproducible policy baseline while continuing production-deck and action/contact mapping outside the held topology gate.

### 2026-10-08 follow-up: source Hantan chill delays Jin'gang's future window

Added a focused reducer case and live Godot viewport capture for Chen Yu's source Hantan Zhang card against the detached Jin'gang source-statline scenario. With seed 71903, Hantan contacts at tick 16 on roll 2161/8100 and its 3500 bp action-delay effect applies. Jin'gang's current Pudaokan action continues from its tick-6 windup to its original ready tick 43; the candidate chill delays the next action window to tick 103, exactly 60 RT ticks later. The target's HP changes 280→238 and candidate poise 35→30. See the [capture report](b01_jingang_hantan_contact_capture_20261008.json) and [Archived 1280×720 Godot viewport image](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-997995bd9efea8eb).

**PASS:** Godot 4.6.2 / GUT 9.6.0 passed the focused reducer selection (1 test, 47 assertions). Godot MCP Pro compiled the probe, captured its scene through the game viewport, and reported zero editor errors. The [GUT output](b01_jingang_hantan_contact_gut_20261008.log) and [source-hashed manifest](b01_jingang_hantan_contact_gut_20261008.json) preserve the deterministic result.

**LIMITS:** This is one scripted candidate action on an open detached 3×3 board. The capture does not establish NPC card choice, legacy timing equivalence, battle balance, source arena topology, or world-entry readiness. It confirms the candidate's future-window delay while the target's already-running action continues. B01 world entry and B02 remain closed pending authoritative portal endpoints and interior-wall geometry.

**Next:** Continue the remaining source action/contact and production-deck mapping outside the held topology seam. Keep world entry and B02 closed pending authoritative source geometry.

### 2026-10-08 follow-up: Leiyin contact against Jin'gang source control toughness

Added a separate content-loader bundle for Chen Yu's four-slot control build against Jin'gang's exact detached source statline. The two-copy Leiyin card contacts at tick 14 with roll 2259/9900 and deals 1 HP damage plus 2 candidate poise damage. Its 9500 bp effect roll passes, but one 40-point attempt does not meet Jin'gang's mapped 100-point control-toughness threshold, so no stun is applied. At tick 30 the selected cadence regenerates Chen Yu/Jin'gang Qi by 6/4 and decays the boss meter from 40 to 25 without advancing RNG. The [capture report](b01_jingang_leiyin_contact_capture_20261008.json), [focused GUT report](b01_jingang_leiyin_contact_gut_20261008.json), and [Archived 1280×720 Godot viewport screenshot](../../../../reports/ARCHIVED_GENERATED_MEDIA.md#media-cbc819ebddf088ab) pin the result.

**PASS:** The production content loader accepts the separate experiment bundle. Godot 4.6.2 / GUT 9.6.0 passed the focused reducer selection (1 test, 75 assertions). Godot MCP Pro compiled the probe, played its scene through the live game viewport, and reported zero editor errors. The GUT log and source SHA-256 values are included in the evidence reports.

**LIMITS:** This is one scripted candidate contact on an open detached 3×3 board. It does not establish later Leiyin attempts crossing the toughness threshold, a complete boss fight, legacy timing equivalence, balance, arena topology, or world-entry readiness. Poise 40/35 remains duel tuning only. B01 world entry and B02 remain blocked pending authoritative portal endpoints and inner-wall geometry.

**Next:** Continue production-deck mapping and detached action/contact review. The exact Leiyin/Jin'gang contact is now appended to the narrated B01 walkthrough; world entry and B02 stay closed pending authoritative source geometry.
