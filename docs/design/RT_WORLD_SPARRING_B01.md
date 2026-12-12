# Realtime world sparring — B01 build-mapping gate

Status: **inspection gate and damage-probe evidence pass; playable world mapping remains blocked**. This is a source-backed integration note, not game art or gameplay evidence.

## Inputs and authority

`WorldSparringMapper.inspect` and `inspect_duel` receive the canonical `SkeletonGameState`, validated legacy `BattleAssembler.load_libs()` definitions, the real `SkeletonGameState.load_item_defs()` catalog and `content_hash` from `RtContentLoader`. Optional `skill_candidate_catalog` and `deck_candidate_catalog` inputs supply the detached B01 profile and deck audits for both participants. The mapper reads the selected `player.loadout_id`, checks its `SkeletonGameState.is_build_unlocked` gate, and derives the candidate skill set from that validated `LoadoutDef.slots[]` sequence. `inventory.learned_skills` can satisfy a build unlock but never adds unslotted cards; item `grant_skill_ids` remain ledger-only under loot v1. The mapper also reads equipment and projected equipment stats. It does not change the world state, create a battle or select an RT demo deck.

The output pins two different things:

- `source_hash` is `StateHash.of` over the complete world state, so it detects any canonical world change.
- `setup_hash` is `StateHash.of` over a detached combat preview, including mapping version, scenario ID, RT content hash, selected real loadout and its real skill/passive/item definitions and projected stats. When supplied, each selected source-matched experiment profile and deck entry is pinned, including exact source-slot order, card instances and deck-entry hash. Candidate decks remain outside `RtContentLoader`, so they change the detached setup hash without changing the shared static RT content hash.

Neither hash authorizes battle entry. The result stays `ok: false` until every blocker has a reviewed mapping.

The canonical player record stores `player.loadout_id` but has no separate character ID. The protagonist identity therefore comes from `SkeletonGameState.PLAYER_LOADOUT`, while the selected build remains the live `player.loadout_id`. Mapping version 3 pins both in `setup_preview.world_identity` with the stable RT actor key `world_player`; switching to the unlocked control build changes the selected loadout and setup hash without changing Chen Yu's world identity.

Mapping version 25 also pins the selected-build skill policy: `player.loadout_id` chooses one validated `LoadoutDef`; its ordered slots are the only source skills for this candidate setup. Learning an unlock manual enables that build but does not silently select it or compose extra cards into the currently selected build. Candidate decks bind to the selected slot sequence and remain experiment-only.

## Real builds inspected

The tests use the starting `npc.qinghe.chen_yu` build and `npc.qinghe.chen_yu.control`. The latter is unlocked through the real `item.manual.fugu_zhang_pu` definition, `LtLootLedger.learn` and `Reducer.apply`, then selected through `SkeletonGameState.set_loadout`.

Both builds currently have explicit blockers:

- Detached schema-valid profiles now cover the exact player skill slots, cooldowns, hit chance, selected effects and owner-selected two-copy starting deck policy. Their selected startup/active/recovery values have been exercised in detached action starts, including the control build at equipment-adjusted speed 11. The [current-profile duel capture](../../godot/reports/next_stage/b01/b01_current_profile_playtest_evidence_20261007.json) pins the candidate/test inputs and records 603 reducer steps, 20 Godot viewport captures, and a valid 603-step replay transcript through the tick-600 draft. This is scripted candidate evidence only: legacy timing equivalence, human pacing and balance remain unvalidated; source action shape, target reach/contact and cell topology are not fully mapped or reviewed. No candidate IDs enter runtime content.
- The owner-selected cooldown policy counts each actor's future action windows. The mapper supports the exact Leiyin one-stack skip-action stun and Hantan chill as 60-tick starting candidates (two source turns × 30 ticks), and the RT kernel supports their bounded durations and basis-point chances. Chill is an action-window delay candidate; it does not reproduce legacy initiative. Both durations still need gameplay tuning.
- The owner-selected accuracy policy maps each source skill's `accuracy_mod` plus target evasion through the versioned `legacy_skill_evasion_v1` formula and actor-local checkpointed RNG stream. The exact one-on-one duel has zero surround, suppression, pincer and cover modifiers; group-context formulas remain unsupported.
- `mindlaw.tiebushan` maps to a ruleset-gated `on_hit_taken` shield reaction: it grants 40 shield before the accepted hit's damage and has three charges. Other passive trigger/effect combinations remain unsupported.
- World `stamina` is retained in the detached preview but is not a legacy combat input: `BattleAssembler._unit_state` omits it and `BattleSim` has no stamina consumer. Evasion maps directly into candidate hit resolution. The owner-selected `source_ratio_v1` candidate carries effective source speed into action-cycle timing, with Chen Yu's 14 as reference; it does not reproduce legacy turn order. A reducer-equipped Beiming accessory lowered the real control build to speed 11 and produced a Leiyin 18/3/21 tick profile with counter window [12,18] in the detached candidate. This verifies one cross-layer mapping path, not legacy timing equivalence or balance. World state still has no authoritative poise/poise-maximum source.
- Detached deck candidates preserve both selected player loadouts and the rival's source slots. The owner selected two instances per source skill as a starting frequency; legacy loadouts do not define copy counts, so deck content stays outside runtime until gameplay review and the full mapping gate pass.
- Equipped-item statuses need explicit support if a world inventory supplies them. `LtItemDef.grant_skill_ids` are ledger-only in loot v1 and do not enter the legacy battle loadout; B01 records them as provenance without adding battle cards. Active-build skill selection is source-backed from the current `player.loadout_id` slots; automatic composition from other learned skills remains out of scope. The authored RT deck remains unresolved.
- The real `npc.qinghe.boss_jingang` loadout uses `stance=kill`. The legacy executor adds no stance-specific hidden or fallback row for `kill`, and the real Pudaokan source slot is selected even when an exit exists. Mapping version 30 pins this source action priority beside the detached RT `npc` control mode, `rt_policy_v1`, and nearest-enemy prepared-card selector. ADR-0020 makes the RT policy authoritative for new realtime combat; the legacy order remains source provenance and is not claimed as behaviorally equivalent. `breakout` remains geometry-gated.
- Both supported Chen Yu player builds also use `stance=kill`. Mapping version 30 pins each selected loadout's exact slot order and the shared legacy action priority in the setup hash. Its detached policy candidate records player modes `manual`, `assist`, and `auto`, with `rt_policy_v1` applying to automated choices. ADR-0020 makes those realtime modes authoritative for new combat; the legacy ordered-slot scan remains provenance, with no behavior-equivalence claim. Other stances remain unmapped; `breakout` remains geometry-gated.

### Source-to-RT field audit

| World source | RT candidate | Current meaning / gate |
|---|---|---|
| `SkeletonGameState.PLAYER_LOADOUT` + `player.loadout_id` | `setup_preview.world_identity` | Fixed protagonist ID is distinct from the selected build ID; the RT actor key is `world_player`. |
| `player.loadout_id` + `inventory.learned_skills` + `LoadoutDef.slots[].skill_id` | `skill_selection_mapping_policy` and selected slot candidate deck | `is_build_unlocked` gates the selected build; its exact slot order supplies skills. Learned skills and item grant IDs do not append cards. |
| `player.stats.hp` | actor `stats.hp` | Direct current value; never refill from the seed. |
| `player.hp_max` | actor `stats.hp_max` | Direct independent maximum. |
| `player.current_qi` | actor `stats.qi` | The durable current resource enters the detached RT actor without refilling it. Legacy automatic battles still initialize their battle-local Qi from `inner`; their historical assembler parity applies only when the world resource is full. |
| effective `player.stats.inner` | actor `stats.qi_max` | The unchanged source cap sets the actor maximum and the minimum future ruleset `qi_cap`. RT settlement must not write spent Qi into `inner`. |
| `EncounterSetup.units[].qi_regen` | schema-v9 `qi_regen_per_legacy_turn` plus schema-v8 `legacy_turn_ticks` | `inspect_duel` pins the exact player/rival source values (6/5) with the owner-selected 30 RT ticks per legacy turn. The detached Jin'gang source-statline scenario separately pins the boss source value 4. Qi is capped by actor `qi_max` and ruleset `qi_cap`; the candidate is outside runtime world battle entry. |
| projected player `attack`, `defense` | actor `stats.attack`, `stats.defense` | The detached player preview applies `floor(source / 5)` under the accepted fixed-median policy. The candidate matrix applies the same conversion to real target defense; internal hits halve the mapped value. Raw player values remain in `effective_stats`; per-hit legacy variance is intentionally discarded. |
| `stamina` | source preview only | The legacy `BattleAssembler._unit_state` does not copy stamina into the combat actor, and legacy combat has no stamina consumer. Keep the effective world value in the source preview and setup hash; omit it from RT combat without a blocker. |
| projected `speed` | schema-v5 actor `stats.speed` and ruleset-v4 `source_ratio_v1` | Preserve the effective source value. Scale cumulative action phase boundaries as `ceil(base_tick * 14 / source_speed)`; speed 14 retains authored RT timing, while 13 and equipment-adjusted 11 lengthen the cycle. This does not reproduce legacy initiative. Chill remains its separately selected action-window delay effect. |
| projected `evasion` + `SkillDef.accuracy_mod` | actor `stats.evasion` + card `accuracy_mod_bp` | Evasion is an identity candidate input. The owner-selected `legacy_skill_evasion_v1` policy computes `clamp(8500 + accuracy_mod_bp - evasion * 100, 500, 9900)` with an actor-local checkpointed hit stream. Context modifiers are proven zero only for the one-on-one `duel_rival`. |
| poise | `rt_actor_stat_preview.poise` / `poise_max` | World characters and `EncounterSetup` have no poise source. The exact 1v1 uses owner-selected 40/40 player and 35/35 rival candidate tuning; this is not a world stat or a group mapping. |
| `mindlaw.tiebushan` | actor `passive_reaction` | The exact source trigger, shield amount and three-charge budget are preserved. RT applies the shield before each accepted hit in stable contact order; other passive profiles remain blocked. |
| `LoadoutDef.stance=kill` | Candidate-only source action priority and `RtScenarioDef.units[].control_mode=npc` | Mapping version 30 independently pins the source profile and RT policy version. Legacy `kill` adds no hidden or fallback stance row, then scans source slots in order before basic-attack/move/idle fallback. The detached policy uses its prepared-card selector and nearest-enemy behavior. Under ADR-0020, this is an intentional realtime policy divergence; source action priority remains provenance and equivalence is not claimed. `breakout` remains blocked on source geometry. |
| equipped `status.beiming` | ruleset-gated actor `hit_effects` profile | The real accessory grants the exact permanent status with `qi_steal_bp=5000`; the mapper emits `{source_status_id, qi_steal_bp}` only while all other source combat fields are neutral. The RT kernel transfers `floor(min(projected defender Qi, actual hp_loss) * 5000 / 10000)` in stable `hit_key` order. A future world ruleset must set `qi_cap` high enough for the mapped actor and enable `qi_steal`; the current Causeway demo cap is 10. |
| legacy skill `power`, `cooldown`, `effects` | RT card fields/effects | Power uses fixed-median `/5`; cooldown N counts N future action windows opened by that actor. Exact Leiyin stun and Hantan chill profiles map their source chances and two-turn durations to 60-tick starting candidates. These durations need gameplay tuning; each skill's action profile still blocks the build. |
| `LoadoutDef.slots[].target_rule` + `SkillDef.range` | `rt_skill_target_preview` | Legacy target membership comes from the consumed slot selector and range; `SkillDef.aoe` is parsed/serialized but has no legacy `BattleSim` consumer. In the exact `duel_rival` pair preview, source roles are copied by identity into candidate RT actor roles. Nearest, lowest-HP, and priority-controller target identities map because each actor has only one opponent; the current duel has no controller role, so that selector has no eligible rival. The owner-selected RT cell range and two-cell Liuye reach are exercised in both provisional projections, including rendered projectiles. Authoritative portal cells, inner walls, and the full board projection remain gated; group ranking remains unsupported. |

The detached Jin'gang source-statline scenario also pins the dynamic `status.qinghe.jingang_bufang.control_toughness` values as a candidate profile: threshold 100, +40 per successful root/stun attempt, and 15 decay per 30-tick source turn. Below threshold, a chance-passing control attempt is resisted; an attempt that reaches threshold is accepted and resets the meter. Qi regeneration and meter decay run before a boundary-tick draft or combat action. These timings are owner-selected starting rules, and the profile does not fill out the boss build or unblock world entry.

The baseline kit has `hengsao_qianjun` (all adjacent, power 80, Qi 15, cooldown 3), `hantan_zhang` (chill chance 3500/10000 for two legacy turns, power 120, Qi 10, cooldown 2), `liuye_feidao` (range 3, power 60, free), and `pofeng_dao` (power 90, Qi 5). The unlocked control kit replaces the first slot with `leiyin_quan` (all adjacent, stun chance 9500/10000 for two legacy turns, power 20, Qi 10, cooldown 2). Both inherit `tiebushan`, which grants a 40-point shield on hit taken for three charges. These are exact source definitions; the candidate RT timings are experimental values, not an equivalence claim or balance prescription.

### Candidate skill conversions — experiment only

`godot/game/battle/data/rt_world_sparring_skill_candidates_v1.json` records schema-valid RT skill candidates for the six unique skills across both player builds and the authored rival. The catalog is deliberately outside `RtContentLoader`'s closed runtime bundles. Its source snapshots are checked against validated legacy `SkillDef`s; each real build's exact slots and target rules are checked by `test_world_sparring_skill_candidates`.

| Field | Candidate treatment | Gate |
|---|---|---|
| `qi_cost` | Identity: one legacy Qi point to one RT Qi point. The parse-only schema check uses cap 20 so the source 15 cost is representable. | The selected world ruleset must allow the mapped `inner`-based Qi maximum; the existing Causeway cap 10 is not suitable for Chen Yu's starting inner 60. |
| `power` | `floor(power / 5)` into candidate RT flat damage points. | Accepted fixed-median mapping, exact on the sampled 20 skill/target medians. Candidate skills remain experiment-only until the other build fields are mapped. |
| `damage_type` | Category identity into `RtSkillDef.damage_channel`; physical stays the omitted default and internal is explicit. | The kernel carries both channels. The selected fixed-median policy intentionally drops legacy per-hit variance. |
| `cooldown_action_windows` | Set remaining cooldown to N on use. When the same actor next returns to idle after an action, decrement before skill checks; the skill is available at zero, so N=1 is ready at the next such window. Zero means no wait. This is not elapsed time and needs no random draw. | Supported by schema-v2 `RtSkillDef`, actor-local deck state and deterministic action rules. |
| Startup / active / recovery | Owner-selected candidate profiles in 60 Hz RT ticks, with counter windows where proposed; the legacy source has no equivalent frame timing. | The candidate phases and speed-ratio scaling now pass a detached reducer/viewport playtest. They remain unvalidated tuning values and are independent of cooldown. |
| Skill action range | Owner-selected copy of `SkillDef.range` into RT board-cell Manhattan reach. Liuye Feidao's range 3 reaches the two-cell opening. | Intentional realtime divergence: legacy action reach rejects this opening across two zone edges. The numeric rule is selected; gameplay feel and projectile presentation remain under review. |
| Area / target rules | Single-target profiles use `single_adjacent`; schema-v2 candidate cards bind `nearest_enemy`, `priority_controller`, or `lowest_hp_enemy` per instance. The experiment-only `adjacent_all` shape selects every living opponent in a cardinal neighbor cell at contact time, ignores facing and the action-start anchor, and uses the per-action hit ledger to prevent repeat hits. | One-opponent target identity is pinned for the exact duel, with role filters copied from the source. `adjacent_all` contact remains an experiment assumption pending topology and gameplay review; group ranking remains unsupported. These candidates do not authorize a sparring battle. |
| Effects | Leiyin stun carries 9500/10000 chance and Hantan chill carries 3500/10000; both two-turn source durations map to 60 RT ticks under the owner-selected 30-tick starting value. | Kernel duration semantics and chance fields are supported for these exact profiles. Durations still need gameplay tuning; other effect/status combinations remain blocked. |
| Accuracy / evasion | Identity candidate mapping for source accuracy modifier and actor evasion; the selected formula uses a versioned per-actor hit RNG stream. | Kernel and checkpoint behavior are tested. Context modifiers are zero for the exact one-on-one duel; group encounters remain unsupported. |
| Chill | One source chill stack maps to a 60-tick delay of the target's next foreground action window at its source 3500-bp chance; any active commitment finishes first. | Owner-selected action-window meaning; duration remains a gameplay tuning value and does not reproduce legacy initiative. |
| Speed | Effective source speed is carried on the actor; every cumulative action phase boundary uses reference speed 14 divided by that actor speed with integer ceiling. | Ruleset-v4/scenario-v5 candidate kernel support and selected mapping; phase values still need gameplay timing review and do not reproduce legacy turn order. |
| Poise | Exact duel candidate uses 40/40 for the player and 35/35 for the rival. | Owner-selected tuning values are pinned only in the exact pair preview and hashes. They need gameplay validation; world characters still have no poise source, and group encounters remain blocked. |

Every audit row includes source/target units, a conversion or explicit `none`, status and missing-field handling. `test_world_sparring_skill_candidates` checks source-channel round trips and the accepted `/5` candidate values. The fixed-median choice preserves the sampled median, not the full legacy damage distribution. When the optional catalog is supplied, the mapper verifies the source snapshot and mapped damage, channel, cost, cooldown, accuracy, range and effects, then records only the exact candidate profile in the detached preview. It reports `experiment_only_world_skill` for those profiles; a missing or mismatched profile remains `unmapped_world_skill`. Both remain blockers, and candidate IDs stay absent from factory inputs and loaded RT content. No world deck or battle entry was added.

Mapping version 21 adds selected profile hashes to the player and rival participant setup pins without changing `RtContentLoader.content_hash`. A timing edit in a selected player profile changes the pair and player setup hashes but leaves the rival participant hash, canonical world state and shared RT content unchanged. This is an experiment provenance pin only; it does not promote skills or decks into runtime content.

The prior preview's `mapping_version` 4 pinned the fixed-median divisor and scaled detached attack/defense previews. Tests compare the two real setup hashes, preserve a wounded HP value, and fingerprint the shared RT definitions before and after inspection. A distinct hash and unchanged bundle are necessary checks, not evidence of a playable mapping.

The RT effect contract supports bounded `root`, `stun` and selected `action_delay` candidates using existing duration limits, action interruption and movement rules. Chance uses independent per-actor streams, leaving deck-shuffle cursors unchanged, and checkpoints pin their state. `WorldSparringMapper` supports the validated one-stack Leiyin stun and Hantan chill profiles at the owner-selected 30-tick-per-turn starting value; any changed status shape, stack count, or duration outside the RT budget stays blocked. The chill action delay does not reproduce legacy speed order. The exact `tiebushan` on-hit shield resolves before damage and spends at most three charges. These supported effects do not make either real loadout playable.

An AC-08 preparation slice now seeds the real catalog item `item.hidden_weapon.xiuli_jian` as owned in the test fixture, then equips it through `LtLootLedger.equip` and `Reducer.apply`. The detached preview projects its `+4 attack` exactly once, retains the wounded `83` HP, keeps base world attack separate, and leaves the canonical state unchanged. This improves equipment projection evidence; it does not authorize battle entry while the other B01 mappings are unsupported.

The adapter reports these reasons instead of silently dropping them. The AC-09 read-only preflight view renders that detached inspection and, through `inspect_duel`, also pins the authored rival from `SkeletonMain.menu_battle_setup`. It shows both participant identities and source HP/Qi while keeping each participant's setup hash separate against the same static RT content hash. The authored narrow-alley zones and transitions remain an explicit blocker until a reviewed RT cell/portal projection exists. Start remains disabled unless mapping and a host-provided B02 route pass. A complete mapping still emits intent only: the host must inspect live state again before entry.

The current WorldScreen exposes this inspection for the real Qinghe rival tile. Main revalidates the live world screen and canonical tile, assembles the existing source duel, and calls the game-layer `WorldSparringPreflightService` to load the pinned RT content identity and experiment-only skill catalog. Main presents the result with `route_ready=false` and does not connect the view's start signal to a battle route. The fresh-start scene remains a capture fixture; the in-game integration probe exercises the real Main and WorldScreen path, confirms the state/save/RNG stay unchanged, and records the disabled start control and mapping blockers.

### Equipment effects and legacy item skill grants

Mapper version 6 pins each equipped `grant_status_id` to its validated legacy `StatusDef`, fails closed if the definition is missing, and maps the exact Beiming Qi-steal profile. If the source status gains any other combat mechanic, the mapper restores the status blocker. Equipped `grant_skill_ids` are retained in preview provenance under `legacy_ledger_only_v1`; loot's v1 contract does not add them to the battle loadout, so they are not a current combat blocker and never become RT cards. The selected loadout's actual skills still require complete profiles and an authored world deck.

The experiment-only [equipment candidate catalog](../../godot/game/battle/data/rt_world_sparring_equipment_candidates_v1.json) records the exact `status.beiming` Qi-transfer formula from `DamagePipeline` and its item source. The RT kernel accepts the source status ID and basis-point rate in a ruleset-gated actor `hit_effects` profile. It uses actual HP lost after guard and shield handling, the target's projected Qi, full defender loss, and attacker-cap behavior. Simultaneous contacts use the existing ascending `hit_key` order for projected HP/Qi, then commit in the owning reducer batch. The effect adds no RNG draw, and the actor profile is state-hashed and checkpointed. The mapper emits the profile and maps `inner` to `qi_max` by the legacy assembler's identity rule; it reports the minimum required ruleset cap and effect opt-in.

The [world sparring ruleset candidate](../../godot/game/battle/data/rt_world_sparring_ruleset_candidate_v1.json) uses `qi_cap=60`, which covers both current Chen Yu build previews (`inner=60`) and the reference spatial-duel rival (`inner=50`). Its effect gates include the selected Leiyin stun and Beiming Qi-steal profiles; schema-v4 rulesets pin hit chance and source-speed policies, and schema-v5 scenarios carry evasion and effective speed. The speed reference is Chen Yu's 14; the source rival uses 13, while Beiming Pei reduces Chen Yu to 11. The fixed 60 Hz clock comes from `RtTickClock`; five offers with up to three picks and a three-card prepared queue follow the accepted one-page design. The owner selected two instances per source skill as the starting candidate frequency, yielding eight cards for each four-slot player build. This is not a legacy source frequency or a balance result; candidates stay detached pending gameplay review.

The [world sparring deck candidates](../../godot/game/battle/data/rt_world_sparring_deck_candidates_v1.json) retain the baseline and reducer-unlocked control slot order and parse through production `RtDeckDef` schema v2. They bind nearest selectors to Hantan and baseline Pofeng instances, priority-controller to Liuye, and lowest-HP to control Pofeng. The catalog remains outside `RtContentLoader`. The 600-tick draft period, eight-tick cell movement and 64-cell board limit remain Causeway experiment values pending review against an actual world arena. Recheck `qi_cap_min` against every future setup; source action shape, range, authored timing, poise, deck integration and group context remain unresolved.

#### Source slot count versus five-offer draft

The source loadouts expose four ordered skill slots and no card-instance frequency. `RtRulesetDef` allows deck sizes from 1 to 64, but requires `draft_offer_size <= deck_size`; the accepted five-offer design therefore requires at least five deck instances. A one-instance-per-source-slot transcription has four cards and can offer at most four. Keeping five offers requires at least one authored duplicate or a fifth non-source card, while the current deck schema allows at most two instances of each non-ultimate skill. The owner selected two copies per source skill as the B01 starting policy, yielding the existing eight-card candidate. It remains a candidate for gameplay tuning, not a legacy world-build fact. Keep it outside runtime content until the real-build and arena review is complete.

`DeckRules` fixes the opening-core instance in the initial five-card offer and takes four of the other seven instances from its deterministic shuffle. For an eight-card candidate with two instances per source skill, there are `C(7,4)=35` possible four-instance subsets after the core is fixed. Only 20 include all three other skill types, so an initial offer exposes all four source skills in 20/35 cases (57.1%) and omits at least one in 15/35 cases (42.9%). This is a combinatorial candidate audit, not a frequency recommendation or RNG calibration.

The inspection pins each selected legacy `SkillDef` exactly and names its slot's legacy `target_rule`. The baseline `{"type":"damage"}` effect is represented by `SkillDef.power` and the legacy damage resolver, so it stays covered by the skill conversion blocker instead of being mislabeled as an unknown standalone RT effect. The exact Leiyin stun and Hantan chill profiles, cooldown policy, and accuracy/evasion policy now have detached candidate mappings with kernel evidence. The generic player-only `inspect` keeps target rules blocked without an encounter roster. `inspect_duel` maps single-target ranking and bounds `all_adjacent_enemies` to zero or one rival only for its exact one-opponent setup; cell contact and topology remain separate gates. Authored action timings remain unresolved.

### Damage candidate probe — 2026-10-05

The source-bound [damage probe](../../godot/game/battle/world_sparring_damage_probe.gd) compares all five skill candidates across the real starting and reducer-unlocked control builds. It uses Chen Yu's actual new-game stats and the real `duel_standoff` sparring target, sweeping all 2,001 legacy damage-variance rolls for each skill through `DamagePipeline.resolve`.

The earlier uniform `floor(power / 10)` catalog was replaced after the controlled probe showed inconsistent median deltas. The original measurements remain in the [probe report](../../reports/next_stage/b01/world_sparring_damage_probe_2026-10-05.md); the accepted policy and current mapped previews are recorded in the [scale-matrix report](../../reports/next_stage/b01/world_sparring_damage_scale_matrix_2026-10-05.md). The catalog remains outside runtime content and both real build inspections remain `ok: false`.

### Derived scale-preserving matrix — experiment only

The probe compares all five source skills across four real target profiles: the duel spar (defense 10), encircle thug (7), chain-duel veteran (14), and stone arhat (52). It derives a divisor of five from `DamagePipeline.BP_MAX / BattleSim.DAMAGE_SCALE_BP`, maps source power, attack, defense and armor penetration independently with floor division, then applies the source damage channel's defense rule. The selected `/5` fixed-median policy matches all 20 sampled medians, with mean absolute median delta 0.0. The detached mapper now exposes the same `/5` attack/defense preview, while candidate skill damage uses `floor(power / 5)`.

The complete matrix and formula assumptions are in the [scale-matrix report](../../reports/next_stage/b01/world_sparring_damage_scale_matrix_2026-10-05.md). The full variance distribution matches in 5/20 pairs (mean absolute rank delta 0.398, maximum 1 damage point), so the selected policy intentionally discards variance. `test_world_sparring_damage_probe` now checks the mapped preview and all 20 median matches. This is hit-formula evidence, not full battle equivalence: remaining skill effects, authored action timings, other target semantics, world stats/poise and the world deck remain unmapped. Both builds remain `ok: false`, candidate IDs remain outside runtime content, and B02 remains blocked.

## Verification

An earlier six-suite B01/C01 focused snapshot passed 16/16 tests and 197 assertions: mapper 6/67, tiebushan 2/29, stun 4/46, net 1/15, C01 scenario 1/17 and companion-order pressure 2/23. That snapshot covered repeatable hashes, unchanged canonical input, both real builds, stable Chen Yu identity across build selection, distinct setup hashes, wounded HP preservation, one-time supported gear projection, exact tiebushan projection, missing/unsupported passive rejection, fail-closed missing definitions, the explicit stun-duration blocker and no demo-card IDs. Earlier baseline runs recorded `test_skeleton_main` 192/192 and `test_save_manager` 51/51; they were not rerun in that snapshot. These are logic tests only. They do not show a realtime world battle, save recovery, UI route or human playtest.

The AC-08 mapper follow-up passes `test_world_sparring_mapper` 8/8 (145 assertions) on Godot 4.6.2. It equips the real `item.accessory.beiming_pei` through the loot ledger and reducer, then checks its `+6 attack`, `−3 speed`, canonical `status.beiming`, and granted `skill.hidden_weapon.liuye_feidao` in the detached preview. The source-slot audit verifies every skill selected by both real builds is pinned as its exact validated `SkillDef`, and each selected legacy target rule remains a named blocker. Current HP stays at 83 and inspection leaves the canonical world state and RT content unchanged.

The live RT viewport recorder at `godot/tools/evidence_viewport_recorder.gd` compiled in the running Godot editor and saved a 40-frame, 640x360 smoke capture from the live game viewport. That validates capture plumbing only; the capture is a draft screen, not a gameplay walkthrough.

The accepted cooldown mapping passes `test_rt_b01_action_window_cooldown` 3/3 (47 assertions) on Godot 4.6.2, covering zero-default compatibility, the selected actor-window count, hard-control exit, unchanged RNG cursors, and checkpoint preservation. `test_world_sparring_skill_candidates` passes 2/2 (570 assertions), with all five source skills parsed and their cooldown rows kernel-supported. `test_world_sparring_mapper` passes 8/8 (131 assertions); its blocker now names the remaining incomplete action profile without mislabeling cooldown support. A full GUT run before adding the hard-control case passed 3166/3167 tests; `test_main_routes_one_report_back_to_town` reproduced as the sole failure when its screen suite ran alone. That test reads the preserved `user://test_qinghe_living_town/save.json` at save version 9 while this checkout supports version 7. The save remains untouched, and the full regression gate is not green. Neither real build is promoted; B02 remains closed.

The current source-mapping follow-up pins world `inner → qi/qi_max` against the legacy assembler, maps the exact Beiming profile, and removes the stale Qi-maximum blocker from the skill catalog. On Godot 4.6.2, mapper tests pass 8/8 (145 assertions), the equipment source audit passes 1/1 (37 assertions), the skill-candidate audit passes 2/2 (578 assertions), and a combined eleven-suite B01/C01 run passes 35/35 (1,022 assertions). Godot CLI `--check-only -s` passes for all nine changed runtime and test scripts. `check_rng.py` reports 0 violations across four scanned files, `check_lab_boundary.py` reports 0 across four files, and `check_docs.py`, `check_status_freshness.py`, and `git diff --check` pass. The mapped preview requires a world ruleset with an adequate Qi cap and `qi_steal` enabled; no world battle or gameplay walkthrough was run. Both real builds remain blocked and B02 stays closed.

The owner subsequently selected 30 RT ticks per legacy turn as the starting stun-duration value. Mapper version 7 pins the validated one-stack `status.stun` profile and exposes its two-turn / 60-tick conversion as an effect-only preview, while preserving fail-closed behavior for an expanded status or a duration above the RT budget. Godot 4.6.2 passes `test_world_sparring_mapper` 9/9 (156 assertions) and `test_world_sparring_skill_candidates` 2/2 (580 assertions); direct per-script `--check-only -s` passes for the mapper and both affected tests. Full RNG (253 files), boundary (142 files), content (240 files), docs, status freshness and diff checks pass. The repository `check_gd.py` helper could not use the installed binary because this environment has no configured `godot` PATH shim; direct Godot parse checks passed. These are mapping tests, not gameplay evidence. Both real builds remain blocked and B02 stays closed.

The [deck candidate catalog](../../godot/game/battle/data/rt_world_sparring_deck_candidates_v1.json) now preserves the exact slot order of Chen Yu's starting and reducer-unlocked control builds in two production-schema-valid `RtDeckDef` candidates. Each four-skill source build receives two instances per skill to form an eight-card experiment deck within the current per-skill limit, while the candidate ruleset retains the accepted five-offer, up-to-three-pick structure. `test_world_sparring_deck_candidates` checks source slots, copy counts, instance IDs and separation from loaded RT content. The full four-suite `world_sparring` focus passes 15/15 tests (915 assertions) on Godot 4.6.2. This does not establish legacy card frequency: the source loadouts specify skills, not card instances. Candidate decks remain outside runtime content; the three inherited cadence, movement and board-size values still need review against the real arena. Both real mapper results remain blocked, with no world battle or gameplay walkthrough.

### Target candidate follow-up

Mapper version 9 emitted one target-candidate preview entry for each selected loadout slot and exposed `all_adjacent_enemies` only when its source `SkillDef` also had `adjacent_all`, size 1 and range 1. Version 10 extends this source audit and candidate preview for `nearest_enemy`; it does not alter the RT selector implementation or authorize battle entry.

Mapper version 10 recorded each real slot's source target kind, legacy zone-hop reach, living-target filter, deterministic rank fields, and controller role filter. Mapper version 11 now emits executable per-card selector candidates for all three single-target rules. `RtDeckDef` schema v2 adds the selector, `RtScenarioDef` schema v2 adds validated actor roles, and the runtime policy tests cover nearest, lowest-HP, priority-controller, explicit focus override, missing-role fallback and frozen card identity. The mapper still reports `unmapped_world_target_rule`: legacy ranking uses zone hops and same-zone Chebyshev distance, while RT ranks board Manhattan cells; the controller role must also be traced from a real encounter. Candidate catalogs remain outside runtime content, and changed or multi-target source geometry still fails closed. Both real builds remain blocked.

### Reference spatial-duel selector and contact-state audit

`test_world_sparring_skill_candidates` loads the real `qinghe_spatial_duel` encounter through `EncounterSetup`, `BattleAssembler` and `BattleView`, then runs each selected slot from both Chen Yu builds through the legacy `TargetRules.select`. At the authored source start, west-to-east reach is one portal hop and the rival has no target roles. Nearest, all-adjacent and lowest-HP selectors return `rival`; priority-controller returns no target. These are selector results, not proof that the source actors can attack from their start cells.

The source arena starts Chen Yu at `qinghe_west:[0,2]` and the rival at `qinghe_east:[4,2]`. `BattleSim._spatial_action_footprint_distance` reports no direct cross-zone contact for those cells (`-1`): the zone-hop selector includes the rival, while the action footprint gate sends an out-of-footprint attack to the existing approach-movement fallback. The authored portal endpoints `qinghe_west:[3,2]` and `qinghe_east:[0,2]` are one cross-zone action contact. This distinguishes the source selector's zone radius from its actual attack footprint.

The RT topology candidate tiles the authored zone origins directly into a 9×5 board (45 cells). It keeps the seam blocked except for the authored portal row, projects source starts to `(0,2)` and `(8,2)`, and carries the gate-post/cart blockers into the matching cells. The policy-only test feeds each real slot observations for the seven rightward approach steps against a static rival. At portal endpoints `(3,2)` and `(4,2)`, it checks candidate selection and the priority-controller skip. Candidate effects are cleared in this target-only projection because effect support is a separate mapper gate. This work exposed a policy shape check that rejected the experiment-only `adjacent_all` candidate even at range 1; `_prepared_card_in_range` now admits that exact shape/range pair.

A separate test constructs the experiment ruleset, skills, decks and 9×5 scenario through `RtRulesetDef`, `RtSkillDef`, `RtDeckDef` and `RtScenarioDef` in memory. It does not add them to the closed runtime bundle. Opening drafts commit through `RtBattleStep`; manual commands then move the player `(0,2)→(1,2)→(2,2)→(3,2)` and rival `(8,2)→(7,2)→(6,2)→(5,2)→(4,2)`. Every cell start and completion goes through the reducer, uses the candidate's eight-tick cell duration, and retains unique occupancy. At the portal contact, policy selects the player's drafted nearest/lowest-HP candidate, then `RtBattleStep` starts the card into windup and moves its instance to `in_flight`.

The auto route now drafts role-independent candidate cards for an `auto` player and `npc` rival, then advances only through `RtBattleStep`. Both actors start moving, overlap in movement time, and reach cardinal contact before one begins its drafted action. Each tick checks unique occupied cells and verifies that every moving actor owns a unique, unoccupied destination reservation. The test stops at action start; HP is unchanged and no resolved hit is claimed.

The source range probe calls the legacy `_spatial_targets_in_range` on the loaded duel. At the authored starts, all selected slots can see the rival through one zone hop but cannot attack; at the authored portal endpoints, each can attack across the portal. Within one zone, source action range is Manhattan cell distance. For both real builds, the RT candidate range number matches each source skill's numeric range and the test checks prepared-card eligibility at every same-zone distance through that range, then rejects the next cell. This confirms behavior on the audited Qinghe lane; the source units still differ (`zone hops` for selection versus `cells` for action reach), so the copied number is not a general equivalence proof.

The source map audit measures the west route to its portal goal: `market_mud` costs 5, so `TacticalMapSpec.best_path` chooses a five-step route of total cost 5 around it; the direct three-step route costs 7. The current candidate board projects that source cell as ordinary floor, and its auto route crosses it. The east cart's obstacle cell is retained as blocked, but its open use cell has no candidate cover modifiers; source cover is `defense_flat: 3` and `evasion_bp: 800`. The current `RtScenarioDef` carries neither per-cell traversal weights nor cover metadata.

Controller roles come from encounter unit records. `qinghe_spatial_duel` gives its rival no role, so priority-controller returns no target there. In the separate real `escort_chain_grab` setup, Chen Yu's general build selects the explicitly tagged `chain` unit as its priority controller. The candidate must retain each encounter's authored roles; the role cannot be inferred from the rival's character template.

**LIMITS:** Both reducer routes use a test-only in-memory scenario; neither shows a B01 in-game scene/capture, human input, or a world battle. Eight RT ticks per cell is only the candidate ruleset value and has not been related to legacy turn timing. `market_mud` costs five legacy movement points and has no RT terrain-cost equivalent; the east cart's cover modifiers are also absent. Target ranking across multiple rivals, broader topology equivalence, contact-time AoE membership, cooldowns, damage, encounter lifecycle and rewards remain open. `unmapped_world_target_rule` remains; both real builds remain `ok: false`, candidate content stays outside `RtContentLoader`, and B02 stays closed.

## Next

Continue B01 with the selected source-speed action-cycle policy now represented in ruleset schema v4 and scenario schema v5. Focus remaining work on source skill action shape/range/timing review, poise, full loadout/deck integration, inherited draft and arena tuning, and the group-context gap. The candidate mapping still leaves both real builds blocked, remains outside runtime content, and does not open B02 or produce a B01 gameplay capture. Context modifiers are proven zero only for the one-on-one narrow-alley duel.

### 2026-10-06 follow-up: source-built Qinghe rival candidate

The test-only Qinghe route now reads both units from `qinghe_spatial_duel` through `EncounterSetup` and `BattleAssembler`. The enemy deck preserves the real `npc.qinghe.rival` slots in order: nearest-target Pofeng Dao and nearest-target Pudao Kan. Pudao Kan has its own source-audited candidate profile (`90` power → `18` fixed-median damage, Qi `4`, cooldown `1` actor window). The rival also carries the exact `mindlaw.tiebushan` 40-shield, three-charge on-hit profile and retains its source absence of target roles.

The route derives current HP/Qi and attack/defense from the assembled source units, mapping attack/defense by the accepted `/5` policy. Speed/evasion remain unsupported and poise stays an explicit test value of `1`; the route stops at action start and resolves no hit. Since the real rival has two slots and `RtDeckDef` permits two copies per skill, this route uses its own four-card/four-offer test ruleset. The existing five-offer player build candidates remain unchanged. Both candidate catalogs remain outside `RtContentLoader`.

**PASS:** Godot 4.6.2 `test_world_sparring_skill_candidates` passes 6/6 (1,748 assertions), including source-derived actor stats, the exact rival slots/passive, and manual/auto reducer movement through portal contact. `test_world_sparring_deck_candidates` passes 1/1 (141 assertions), including the candidate rival deck schema and exact source coverage. `check_gd.py --no-import` passes both changed test scripts; all three candidate JSON files parse and `git diff --check` passes.

**LIMITS:** This is an assembled legacy-reference setup projected into a test-only RT route, not the canonical saved world build or a playable world encounter. The four-offer route ruleset, two-copy frequency, cell range/timing, poise, terrain cost/cover and unsupported world stats/effects remain open. Both real mapper builds remain `ok: false`; B02 stays closed. No in-game B01 capture or gameplay walkthrough was run.

### Tile metadata candidate: traversal effort and cover provenance

`RtScenarioDef` schema v3 carries versioned tile metadata. Its B01 test route retains the east-zone seam wall except at the authored portal row, keeps the market-mud cell walkable at cost 5, and records the open cart-use cell with the legacy source modifiers (defense +3, evasion +800 basis points). The cart obstacle remains a blocked terrain cell.

`RtGridRules.best_path` minimizes destination-cell effort, then step count and the full x/y path. From west start `(0,2)` to portal `(3,2)`, the five-edge route around mud costs 5; the direct three-edge route through mud costs 7. Auto/NPC movement uses the weighted path on boards that carry traversal costs. Movement still uses the ruleset's unchanged `move_ticks_per_cell`, so source path effort has not been converted into elapsed time.

The factory and public observation preserve v3 tile metadata. V1/v2 scenario serialization and schema-v2 observations remain unchanged. Cart modifier values remain source provenance only: the runtime does not apply them to actor stats, accuracy, evasion or hits because there is no canonical cover-use action/ledger.

**PASS:** Godot 4.6.2 GUT `test_rt_b01_tile_metadata` passes 6/6 (39 assertions), including schema compatibility, factory/observation projection, invalid-cell rejection, deterministic weighted routing and occupancy/reservation blocking. `test_world_sparring_skill_candidates` passes 6/6 (1,893 assertions), including the source-built reducer route avoiding mud and reaching contact. `test_rt_b01_target_policies` passes 6/6 (32 assertions).

**LIMITS:** Terrain and cover are still test-only candidate data; the real mapper remains `ok: false`, no source cover effect is active, and movement timing is not source-mapped. The reducer route stops at action start without resolving a hit. No B01 in-game capture, world battle lifecycle or gameplay walkthrough was run; B02 remains closed.

**Next:** Continue B01 with chill, accuracy, range across additional topology, action timing, speed/evasion and poise. Review draft cadence and arena bounds against the source duel, then capture a B01 in-game route only after the real build mapping is complete.

### Range comparison on a second authored topology

The source `a_he_teahouse_assault` uses two 5×5 zones and a portal from west (4,2) to east (0,2), unlike the 4×5/5×5 spatial-duel lane. For the five unique source skills across Chen Yu's baseline and control build candidates, the audit compares legacy spatial hit reach with candidate RT cell reach at every same-zone distance through the copied range and at the next cell beyond it. It also checks that both paths reject the authored distant starts and accept the teahouse's portal endpoints.

**PASS:** Godot 4.6.2 GUT `test_world_sparring_skill_candidates` passes 7/7 (1,986 assertions). Source and RT candidate checks agree on the second map's same-zone boundaries and one-cell portal contact.

**LIMITS:** This is a geometry probe built from the source encounter and arena plus detached candidate observations. It is not a reducer-run second scenario, screen capture or human playtest. The copied range remains an experiment hypothesis beyond the two tested Qinghe topologies; both real builds remain `ok: false`, and B02 stays closed.

**Next:** Map chill, accuracy, action timing, speed/evasion and poise. Review range on another distinct topology and arena cadence/bounds before promoting the mapping; capture B01 in Godot after the real-build blockers clear.

### Legacy accuracy and evasion source audit

The source hit formula starts at 8500 basis points, adds `SkillDef.accuracy_mod`, subtracts 100 basis points per effective defender evasion, applies surround/suppression adjustments and clamps to 500–9900. A source attack consumes one `battle` stream roll in `[1,10000]`; a miss exits before damage and skill effects. The loaded Qinghe duel assembles Chen Yu with evasion 8 and the rival with evasion 7. This gives 7800 bp for an ordinary Chen Yu attack, 9800 bp for Leiyin's +2000 accuracy modifier, and 7700 bp for the rival's ordinary attack before situational modifiers. The east cart's source cover subtracts 800 bp, taking the ordinary Chen Yu example to 7000 bp.

At the time of this source audit, RT had no accuracy modifier, evasion field or miss gate. The owner has since selected the legacy per-skill/evasion formula with deterministic rolls and explicit RNG compatibility. Schema-v3 skills now carry `accuracy_mod_bp`; schema-v4 scenarios carry `evasion`; and only an opted-in schema-v3 ruleset enables `legacy_skill_evasion_v1`. The current candidate formula omits source surround, suppression and obstacle-cover adjustments, so the mapped formula is a bounded candidate rather than full legacy hit equivalence.

**PASS:** Godot 4.6.2 GUT `test_world_sparring_skill_candidates` passes 8/8 (2,003 assertions, no warnings). The added source audit loads the authored duel, confirms the assembled evasion and Leiyin modifier, verifies the exact RT schema gap, and checks the four formula results including cart cover. The test does not run a legacy attack or RT hit and does not consume RNG.

**LIMITS:** This section records the earlier source-only audit. The new kernel behavior and checkpoint evidence are recorded in the follow-up below. Actor speed and contextual hit modifiers remain unresolved, both real world builds remain `ok: false`, and B02 stays closed.

**Next:** Review action timing, actor speed, poise and arena cadence; retain contextual hit modifiers as explicit gaps. Keep B01 gameplay capture outstanding until the real-build mapping gate clears.

### Legacy chill and initiative source audit

`status.chill` applies `speed: -2` per stack, allows three linear stacks, and refreshes duration. Chen Yu's Hantan Zhang applies one stack for two legacy turns at 3500/10000 chance. The source duel starts Chen Yu at speed 14 and the rival at 13; `BattleSim._act_order` sorts each turn by effective speed descending. A source-state probe with one chill stack lowers the rival to 11 while Chen Yu remains first. The same stack on Chen Yu lowers him to 12 and puts the rival first. Chill therefore changes when an actor receives its turn. The source has no separate movement-speed quantity for this effect.

The RT actor schema has neither speed nor initiative order; movement uses one ruleset-wide `move_ticks_per_cell`. The owner selected a candidate interpretation: chill delays the target's future foreground action windows by the mapped duration. The current mapping applies the two-turn source duration as 60 RT ticks at the source 3500/10000 chance, after an existing foreground commitment ends. This is an action-window delay, not a speed modifier, and does not claim to reproduce legacy initiative ordering.

**PASS:** Godot 4.6.2 GUT `test_world_sparring_skill_candidates` passes 9/9 (2,017 assertions); the source chill test passes 1/1 (23 assertions). It attaches the authored status to copies of the assembled source state and checks `_eff_stat` and `_act_order`; it is a source-rule probe, not a reducer-applied status simulation or RT implementation.

**LIMITS:** The source probe demonstrates legacy initiative effects; it does not prove that the selected realtime delay feels equivalent. Kernel timing and effect behavior are covered by the follow-up below. B01 remains blocked, both real world builds remain `ok: false`, and B02 stays closed.

**Next:** Audit the selected delay against action timing and in-game play once the build gate clears. Continue the remaining independent B01 mappings and retain in-game capture as outstanding.

### Legacy turn cadence and candidate action phases

Legacy `BattleSim._run_loop` advances a global turn, applies turn-start recovery/cooldown/status work, then gives each active actor one sequential decision in effective-speed order. `SkillDef` has no startup, active, recovery, counter-window or wall-clock fields. The six candidate cards currently total 23–39 RT ticks (0.383–0.650 seconds at 60 Hz), all authored tuning values. The selected 30 ticks per legacy turn is a starting value for Leiyin stun duration; it does not convert source attacks, movement or draft cadence. The world candidate's 8-tick cell movement and 600-tick draft period remain inherited experiment values.

This means the RT candidate allows timed action phases and concurrent movement while the legacy source serializes turns. Matching the six totals to 30 ticks would be an authored tempo policy, not a source conversion. Keep phase lengths and counter windows as candidate design values until the B01 arena route is playable and timing has been reviewed from in-game evidence.

**PASS:** The candidate catalog audit asserts all six skill profiles label startup/active/recovery as `candidate_design_value`. Godot 4.6.2 GUT `test_world_sparring_skill_candidates` passes 9/9 after the cadence assertion is included.

**LIMITS:** This is source-loop and candidate-data comparison; it does not establish desired hit cadence, animation timing, interruption fairness or a human balance result. Both real builds stay blocked, and no B01 in-game timing capture exists.

**Next:** Keep phase timing provisional. Continue independent source mapping and arena checks; review these values in the Godot B01 walkthrough only after the build gate permits that route.

### Narrow-alley multi-edge range source probe

The authored `duel_rival` encounter uses the legacy schema-v1 `narrow_alley` topology. Chen Yu begins in the neutral `exit_far` zone while the rival is in `alley_entrance`, with `player_stand` between them in the declared zone graph. The inspected legacy spatial-footprint helper measures Manhattan distance within a zone; across zones it returns one only for directly adjacent positions with an authored portal endpoint. It does not accumulate zone-graph hops. The v1 arena has contact edges but no portal endpoints, so the helper returns -1 both across the two-edge start and after moving Chen Yu into `player_stand`, regardless of skill range 1–3. This audits the spatial gate's footprint rule; it is not a full automatic-battle equivalence claim.

**PASS:** Godot 4.6.2 GUT `test_world_sparring_skill_candidates` passes 11/11 (2,143 assertions). It loads the real encounter and arena, checks both source range outcomes, and exercises the blocked [candidate A projection](../../godot/game/battle/data/rt_world_sparring_topology_candidate_v1.json) through the schema-v3 scenario validator and reducer movement. The [projection review](../../reports/next_stage/b01_preflight_2026-10-06/narrow_alley_projection_review.md) records the candidate geometry.

**LIMITS:** Candidate A preserves source zone footprints, start cells and the exit marker, but its three-cell stand/alley seam is a projection assumption because schema v1 has no portal endpoints. It does not establish source-authored passage width, escape behavior, production art or gameplay readability; both real build inspections remain `ok: false`, and B02 stays closed.

**Next:** Keep range and seam width provisional. Resolve the pending accuracy/evasion and chill/tempo policies, then continue the remaining B01 mappings and review the full source arena and candidate grid before a B01 capture.

### Narrow-alley projection B alternate

The second detached projection keeps candidate A's 3×3 bounds, source zone footprints, participant cells and two-cell start distance. It closes the top and bottom cells inside `player_stand`, leaving one center contact along the stand/alley seam. These walls are an explicit projection assumption; the source schema-v1 arena still declares only zone adjacency and does not author a portal width or wall placement. Candidate A preserves all three implied contacts; candidate B narrows them to one. Neither is promoted to runtime content.

**PASS:** The complete `test_world_sparring_skill_candidates.gd` focus passes on Godot 4.6.2: 12/12 tests, 2,245 assertions, no failures. Candidate B's reducer case audits the source footprints and single seam, validates the in-memory schema-v3 scenario, commits opening drafts, moves Chen Yu to contact, then starts a source-bound prepared card into windup with its instance in flight and rival HP unchanged.

**LIMITS:** The test proves the candidate's internal geometry, target choice and action start, not source-authored geometry, escape semantics, viewport readability or a playable world encounter. It stops before hit resolution. Both real build mappings remain blocked, candidate A/B stay outside `RtContentLoader`, B02 remains closed, and the B01 in-game capture and narrated gameplay walkthrough are still outstanding.

**Next:** Keep both seam widths provisional while the remaining accuracy/evasion and chill/tempo decisions are open. Continue independent B01 mappings and review the full source arena before enabling live entry or capturing the B01 route.

### Narrow-alley opening-range mismatch audit

Both cell projections place Chen Yu and the rival two Manhattan cells apart by projecting each of the two source zone-graph edges to one cell. The inspected legacy spatial-footprint helper rejects that start because it cannot traverse two zone edges, and the source v1 map also lacks direct portal endpoints. The candidate RT action-start rules accept the same range-3 skill from both projected starts and the reducer enters windup without changing rival HP. This demonstrates a geometry/range policy difference in the experiment, not a general legacy-versus-RT battle result. Both candidate catalogs carry the mismatch blocker and remain outside `RtContentLoader`.

**PASS:** Godot 4.6.2/GUT `test_world_sparring_skill_candidates` passes 13/13 tests (2,305 assertions) in an isolated copy. The audit checks the legacy helper's exact -1 footprint result across two zone edges and across an unported direct edge; it then builds each candidate as a schema-v3 scenario, calls the RT action-start rule and applies its reducer deltas. Direct Godot `--check-only -s` passes for the test script.

**LIMITS:** This compares one legacy spatial-footprint helper with candidate action start only; it stops before projectile travel, hit resolution, visual review or gameplay. It does not establish what the automatic-only v1 duel does in a full runtime, choose between seam candidates, or clear the topology blocker. Both real builds remain incomplete and B02 stays closed.

**Next:** Continue independent source mapping and keep both topology candidates detached until the source-to-cell reach and seam assumptions are reviewed.

### 2026-10-06 follow-up: selected hit and chill policies

The owner selected the fixed-median `/5` damage policy, actor action-window cooldowns, 30 ticks per legacy turn as the stun starting value, legacy per-skill accuracy with deterministic rolls and explicit RNG compatibility, and chill as a delay to the target's future action windows. `WorldSparringMapper` now carries source accuracy modifiers and evasion in its detached participant preview and pins the hit policy plus effect requirements into each participant setup hash.

RT schema v3 skills carry `accuracy_mod_bp`; schema v3 rulesets opt in to `legacy_skill_evasion_v1`; schema v4 scenarios carry `evasion`. On each valid contact, the kernel computes `clamp(8500 + accuracy_mod_bp - evasion * 100, 500, 9900)`, rolls one actor-local `hit_chance_v1` stream value, and emits a miss before any passive, damage or skill effect when the roll fails. The seed and reducer-owned cursor enter the state hash and checkpoint RNG pins under `+actor_hit_chance_v1`; deck/effect streams are unchanged. The exact source duel has two wave-zero units, at most one enemy-owned contact edge at each zone, and no obstacle fields. A source-built `BattleView` confirms surround, suppression and pincer modifiers are zero in both directions; cover is absent. This is encounter-scoped evidence; group encounter modifiers remain unsupported.

Hantan Zhang's chill candidate is now `action_delay` for 60 ticks at its source 3500 basis-point proc chance. A current action finishes before the delay begins. The reducer test sets a target commitment ending at tick 28, verifies the delay deadline at 88, and confirms a foreground action is rejected at tick 87 and accepted at 88. This selected policy does not reproduce legacy speed or initiative.

**PASS:** Godot 4.6.2/GUT focused mapper and candidate suites pass 29/29 tests (2,711 assertions). The direct hit tests verify the 9800-bp Leiyin formula, identical same-seed event, separate cursor advancement, unchanged deck/effect cursors, checkpoint restore, and a deterministic miss that applies no damage or skill effect. The delay test verifies commitment preservation and the selected deadline behavior. The full unit suite passes 126 scripts, 3,227/3,227 tests and 101,644 assertions (616.91 seconds); the preflight UI and Qinghe screen suites also pass 3/3 (21 assertions) and 53/53 (1,179 assertions) respectively. Changed-file GDScript parsing, RNG and lab-boundary checks, candidate JSON parsing and the 240-file content scan passed.

**LIMITS:** Context modifiers remain unsupported outside the exact one-on-one duel; actor speed, world poise, gameplay tuning for the selected card frequency, and some action shape/range/timing assumptions remain open. Both world builds remain `ok: false`, candidates stay outside runtime content, and B02 remains closed. No in-game B01 battle capture or long narrated gameplay walkthrough was produced by this slice.

**Next:** Finish the remaining B01 mapping and source-arena review, then capture the real route through Godot's in-game viewport only after the complete mapping gate is satisfied.

### 2026-10-06 follow-up: owner-selected B01 card frequency

The owner selected two RT card instances per source skill as the B01 starting frequency. The four-slot Chen Yu builds therefore retain eight candidate cards, and the two-slot reference rival retains four in its separate four-offer route candidate. This fits `RtDeckDef`'s current two-instance-per-skill cap and the player candidate's accepted five-offer structure; it does not claim a legacy-defined frequency or a tested balance result.

**LIMITS:** The frequency is recorded in detached candidate catalogs and remains outside `RtContentLoader`. Gameplay tuning, all other real-build mapping blockers, and the arena review remain open; both real builds remain `ok: false` and B02 stays closed.

**Next:** Continue the source and arena audits. Revisit offer distribution and frequency during the B01 gameplay review once the real-build gate clears.

### 2026-10-06 follow-up: narrow-alley duel context audit

The actual `duel_rival` setup contains exactly two combatants, both in wave zero. In its schema-v1 narrow-alley topology, every zone has at most one enemy-owned contact edge and the arena declares no obstacle fields. A `BattleView` built from `BattleAssembler`'s source units confirms the legacy surround evasion, suppression accuracy and pincer damage modifiers are all zero in both attack directions; obstacle cover cannot be used on this map. These are encounter-scoped zero mappings, not a general mapping for group encounters or other arenas.

**PASS:** Godot 4.6.2/GUT `test_world_sparring_skill_candidates` passes 17/17 tests (2,424 assertions), including source assembly, roster/wave checks, all-zone topology checks, and exact `MobModifiers` results in both attack directions. Together with `test_world_sparring_deck_candidates`, the two focused candidate suites pass 18/18 tests (2,566 assertions). The recorded 3,227-test full run predates this added source-audit test; the full suite was not rerun for this candidate-only update.

**LIMITS:** The audit closes contextual modifiers only for the one-on-one `duel_rival` source setup. Both player build inspections remain `ok: false` for their other unresolved mappings; candidates remain outside `RtContentLoader`, B02 stays closed, and no B01 battle capture or gameplay walkthrough was produced.

**Next:** Continue source action/stat mapping and arena review. Preserve contextual modifier blockers for any multi-enemy encounter.

### 2026-10-07 follow-up: selected source-speed action-cycle policy

The owner selected scaling each actor's RT action cycle by the ratio between Chen Yu's effective source speed 14 and that actor's effective source speed. `RtRulesetDef` schema v4 now pins `source_ratio_v1` and reference 14; `RtScenarioDef` schema v5 carries positive actor speed. The mapper emits the equipment-adjusted player value and assembled rival value into separate participant previews and setup hashes. Speed 14 leaves the authored RT phases unchanged; source speeds 13 and 11 produce longer cycles. Integer-ceiling cumulative phase boundaries keep the scaled phase lengths summing to the rounded total, and the counter window uses the same ratio. Basic and skill attacks share the rule. The mapping changes action timing only: it does not reproduce legacy initiative or movement, and chill remains the separately selected action-window delay.

**PASS:** Godot 4.6.2 GUT B01 mapper, skill, equipment, deck and preflight suites pass 37/37 tests (3,053 assertions). The speed test checks source speeds 14, 13 and 11, phase and counter-window values, unchanged explicit `none` timing, basic attacks, same-seed determinism and checkpoint restore. Ten focused RT compatibility suites pass 37/37 tests (359 assertions), covering earlier ruleset/scenario consumers and action, control, deck, tile and checkpoint behavior. Direct Godot `--check-only` passes all eight changed scripts. RNG scan reports 0 violations; the lab-boundary scan reports 0; content checks scan 240 files with 0 violations; docs, status freshness and `git diff --check` pass.

**LIMITS:** The full GUT suite was not rerun; its latest full result predates this slice. Both real-build inspections remain `ok: false` for skill action shape/range/timing review, poise and production deck integration; group-context modifiers and arena/draft tuning remain open. Candidate content stays outside `RtContentLoader`, B02 stays closed, and this change has no B01 in-game screenshot or narrated/subtitled gameplay walkthrough. Capture that evidence after a complete real-build route exists; do not present this kernel test as gameplay evidence.

**Next:** Finish source action-profile and poise mapping for both builds, complete their deck and arena review, then bring the route into the Godot scene and record the requested in-game walkthrough.

### 2026-10-07 follow-up: fixed-median blocker consistency

The six source-skill profiles now describe the accepted `/5` conversion consistently. Four physical profiles previously called the pipeline unsupported even though the owner-selected fixed-median mapping is implemented and sampled medians pass. Each profile now retains the actual limitation: per-hit variance is discarded and full-battle equivalence is unproven. This metadata cleanup does not promote the candidate profiles into runtime content.

**PASS:** Godot 4.6.2/GUT `test_candidate_profiles_are_complete_unit_annotated_and_parse_as_rt_skills` passes 1/1 with 653 assertions. The Godot MCP editor validator also reports the changed GDScript as valid.

**LIMITS:** This change corrects candidate blocker text and its source audit only. The full GUT suite was not run; both real builds remain blocked for action timing/range/topology, poise, deck integration and arena review. B02 remains closed; no B01 gameplay capture or walkthrough was produced.

**Next:** Continue the source action-profile, poise and arena review before wiring the detached candidate into a playable world route.

### 2026-10-07 follow-up: owner-selected RT cell range

The owner selected `owner_selected_rt_cell_range_v1`: copy each source `SkillDef.range` into maximum RT board-cell Manhattan reach. The RT rules intentionally allow Liuye Feidao's range-3 attack from the two-cell opening across both narrow-alley projections. This is a deliberate realtime divergence from the legacy spatial action gate, which requires one direct portal contact across zones. The range decision is recorded in the detached skill catalog and both topology candidates; it no longer blocks the mapping. Seam width, projectile presentation and encounter feel remain under review.

**PASS:** Godot 4.6.2/GUT `test_world_sparring_skill_candidates` passes 18/18 tests (2,532 assertions) in an isolated copy of the Godot project. It confirms the source helper rejects the two-zone-edge start, and the RT action reducer accepts the range-3 opening from both candidate layouts. `check_content.py` scans 240 files with 0 violations; `check_docs.py` and `check_status_freshness.py` pass; Godot MCP validation compiles the changed test script.

**LIMITS:** The focused reducer test stops at action start. It does not verify projectile rendering, hit resolution, an in-game battle or human gameplay feel. Both real build mapper results remain `ok: false`, candidates remain outside `RtContentLoader`, and B02 stays closed.

**Next:** Finish action-shape/timing and world-poise review, then complete the real-build, arena and draft gate before runtime integration and the required Godot in-game walkthrough.

### 2026-10-07 follow-up: range policy in mapper identities

`WorldSparringMapper` version 14 now reports `owner_selected_rt_cell_range_v1` in the player and rival previews. The policy is included in each participant setup hash, so changing the range interpretation changes both source pins. The `unmapped_world_skill` diagnostics now leave range out of the unresolved action-profile text; action shape and timing remain open.

**PASS:** Godot 4.6.2/GUT `test_world_sparring_mapper` passes 13/13 tests (321 assertions) and `test_world_sparring_skill_candidates` passes 18/18 (2,532 assertions) in an isolated project copy. Godot MCP validates the mapper and both test scripts. The focused RNG and 240-file content checks report 0 violations.

**LIMITS:** Mapper previews still fail closed on action shape, timing, target rules, topology, poise, production decks and other source mappings. No battle, gameplay capture or narrated walkthrough was run.

**Next:** Finish action-profile and poise review, complete the source arena and draft gate, then connect the mapped candidates to the Godot world route and capture the required in-game walkthrough.

### 2026-10-07 follow-up: exact-duel target-role provenance

`WorldSparringMapper` version 15 now copies each authored `EncounterSetup.units[].roles` list into the corresponding candidate `RtScenarioDef.units[].target_roles` field for the exact one-player/one-rival setup. The mapping is included in the pair preview, and each participant hash pins its own role list plus any role-bound opponent eligibility it uses. The current `duel_rival` units have empty role lists, so the player's `priority_controller` card has no role-eligible rival, matching the source selector. The mapper still blocks target reach/contact and topology; this does not generalize role mappings or ranking to group encounters.

**PASS:** Godot 4.6.2/GUT `test_world_sparring_mapper` passes 13/13 tests (340 assertions) in an isolated project copy. Combined focused world-sparring candidate/preflight and RT target-policy suites pass 27/27 tests (2,585 assertions). Godot MCP validates the mapper and mapper test scripts.

**LIMITS:** This pins exact encounter role provenance but does not clear `unmapped_world_target_rule`, authorize the RT scenario, or change loaded runtime content. Both real build inspections remain blocked; B02 remains closed. No in-game battle capture or narrated walkthrough was run.

**Next:** Finish action shape/timing and world poise, review target reach/contact and the narrow-alley cell projection, then complete the real deck and arena/draft gate before runtime integration and the required Godot walkthrough.

### 2026-10-07 follow-up: exact one-opponent target identity

`WorldSparringMapper` version 16 marks `nearest_enemy`, `lowest_hp_enemy`, and `priority_controller` target identity as mapped only inside the exact one-player/one-rival `inspect_duel` route. A single opposing actor makes the source and RT ranking tie-breaks non-decisive; controller membership comes from the role lists pinned in version 15. The corresponding target-rule reasons are cleared from that pair preview only. `all_adjacent_enemies` stays blocked for contact/topology review, the player-only `inspect` stays conservative without an encounter roster, and any group roster is rejected before the scoped mapping runs.

**PASS:** Godot 4.6.2/GUT mapper suite passes 14/14 tests (352 assertions). Combined mapper, skill-candidate, preflight, and RT target-policy suites pass 41/41 tests (2,937 assertions) in the isolated project copy. Godot MCP validates the mapper and mapper test scripts.

**LIMITS:** This maps target identity within the exact 1v1 pair; cell reach/contact, sweep membership, authored timing, poise, production decks and topology remain blockers. Both real build inspections remain `ok: false`; candidates stay outside runtime content and B02 remains closed. No in-game battle capture or narrated walkthrough was run.

**Next:** Finish the remaining skill action profiles, review sweep/contact behavior on the selected RT range and provisional alley grid, then complete real-deck and arena/draft review before runtime integration and the requested Godot walkthrough.

### 2026-10-07 follow-up: exact-duel candidate poise scale

The owner selected the existing RT demo's 40/35 scale as candidate tuning for this exact one-player/one-rival duel: Chen Yu receives 40/40 and the authored rival 35/35. Neither world character data nor `EncounterSetup` supplies poise, so the mapper labels these as owner-selected candidate values rather than world stats. Mapper version 17 adds them to the exact pair preview and each participant setup hash, then clears only the matching poise blockers after identity and 1v1 roster validation. Generic player-only inspection still blocks poise, and group encounters do not receive this profile.

**PASS:** Godot 4.6.2/GUT mapper 14/14 (370 assertions), skill candidates 18/18 (2,532), preflight 3/3 (21), and RT target policies 6/6 (32) pass in the isolated project copy, 41/41 total (2,955 assertions). Godot MCP validates the mapper and mapper test. `check_gd`, RNG, content, docs, status freshness and `git diff --check` pass.

**LIMITS:** 40/35 is a selected starting value, not a balance result. The values have not been tested in a B01 battle; candidate cards and live encounter integration remain gated.

**Next:** Continue action-shape/timing and exact-duel contact/topology review before runtime integration and the required Godot walkthrough.

### 2026-10-07 follow-up: exact-duel adjacent-set mapping

Mapper version 18 maps `all_adjacent_enemies` membership only for the validated one-player/one-rival `inspect_duel`: the source set has zero or one opposing actor, and the RT candidate applies its cardinal-neighbor contact rule. Generic player-only inspection and group rosters retain the target blocker. This clears target-set identity for the exact duel without claiming the authored zone seam, cell reach/contact or timing is resolved.

Mapper version 20 corrects the candidate shape audit: legacy `ActionExecutor` selects targets from the slot's `target_rule` and `SkillDef.range`, then `BattleSim` consumes the full selected target list. `SkillDef.aoe` is parsed and serialized but has no legacy runtime consumer, so it no longer gates candidate target mapping. RT single-cell and adjacent-all contact remain experimental projections; the real-build mapper still fails closed on reach/contact and topology.

**PASS:** Godot 4.6.2/GUT mapper 14/14 (374 assertions), skill candidates 18/18 (2,532), preflight 3/3 (21), and RT target policies 6/6 (32) pass in the isolated project copy, 41/41 total (2,959 assertions). Godot MCP validates the changed test script. `check_gd`, RNG, content, docs, status freshness and `git diff --check` pass.

**NOT RUN:** Godot MCP mapper validation did not complete because the editor disconnected on port 6510; the standalone `check_gd` compile check passed instead.

**LIMITS:** This maps target membership only. Action timing, world contact geometry, topology, production decks and arena/draft review still block runtime battle entry. No B01 battle capture or walkthrough was produced.

**Next:** Resolve the starting action timings and choose the provisional contact layout, then connect the detached 1v1 candidate to the Godot viewport for a real tuning pass.

### 2026-10-07 follow-up: detached duel timing and control playtest

The owner selected the current action-timing profiles for a detached Godot playtest. The other approved candidate policies are now reflected in the bundle: fixed-median `floor(power / 5)` damage, cooldowns counted at the actor's future action windows, 60 ticks for Chen Yu's two-turn Leiyin stun, source per-skill hit chance with the reducer-owned deterministic hit stream, Hantan Zhang chill as a future-action-window delay, two copies per source skill, source-speed action-cycle scaling against speed 14, RT cell range, and exact-duel starting poise 40/35. These are candidate rules and values; they do not open world battle entry.

The detached baseline and control scenes load the exact source-backed candidate decks from `combat_rt_lab/data/experiments/b01_world_sparring_duel_v1`. The shared ruleset maximum is eight cards: Chen Yu's four source slots produce eight instances and five opening offers, while the reference rival's two slots produce four instances and four offers. The scenes keep the existing Causeway bundle closed and use the selected two-cell opening on the provisional 3×3 alley projection.

**Observed:** The 1280×720 Godot viewport showed the two-cell opening and the selected player card. At speed 14, Liuye Feidao used 10/1/12 startup/active/recovery ticks; its range-3 projectile traveled across the two-cell gap. The deterministic check was 7,800 bp with roll 7,833, so the attack missed before damage or effects. The speed-13 rival profile scaled Pofeng Dao from 12/1/13 to 13/1/14. In the moving-rival control, Chen Yu started Leiyin at tick 9 with 14/2/17 phases and counter window 9–14. The rival sidestepped before Leiyin became active at tick 23, leaving cardinal contact; at tick 26 the card remained in recovery with `action_emitted=false`, with no hit or stun. A separate stationary-target control started Leiyin at tick 1200. It hit at tick 1214 with the actor-local roll 4,938 against 9,800 bp. Tie Bu Shan absorbed all 6 damage, while poise fell by 2; the effect roll 7,946 passed its 9,500 bp check, and the reducer applied 60 ticks of hard control through tick 1274. A paused in-game capture at tick 1215 records the player active and rival in `hard_cc`. The moving-rival whiff and stationary-target hit are complementary controls; neither establishes balance or human playability.

The opening capture places the `EXIT` label on the player's starting cell; after the player moves, the marker remains on the old cell. All three candidate scenarios use `objective=defeat`, and `RtObjectiveRules.resolve_tick` returns before escape progress for that objective. The label is decorative in this playtest and does not offer escape. This projected cell is not evidence of a source portal or valid retreat route, so the topology remains provisional.

**PASS:** The [moving-rival control transcript](../../godot/reports/next_stage/b01/b01_control_playtest_evidence.json), [target-hold reducer transcript and source hashes](../../godot/reports/next_stage/b01/b01_control_hold_playtest_evidence.json), [Archived tick-1215 paused hit and stun capture](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-f91c6a67cd9901b7), [Archived two-cell opening](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-f08d75944e213b90), [Archived Liuye projectile](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-e7e813d25e1833a1), [Archived prepared Leiyin](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-3cf611bbf9001e25), and [Archived moving-rival Leiyin whiff](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-2fbae65e9dba85a0) are Godot-rendered viewport evidence. The target-hold route loaded both decks, accepted the source-backed draft, landed the attack, absorbed shield damage, and applied the selected control duration. Godot 4.6.2/GUT passes the filtered playtest file 2/2 tests (88 assertions); Godot `--check-only` also passes. The 240-file content scan, 268-file RNG scan, 142-file lab-boundary scan, documentation check, status-freshness check and `git diff --check` pass.

**NOT RUN:** The full GUT suite was not run. The target-hold capture does not draw a dedicated stun badge; the reducer transcript is the state evidence. No human playtest, world battle/save settlement or long narrated/subtitled walkthrough was completed. Both real-build mapper results remain `ok: false`, candidate content stays outside `RtContentLoader`, and B02 remains closed.

**Next:** Compare the moving-rival and target-hold controls, then review source-backed action shapes and tuning against both real builds, deck and arena assumptions. Expand the GUT run to the broader B01 compatibility suites before runtime integration. Keep the long Edge-TTS narrated/subtitled walkthrough behind the real-build gate; it must remain a detached candidate showcase unless world integration is separately justified.

### 2026-10-07 follow-up: source-backed Hantan chill action-delay playtest

The detached exact-duel candidate now exercises Hantan Zhang through the production content loader and battle reducer. In the target-hold scenario, world seed 71000 offers Chen Yu `world_hantan_zhang_01`; the speed-14 action starts at tick 0 with the selected 16/1/17 phases. Its hit at tick 16 passes the 7,800 bp source-hit gate with roll 6,813. Tie Bu Shan absorbs 27 damage, the rival loses 5 poise, and HP remains 135. The candidate's 3,500 bp `action_delay` applies and sets the rival's next foreground window to tick 76. The action-rule probe rejects a new rival attack at tick 75 and accepts it at tick 76. Hit and effect RNG cursors both advance under the pinned actor-local streams.

**PASS:** Godot 4.6.2/GUT `test_world_sparring_duel_playtest` passes 3/3 tests (134 assertions). The [reducer transcript and hashes](../../godot/reports/next_stage/b01/b01_hantan_action_delay_playtest_evidence.json) record the 18-step detached route; the [Archived paused tick-17 Godot viewport capture](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-50d03ba5fbca9efa) shows the active strike, and the [Archived tick-625 capture](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-1e6021d306c1b7de) accompanies the 35% miss branch. The target deadline is proven by reducer state and assertions. At that revision, the viewport had no dedicated action-delay badge; the presentation follow-up below adds one.

**LIMITS:** This pins one successful deterministic chance branch and one miss observation; it does not validate the 35% frequency or combat balance. It is not a world battle, human playtest, or settlement test. The real-build mapper remains blocked, candidate content remains outside runtime content, B02 stays closed, and the long narrated/subtitled walkthrough remains open. The full GUT suite was not run.

**Capture integrity:** An earlier probe wrapper rewrote the pre-existing untracked `b01_runtime_capture.json`, `b01_runtime_opening.png`, and `b01_runtime_input_01.png` through `b01_runtime_input_03.png`. No recoverable copy was found. The Hantan captures use new filenames and do not replace those shared paths.

**Next:** Review whether the target delay needs a visible status cue, finish the remaining source action/contact, real-build, deck and arena gates, then continue toward the world route and requested narrated/subtitled walkthrough.

### 2026-10-07 follow-up: visible target action-delay cue

The board presentation now receives `action_delay_until_tick` as a display fact and computes its remaining ticks from the current combat tick. It draws a cyan `迟 N` badge beneath the delayed actor while the deadline is in the future. This gives the candidate chill a visible status without changing timing, reducer state, or RNG.

**PASS:** Godot MCP validates `board_view.gd` and `board_canvas.gd`. The [Archived paused tick-17 Godot capture](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-78789af4bae90556) visibly shows `迟 59`; the [presentation evidence](../../godot/reports/next_stage/b01/b01_hantan_delay_badge_presentation_evidence.json) ties the badge to the detached state hash and prior reducer transcript.

**LIMITS:** The cue is presentation-only and validated on this detached 1v1 layout. Dense actor overlap and other board sizes still need review. B01 real-build mapping remains blocked, B02 remains closed, and no full GUT or human playtest was run for this visual change.

**Next:** Continue the remaining source action/contact, real-build, deck and arena gates, then check the delay cue on the integrated world route before producing the requested narrated/subtitled walkthrough.

### 2026-10-07 follow-up: detached timing matrix

The owner approved trying the current timing candidates in a detached duel. A new baseline-hold projection keeps Chen Yu's exact four-slot baseline deck, places the rival one cardinal cell away, and holds both actors under manual control. It remains candidate content and does not open world battle entry.

| Candidate action | Source speed | Startup / active / recovery | Counter window | Total cycle |
|---|---:|---:|---:|---:|
| Hengsao Qianjun | 14 | 18 / 2 / 19 | 12–18 | 39 ticks |
| Hantan Zhang | 14 | 16 / 1 / 17 | 10–16 | 34 ticks |
| Liuye Feidao | 14 | 10 / 1 / 12 | none | 23 ticks |
| Pofeng Dao | 14 | 12 / 1 / 13 | 8–12 | 26 ticks |
| Leiyin Quan | 14 | 14 / 2 / 17 | 9–14 | 33 ticks |
| Pofeng Dao | 13 | 13 / 1 / 14 | 9–13 | 28 ticks |
| Pudao Kan | 13 | 13 / 1 / 14 | 9–13 | 28 ticks |

`test_source_action_timing_profiles_run_in_the_detached_duel` drives all six source skills through `BattleFactory.begin` and `BattleStep.step`, then asserts action-start data and the exact active, recovery and idle boundary ticks. The speed-13 rival cases also check the scaled counter window. In the live 60 Hz Godot viewport, Hengsao started at tick 0, entered active at 18, recovery at 20, and returned idle at 39. Its source hit roll 333 passed the 7,800-bp gate; the rival's Tie Bu Shan shield absorbed 18 damage while its poise lost 4.

The same seed-71000 session then exercised the rival's speed-13 Pofeng and Pudao cards. Pofeng started at tick 40, became active at 53, entered recovery at 54 and returned idle at 68; roll 4,491 passed its 7,700-bp hit gate, with 20 damage absorbed and 3 poise damage. Pudao started at tick 69, became active at 82, entered recovery at 83 and returned idle at 97; roll 7,938 missed its 7,700-bp gate. This is one deterministic contact/miss pair, not hit-rate or balance evidence.

**PASS:** Godot 4.6.2/GUT `test_world_sparring_duel_playtest` passes 4/4 tests (437 assertions). The [validated 100-step runtime transcript](../../reports/next_stage/b01/b01_action_timing_runtime_transcript_20261007.json) records all three live actions and their phase boundaries. The [playtest evidence index](../../reports/next_stage/b01/b01_action_timing_playtest_evidence.json) links its content/source hashes to the Godot MCP viewport captures for the opening, Hengsao, rival Pofeng and rival Pudao phases.

**LIMITS:** The action timings are detached starting tunings; no legacy frame timing exists to establish equivalence, and no human timing/balance test was run. Candidate content remains outside `RtContentLoader`; both real-build mapper results remain `ok: false`, B02 stays closed, and production deck, source contact/topology and arena gates remain. The full GUT suite and narrated/subtitled Edge-TTS walkthrough were not run.

**Next:** Review source action shape and contact geometry against the real builds and provisional alley, then finish production deck and arena/draft review before considering world integration. Keep the requested long walkthrough behind that gate.

### 2026-10-07 follow-up: narrow-alley cell topology projections

Source `topology.arena.narrow_alley` provides the `exit_far` 1x1, `player_stand` 1x3 and `alley_entrance` 1x3 zone footprints plus zone-level contact edges. Schema v1 does not identify cell portal endpoints, portal width, or wall locations inside those zones, so the RT cell layout remains undecided.

Two detached 3x3 projections were rendered from the same seed and movement route. Candidate A uses `#.. / E.. / #..`: it keeps the three cells in each projected 1x3 footprint and gives `player_stand` three cardinal contacts with `alley_entrance`. Candidate B uses `##. / E.. / ##.`: it blocks the upper and lower cells in `player_stand` to leave a one-cell throat. A preserves the authored rectangular footprints; B adds two walls absent from the source. A is the lower-assumption option for continued provisional route work, but neither projection is selected for runtime content.

The [evidence index](../../godot/reports/next_stage/b01/b01_topology_projection_evidence_20261007.json) pins source hashes, route state and capture hashes. The [Archived A center-contact capture](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-f58b6e81c11a71ba) and [Archived B center-contact capture](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-50e9109de7952392) are 1280x720 images saved from Godot's in-game viewport. Both show the same player and rival cells after the recorded move; the board cells above and below the throat distinguish the projections.

**PASS:** Godot 4.6.2/GUT `test_world_sparring_duel_playtest` passes 5/5 tests (471 assertions). The B route enters the center cell and its upper-flank move remains blocked. `check_gd --no-import` passes for the changed test and capture harness; `check_content` scans 240 files with 0 violations, `check_docs` passes, status freshness passes for all six labs, and `git diff --check` passes. Both projection scenes start and run headlessly for 90 frames. The viewport evidence records draft and action-board frames plus the matching post-move frame for each candidate.

**NOT RUN:** Full GUT and independent human playtest were not run.

**LIMITS:** This is scripted in-engine evidence, not an independent human playtest. It compares cell assumptions only; it does not resolve the source portal geometry, prove arena balance, clear either real-build mapper, or authorize live battle entry. Candidate content remains outside `RtContentLoader`, and B02 remains closed.

**Next:** Keep topology provisional while continuing independent deck and arena/draft review. Use A as the provisional route only if a route is needed before source cell-level topology is authored; ask the owner before promoting either projection.

### 2026-10-07 follow-up: source-deck opening offers

The [offer audit](../../godot/reports/next_stage/b01/b01_deck_offer_distribution_20261007.json) runs the experiment bundle through `RtContentLoader`, `RtBattleFactory` and the actual deck initializer for seeds 1–2048 in both baseline and learned-control scenarios, plus a seed-71000 example. It pins the nine source inputs and candidate bundle content hash. This is a deterministic sample of the initializer, not a probability or balance claim.

The two Chen Yu decks each have eight instances and produce five opening offers. Across the fixed sample, every offer contains its first authored card as the opening core and at least three distinct skills. Baseline offers contained three distinct skills in 886/2048 cases and all four in 1162/2048; the control build returned 887/2048 and 1161/2048. The core is Hengsao for the baseline deck and Leiyin for the control deck because those are the first source slots in the candidate lists. The source loadouts do not define an opening-core policy; this is inherited RT behavior still pending gameplay review.

The rival deck has four instances, so the configured five-offer limit yields four offers. Every sampled rival offer contains both source skills, with two Pofeng Dao instances and two Pudao Kan instances. The [Archived seed-71000 opening capture](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-125abe0c7ae2cdfd) shows the player's five-card draft in the 1280x720 Godot viewport.

**PASS:** Godot 4.6.2 executed 4096 sampled factory initializations and two seed-71000 preview initializations; the runner's core, size and skill-coverage checks pass. `check_gd --no-import` passes for the audit runner, and all nine hashes in the report verify against the current checkout.

**LIMITS:** The sample does not model card choices, later draft rounds or combat outcomes. The 600-tick draft cadence remains inherited and was not exercised; no human draft or balance playtest was run. Candidate cards remain outside `RtContentLoader`'s closed runtime bundle, and both real-build mappings remain blocked.

**Next:** Review whether the first-slot core and four-card rival opening produce the intended draft decisions during the detached duel playtest. Then review the inherited draft cadence and arena route before considering runtime integration.

### 2026-10-07 follow-up: inherited periodic-draft probe

The detached baseline-hold preview completed its opening picks, then advanced the reducer 600 logical ticks without commands. The second draft opened at tick 600 with five player offers and all four rival cards. The viewport/report show both actors idle at unchanged HP (Chen Yu 120/120, rival 135/135); committing the player's three picks returned to action and moved the next deadline to tick 1200. This confirms the existing candidate route and reset arithmetic, not that a ten-second draft cadence feels good in play.

The [probe report](../../godot/reports/next_stage/b01/b01_periodic_draft_probe_20261007.json) pins 11 source hashes and the 1280x720 [Archived Godot in-game capture](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-5281d2d490e6b86a). The capture was saved from the rendered viewport after the reducer reached the second draft.

**PASS:** Godot 4.6.2 capture scene completed with no recorded errors; all 11 source hashes and the screenshot hash verify. `check_gd --no-import` passes, and the current focused B01 GUT suite passes 5/5 tests (471 assertions), including the detached action-timing profiles selected for playtest.

**LIMITS:** The reducer advanced logical ticks immediately; this is not a ten-second wall-clock recording, a human draft/playtest, or cadence/balance validation. No combat action occurred during the idle interval. The 600-tick value remains a candidate. Candidate content stays outside runtime content, real-build mapping remains blocked, and B02 remains closed.

**Next:** Review the opening core, four-card rival offers, action timings and periodic cadence together in an actual detached duel, then continue the source geometry and real-build gates. Keep topology provisional and the narrated/subtitled walkthrough behind those gates.

### 2026-10-07 follow-up: paired real-build core-action comparison

The detached playtest now compares the baseline and learned-control Chen Yu builds from their actual legacy `LoadoutDef` slot-zero skills: Hengsao Qianjun and Leiyin Quan. Both runs use the same seed, 3×3 center-contact board, rival, actor stats, adjacent-all candidate shape, and one-card opening. The source-linked candidate profiles are 18/2/19 for Hengsao and 14/2/17 for Leiyin. Both deterministic contacts are absorbed by Tie Bu Shan without changing the rival's 135 HP; Hengsao deals 4 poise, while Leiyin deals 2 poise and applies the selected 60-tick stun.

**PASS:** Godot 4.6.2/GUT `test_world_sparring_duel_playtest` passes 8/8 tests (676 assertions), including the paired build comparison. The comparison asserts the two source loadout identities, matching board and actor stats, candidate phase profiles, contact events, passive absorption, poise and control result.

**NOT RUN:** Full GUT did not complete; its broad-directory run was stopped after GUT selected the whole unit suite. No independent human timing or balance playtest was run, and this comparison did not produce a fresh viewport capture.

**LIMITS:** This is one fixed-seed reducer comparison on the provisional center-contact projection. It does not measure win rate or balance, resolve source portal geometry, validate either build for world entry, or promote candidate cards into runtime content. The narrated walkthrough remains a separate saved-capture montage for B01.

**Next:** Continue source-to-cell contact and arena/draft review with both builds represented. Keep the alley projection provisional until cell-level source geometry or an owner selection resolves it; keep world battle entry closed.

### 2026-10-07 follow-up: combined opening, core action, and periodic draft

The [combined playtest report](../../godot/reports/next_stage/b01/b01_combined_draft_action_playtest_20261007.json) drives the normal player draft signal in a rendered Godot scene, plays the source-backed Hengsao core card through `RtBattleSession`/`RtBattleStep`, then advances the same detached duel to the next draft. It uses the temporary A centerline projection with no runtime promotion. At seed 71000 the player sees five offers across three source skills and selects Hengsao, Pofeng and Liuye; the NPC rival has four source instances across its two skills and auto-prepares three at scene startup. Hengsao uses 18/2/19 ticks: phase boundaries are 18, 20 and 39, with the actor idle in state at tick 40. The deterministic hit roll is 1,146 against 7,800 bp; the rival passive absorbs all 18 HP damage while the hit removes four poise. The second draft opens at tick 600 with five player offers and four rival offers; both actors are idle, HP remains 120/135, and committing the second picks sets the next deadline to tick 1200.

The report pins the three Godot viewport captures: [Archived opening draft](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-d7cfd5a29038e860), [Archived Hengsao active](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-b670c5086ed6b100), and [Archived periodic draft](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-d7f7fe2bffb3dc6d). Each is 1280×720 and has a SHA-256 entry in the report.

**PASS:** Godot 4.6.2/GUT `test_world_sparring_duel_playtest` passes 9/9 tests with 1,312 assertions. Changed scripts pass `check_gd --no-import`; the Godot Compatibility renderer saved all three in-game captures without errors.

**NOT RUN:** Full GUT, a wall-clock ten-second cadence review, independent human input, and human timing/balance playtest. The reducer advances the 600 ticks immediately for capture.

**LIMITS:** This is one scripted seed and one core action in a detached manual-target scenario. It does not measure combat balance, source portal geometry, a world battle, save/settlement/reward behavior, or human pacing. Projection A remains an experiment route only; both real-build inspections are still blocked and B02 stays closed.

**Next:** Continue the source action-shape/contact and arena review. Resolve the source-to-cell alley geometry or obtain an owner topology choice before runtime promotion or the continuous B01 walkthrough.

### 2026-10-07 follow-up: Beiming speed through Leiyin contact

The [speed-to-contact report](../../godot/reports/next_stage/b01/b01_beiming_speed_contact_20261007.json) compares the same seed, detached scenario, battle identity and commands with speed 14 versus the effective speed 11 produced by the real Beiming accessory. The selected Leiyin profile changes from 14/2/17 to 18/3/21; its contact tick moves from 14 to 18. Both hits use roll 5180 and remove two poise. The speed-11 hit applies the candidate stun for 60 ticks, with rival HP remaining 135 after the mapped Tie Bu Shan shield. World state remains unchanged.

**PASS:** Connected-editor replay and script validation; 37 source hashes verify the tested path. Godot in-game captures show the [Archived prepared draft](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-de9538d4f0155cd9), [Archived startup](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-f3e27d1e3a5c729b), and [Archived tick-18 contact](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-74fedc2438d2f50f). Mapper `ok: false` with 11 blockers remains in force.

**NOT RUN:** Focused GUT returned no result before the 120-second MCP timeout; full GUT, a continuous narrated video, and human pacing/balance review remain unrun.

**LIMITS:** This fixed-seed comparison validates one action under the detached candidate. It does not certify the real build, the alley topology, balance, world entry or settlement. Candidate data remains outside runtime content.
### 2026-10-07 follow-up: equipment-adjusted speed action profile

The [Beiming speed-profile report](../../godot/reports/next_stage/b01/b01_beiming_speed_action_profile_20261007.json) exercises one cross-layer path using Chen Yu's control build. The actual control manual and Beiming accessory pass through the loot ledger and reducer. Inspection maps the equipped build to effective speed 11; only that speed value is transferred into the detached B01 control-hold scenario before starting candidate Leiyin. At 60 Hz, `source_ratio_v1` produces startup/active/recovery values 18/3/21 and counter ticks [12,18]. The canonical source state remains unchanged.

**PASS:** Godot editor script validation and focused editor replay; the report pins the source/setup state hashes, runtime and experiment content hashes, and all 31 source file hashes.

**NOT RUN:** GUT execution, action advancement/contact/effects, a screenshot or video from this probe, and human timing/balance review.

**LIMITS:** The mapper still returns `ok: false` with 11 blockers. The probe proves only the selected equipment-to-speed-to-startup path; candidate timing has no legacy tick equivalence, and the remaining actor/scenario values are detached fixtures. Alley cell geometry, both real-build mappings, continuous narrated gameplay evidence and B02 remain open.

### 2026-10-07 follow-up: source-matched deck visibility and topology hold

The read-only B01 preflight now identifies the source-matched experiment candidates by size: eight cards for Chen Yu and four for the Qinghe rival. It labels both as outside production content. The owner chose to keep the narrow-alley seam blocked until authoritative source geometry provides cell portals and interior obstacles; the screen continues to show that topology blocker, keeps Start disabled, and does not enter battle.

The [in-game capture report](../../godot/reports/next_stage/b01/b01_preflight_deck_candidate_view_capture_20261007.json) records seven passing visibility and gate checks. The [Archived 2560x1440 Godot viewport capture](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-b5af33915c89a9b2) was visually inspected. Production deck integration, remaining source skill mappings, world entry and B02 remain blocked.

**NOT RUN:** Focused GUT execution and independent human usability or balance review.

**Next:** Continue production skill/deck mapping independently of topology. Resume the alley projection only when source cell geometry is authored and reviewed; keep B02 closed.

### 2026-10-07 follow-up: live world-map preflight route

The actual `SkeletonMain` world-screen rival button now has capture evidence with the current experiment-deck summary. It opens the Main-owned read-only overlay from a canonical fixed-seed in-memory source state; the report records unchanged source hashes before, during and after inspection, no files in the isolated test save directory, no start intent, and focus returning to the world-map button. The owner-selected source-geometry hold remains visible, and `route_ready=false`.

The [live-route report](../../godot/reports/next_stage/b01/b01_live_world_preflight_20261007.json) records eleven passing checks and matching hashes for fourteen source files. The [Archived 2560x1440 Godot viewport capture](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-3f6d15cd4149ebe4) was visually inspected.

**NOT RUN:** GUT execution, ordinary human input, combat entry, save/settlement/reward behavior, and human combat-feel review.

**Next:** Continue source skill/build mapping independently of topology. Keep B01 battle entry and B02 closed while source cell geometry remains unauthored.

### 2026-10-08 follow-up: source-matched thunder resistance component

The detached one-shot candidate now maps Benlei Dao's source `thunder` element and Jin'gang Bodyguard's signed thunder resistance value (`-10000` basis points) behind the `elemental_damage` ruleset gate. RT folds resistance as `clamp(10000 - signed resistance, 0, 30000)`, floors that factor before Huiyan critical damage, and draws no additional random value. The focused kernel test pins flat damage 15 to 37 against a neutral target and 75 against the source weakness. This mapping covers only the thunder/resistance component; `control_toughness`, `flat_reduction`, status application and the complete Jin'gang build remain unmapped.

The [refreshed Godot capture report](../../godot/reports/next_stage/b01/b01_oneshot_capture_report_20261008.json) records 250 seconds and 3,744 in-game viewport frames at 1280×720, cycling through 33 detached scenarios. Its event log contains 17 thunder hits against the `-10000` source resistance; each resolved as an 85-damage Huiyan critical with a 20,000 bp elemental factor. The [Archived matching Godot frame](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-56d4d19198fdb73a) shows the target after the first hit. The regenerated [Archived Edge TTS narrated addendum](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-6a485540fafadf5c) is 236.933 seconds with burned-in captions and SRT; the combined walkthrough is 798.536 seconds.

**PASS:** The in-game B01 GUT runner passed 98/98 tests and 5,715 assertions across the selected `test_rt_b01_*` and `test_world_sparring_*` scripts. The capture report records no reducer or viewport errors. The footage is scripted detached evidence, not ordinary-input timing or balance acceptance.

**LIMITS:** The target is a source-status proxy rather than a full boss construction. The capture does not exercise source portals or inner walls, world battle entry, canonical saving, settlement or rewards. The user selected to keep the narrow-alley seam blocked until authoritative portal endpoints and interior wall geometry are supplied; B01 world entry and B02 remain closed.

**Next:** Continue only source-backed skill/status mapping that does not require the unresolved arena. Keep world entry blocked until the authoritative source geometry is available and reviewed.

### 2026-10-08 follow-up: Jin'gang static flat-damage reduction

The detached Benlei/Jin'gang candidate now also maps the exact static `StatusDef.flat_reduction=10` value from `status.qinghe.jingang_bufang`. Ruleset schema v7 adds the `flat_damage_reduction` gate; scenario schema v8 pins the nonnegative target value, and observation schema 7 exposes it. The actor value is canonical and checkpointed. It has no runtime status accumulation or decay behavior.

The source order is defense, subtract ten flat damage, elemental resistance, Huiyan critical, then the final one-point minimum. The focused kernel test pins 15 flat damage to 37 against an unarmored neutral target, 25 against the source status with both reduction layers, and 1 at full elemental resistance. The test also checks the ruleset/schema gates, observation, checkpoint restore, and unchanged actor RNG cursors in [the focused GUT report](../../godot/reports/next_stage/b01/b01_flat_reduction_gut_20261008.json).

The earlier kernel-only checkpoint was followed by the expanded two-file regression and refreshed media recorded below.

**LIMITS:** This is detached kernel support using the status value as static encounter-start data. Dynamic control toughness, status application/decay, the complete Jin'gang build and production deck remain unmapped. It does not open B01 world entry or B02.

**Next:** Keep the alley seam blocked until authoritative portal endpoints and interior wall geometry are supplied and reviewed. Continue source-backed skill/status mapping that does not depend on that geometry.

### 2026-10-08 follow-up: B01 source flat reduction and refreshed one-shot evidence

The opt-in candidate maps Jin'gang Bodyguard's exact static `flat_reduction=10` alongside its signed `-10000 bp` thunder weakness. The damage fold is defense, static flat reduction, elemental resistance, Huiyan critical, then the final one-point minimum. For the captured Benlei hit this resolves to 35 damage (`(17 - 10) × 2 × 2.5`). Dynamic control toughness, status application/decay and the complete source boss build remain unmapped.

**PASS:** Godot 4.6.2 focused GUT passed 21/21 tests and 2,789/2,789 assertions across the B01 damage and world-skill candidate files, with no pending tests. The refreshed [in-game capture report](../../godot/reports/next_stage/b01/b01_oneshot_capture_report_20261008.json) records 250 seconds, 3,748 captured frames, 23 detached scenarios and no reducer errors. It includes 28 thunder-weakness hits at 35 damage each; the [Archived Godot screenshot](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-56d4d19198fdb73a) shows the target at 100/135 HP after the hit. The regenerated [Archived Edge TTS walkthrough](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-0291dc03c3f77174) runs 802.736 seconds with an [SRT track](../../reports/next_stage/b01/oneshot_walkthrough_2026-10-08/jianghu_next_stage_walkthrough_2026-10-08_full_oneshot.srt); the addendum is 241.133 seconds. ffprobe confirms H.264/AAC at 1280×720 and 30 fps. These values supersede the preceding elemental-only capture note and its 85-damage result.

**LIMITS:** This is scripted detached evidence, not human timing or balance acceptance. The proxy target is not a full boss construction, candidate timing and 40/35 poise remain unvalidated, and no portal or inner-wall geometry is inferred. The owner-selected source-geometry hold remains in force; B01 world entry and B02 stay closed.

**Next:** Continue source-backed skill/status mapping independent of arena geometry. Keep world entry blocked until authoritative portal endpoints and interior wall geometry are supplied and reviewed.

### 2026-10-08 follow-up: owner-selected source-turn cadence

The owner selected **30 RT ticks per legacy turn** for both source-turn Qi regeneration and Jin'gang control-toughness decay. The detached candidate keeps the source amounts unchanged: Chen Yu 6 Qi, the Qinghe rival 5 Qi, and the Jin'gang source-statline candidate 4 Qi per source turn; its toughness meter decays by 15 each source turn. Qi caps at actor `qi_max` and ruleset `qi_cap`; toughness clamps at zero. Both effects apply on positive multiples of 30 before same-tick draft opening and combat work, without adding random draws. This is a starting cadence for the detached candidate, not legacy timing equivalence or a global rule for every turn-based effect.

This follow-up supersedes the earlier flat-reduction note's dynamic control-toughness limitation. General status application/decay, the complete Jin'gang build, production deck and source arena geometry remain unresolved.

The candidate source-statline regression verifies the 30- and 60-tick boundaries, Qi changes `10→16→22` and `10→14→18`, toughness decay `35→20→5`, unchanged RNG cursors, and the ordering before a boundary-tick draft. Its earlier [focused report](../../godot/reports/next_stage/b01/b01_jingang_source_statline_gut_20261008.json) records 4/4 tests and 130 assertions; the [eight-script report](../../godot/reports/next_stage/b01/b01_source_turn_regression_gut_20261008.json) records 59/59 and 5,017 assertions on source commit `c35a8031`. The Godot game-side [capture report](../../godot/reports/next_stage/b01/source_turn_effects_walkthrough_20261008/capture_report.json) pins seven 1280×720 viewport captures. The [Archived 143-second narrated chapter](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-0e5a2237a8b9278a) includes Edge TTS audio, subtitles and burned-in captions; it is appended to the [Archived 945.736-second B01 walkthrough](../../reports/ARCHIVED_GENERATED_MEDIA.md#media-0291dc03c3f77174).

**Current verification:** On current checkout `f71b1b1`, Godot 4.6.2 / GUT 9.6.0 passed 31/31 focused B01 tests with 2,281 assertions and no failures or pending tests. This includes 26 mapper tests (853 assertions) and five detached Jin'gang tests (1,428 assertions). The [current-checkout report](../../godot/reports/next_stage/b01/b01_owner_cadence_current_checkout_gut_20261008.json) pins the source hashes and console logs. This remains detached candidate evidence, not world-entry or balance acceptance.

**LIMITS:** These are scripted detached source-mapping checks and captures, not human pacing, usability or balance evidence. The candidate Jin'gang profile is not a complete boss setup. The source portal endpoints and inner-wall geometry remain unresolved; B01 world entry and B02 stay closed.

**Next:** Continue source-backed B01 skill/status mapping that does not depend on the held arena geometry. Keep world entry and B02 closed until the source geometry is supplied and reviewed.

### 2026-10-08 follow-up: Jin'gang kill-stance candidate pin

Mapping version 28 now independently pins the exact boss `LoadoutDef.stance=kill` profile and candidate treatment. The source executor has no hidden or stance-fallback row for `kill`, scans source slots in order, then falls back to basic attack, movement, or idle. The detached fixture instead uses `control_mode=npc`, `rt_policy_v1`, and its nearest-enemy prepared-card selector. The mapper emits `experiment_only_world_stance` because RT policy selection does not reproduce the legacy ordered-slot choice; no equivalence or world-entry claim is made.

**PASS:** Godot 4.6.2 `test_world_sparring_mapper.gd` passed 25/25 tests with 814 assertions; `test_world_sparring_preflight_view.gd` passed 3/3 with 25 assertions. The mapper and preflight view passed Godot Pro script validation and per-file `--check-only` compilation. Full `check_rng.py` scanned 286 files with 0 violations; `check_lab_boundary.py` scanned 155 files with 0 violations; `check_docs.py` reported no number mismatches or incomplete gates.

**LIMITS:** The stance pin is detached candidate evidence only. No new gameplay capture was made because no runtime gameplay rule changed. The production deck and authoritative arena geometry remain unresolved; B01 world entry and B02 stay closed.

**Next:** Continue source-backed B01 candidate mapping outside the held topology seam. Keep world entry and B02 closed until portal endpoints and inner-wall geometry are supplied and reviewed.

### 2026-10-08 follow-up: candidate deck selector and opening-core pins

The detached deck mapper now verifies that each per-card target policy matches the source slot target rules for that candidate skill, that two copies preserve the source policy distribution, and that the first candidate card remains the skill in source slot zero. Area cards must omit a per-card selector because the candidate skill shape defines their target set. Missing selectors, changed selectors, unrepresentable repeated slots, empty source builds, or a shifted opening card leave the candidate preview empty and retain `unmapped_rt_deck`.

**PASS:** Godot 4.6.2 / GUT 9.6.0 passed the mapper selection (26 tests, 867 assertions, 0 failures or pending). Godot MCP compiled the changed mapper, test and [focused runner/report](../../godot/reports/next_stage/b01/deck_candidate_mapping_gut_20261008/README.md). Regression cases reject changed/missing selectors and an opening-core shift; existing real-build candidate decks remain accepted for detached preview.

**NOT_RUN:** Full GUT suite, human-input playtest and visual capture. This mapper-only change does not alter runtime gameplay presentation.

**LIMITS:** Candidate decks remain outside `RtContentLoader` and the production-deck blocker remains. These checks do not establish legacy selector equivalence, balance or world-entry readiness. Authoritative portal endpoints and inner-wall geometry remain unresolved; B01 world entry and B02 stay closed.

**Next:** Continue source-backed detached action/contact and production-deck review outside the held topology gate.
