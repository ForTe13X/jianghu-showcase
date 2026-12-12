# A19 — replay-safe two-resident battle bridge

Status: ADOPTED_CONTRACT / IMPLEMENTATION_NOT_RUN. This bounded ADR-0016 continuation is not a new hostility framework or a claim of playable completion.

## Baseline and authority

The coordinator adopts this contract on the isolated branch codex/qinghe-resident-violence-dual-target-a19, from A18 commit 8e6abc4d1cbee736d298ba45cc86451884478a32, tree c47886acd969dce600395500929bd2bb4d4e11b6. A18's implementation tests do not test this amendment. The prior first-resident contract remains the historical A-He baseline; the A19 changes below supersede its singular seed, nine-input binding and globally locking receipt.

Prepared decision source: D:/Documents/Dev/Jianghu-outputs/qinghe-a19-adoption-preparation-20260903/PREPARED_ADOPTION.md, SHA256 e1fcd1b72255462c09a6def68dad2eb001c15f1712349ffd81d4b174fc92b170. Independent preparation REFUTE: REVIEW.md in qinghe-a19-adoption-preparation-refute-20260903, SHA256 83a2429f33fbc1bc91e5ea111c8ef82cc36f62245f217ccfb852b1030badb709. That PASS_WITH_OPEN_ADOPTION_DECISIONS was contract preparation only. This document selects those bounded decisions; runtime acceptance still requires fresh implementation evidence.

## Closed identity and content set

Exactly these two Skeleton-owned target/environment keys are admitted; validate the entire collection atomically, not just the selected row:

| Target | Environment | Encounter | Central name key | Enemy unit |
|---|---|---|---|---|
| npc.qinghe.a_he | east_teahouse_floor_1 | encounter.qinghe.a_he_teahouse_assault | npc_a_he_name | a_he |
| npc.qinghe.shen_shuoshu | east_teahouse_floor_1 | encounter.qinghe.shen_shuoshu_teahouse_assault | npc_shen_shuoshu_name | shen_shuoshu |

Each mapping row has exactly encounter_id, crime_id, witness_rule, protected, reason. Both use crime.assault, east_teahouse_floor_1_public, false, available. Reject missing, extra, duplicate, unknown, swapped, mistyped or malformed rows, including an unselected row. No scanning actors/files/sprites, partial admission, default A-He, or permissive size>0 validation.

Shen becomes a bounded public interaction identity with daily canonical presence for valid integer day>=0. Preserve all three existing scheduled identities and their rules. Preserve Shen's authored cell[57,12] and A-He's[49,10], qinghe.east_teahouse/floor_1, all geometry and movement/roof authority. Other six named residents have no violent mapping. No persistent death, mood, relationship, service closure or new save field is added.

New content is precisely combat_lab/data/loadouts/shen_shuoshu.json and combat_lab/data/encounters/shen_shuoshu_teahouse_assault.json. Shen character/loadout identity is npc.qinghe.shen_shuoshu, display_name 沈说书, hp72/inner0/attack7/defense4/speed10/evasion4/qi_regen0, normal grade, kill stance, empty passive_id/lightness_id/slots. This conservative ordinary-resident fixture is not Lore, balance approval or a skill/art deliverable. Use the existing basic_attack fallback. The encounter is schema_version1, defeat, doctrine empty, sweep_allowed=false, intel_level3. Keep the existing player template/qi_regen6 and Main's live-player assembly; enemy unit shen_shuoshu is side enemy.

Reuse exactly topology.arena.qinghe_east_teahouse_floor_1 and its existing v2 arena. Player starts teahouse_west cell[0,2]; Shen starts teahouse_east cell[4,2]. Existing A-He encounter/loadout, arena/topology/partition/portal/blocked/chokepoint/deployment bytes and Layout geometry/anchors/arena projector are pinned. No cosmetic backdrop-derived obstacle or copied rival/pursuit kit.

## Public seed and intent v2

Production Town context uses violent_target_seeds: an Array of exactly two Dictionaries sorted by (target_id,environment_key), including unavailable actors, with the same Main-computed fingerprint. Invalid complete canonical state or mapping yields an unavailable/empty collection. No old violent_target_seed production fallback.

Each seed has exactly eight keys: target_id, display_name, environment_key, encounter_id, protected, state_allowed, state_reason, pre_state_hash. Preserve strict current types; names must match the closed central-name mapping. pre_state_hash is TYPE_STRING of exactly64 lowercase hex characters, computed only by Main as StateHash.of(valid_live_state). Reject coercion, StringName/number/null, uppercase, empty, missing or extra keys. Do not introduce nonce/counter/new seed field/save field/RNG draw.

Each public DTO retains exactly eleven keys: target_id, display_name, environment_key, encounter_id, visible, same_floor, reachable, protected, allowed, reason, binding. The signal remains violent_requested(target_id,binding), exactly two arguments. No report, stats, raw seed, witness/crime data or transaction plan crosses this signal.

binding = StateHash.of({target_id,environment_key,encounter_id,player_tile,site,floor,current_day,allowed,reason,pre_state_hash}). This ten-input binding is snapshot freshness, not a credential or chronology guarantee. Byte-equivalent canonical state without a settlement may produce the same binding; no new clock/nonce is authorized.

Layout remains pure: it validates strict seeds/locality and requires nonempty StateHash.of(the supplied read-only canonical snapshot)==seed.pre_state_hash before projecting. That snapshot is only consistent context, never live authority. Main independently rebuilds the current seed/projection from live state and compares BOTH the incoming binding and current screen DTO before setup/resolve/save. The existing internal-plan prehash check is retained but cannot substitute for rejecting an old public signal before a fresh plan is built.

All availability/setup/plan/commit/report/witness helpers take explicit target and authored environment; no missing-argument A-He defaults. Revalidate exact site/floor/target anchor, finite in-bounds walkable player position/pixel_cell, live focus, presence/visibility, strict distance<52, existing four-neighbor reachability, can_act/nonterminal, protection and not-defeated. Do not add a new raycast policy.

## Confirmation and display history

E remains talk-only. First dangerous activation arms only the current target+binding; the second explicit non-echo activation emits exactly once while eligible. Cancel, move, floor, focus, context or page change clears the arm. Preserve A18 modal/clip/visibility/quote/focus and held-key guards; a clipped or hidden required warning cannot authorize an intent.

Pending is a transaction latch. A committed receipt is display/history, NOT a global lock on all residents. After legal return, another eligible resident—or the surviving original resident under existing can_act/defeated policy—requires a fresh two-stage action/current binding. Never migrate the old arm/report/receipt into the new target. A save failure releases pending/arm without changing canonical state; a newly performed two-stage retry may use the same fingerprint/report/crime identity.

Root owns central copy. New keys resident_violent_confirm_named and resident_violent_armed_named take the validated display name; resident_violent_receipt_named takes name, crime instance, wanted points, tile heat, report hash. The existing resident_violent_receipt fallback retains exactly four arguments and becomes neutral, so protected Journal code cannot mislabel Shen as A-He. Existing confirm/armed keys are retained for baseline compatibility, but A19 Town must consume the named keys. battle_role_resident_violence is neutral at its existing one-argument arity. The encounter name key is shen_assault_encounter_name. Names never come from untrusted arbitrary text; no Journal/layout/theme redesign is leased.

## Settlement and exactly-once consequences

One accepted intent resolves one real battle_context/report, used unchanged for settlement and playback. Validate the complete two-unit expected roster (uid, side, character/loadout), setup hash, topology/arena, casualty/final identities and full report. Equal-stat A-He/Shen reports are not interchangeable. Renderer only replays; no re-simulation or hand-edited report.

Retain existing advance_after_battle candidate reducers; create one ClCrimeEvent, call ClCrimeLedger.commit once and crime Reducer.apply once. Use the existing max+1 crime#NNNNNN allocation, CrimeDef and deterministic public-location witness rule. It is not a claim that a particular rendered NPC saw the action. wanted/tile law_heat/faction.six_doors and pursuit/capture retain their existing authorities. No stars, parallel heat, new loot/multipliers or court/prison/ransom/confiscation scenes.

Save the full candidate before promoting live state or entering BattleScreen. Failure preserves live StateHash, existing save bytes, screen/locality, HP/coin, seed/count/defeated, crime sequence, wanted/law/faction and every named RNG cursor. Release pending so fresh two-stage retry returns the same report hash and next crime identity. A prior successful non-defeating settlement changes existing state: old binding must remain stale after normal return and same-day medicine/rally recovery, including cold reload.

## Falsifiable implementation gates

- Real supported low-HP non-defeating battle; retain B0, settle, return normally, recover with existing medicine/rally on the same day, refocus legitimately. Replay B0 must cause zero resolves/RNG/save/state/receipt changes. Fresh two-stage confirmation may proceed if eligible. Repeat after cold reload; do not hide behind defeated target or an open BattleScreen.
- Supported HP/equipment/resource changes with unchanged next_seed invalidate old bindings while the canonical snapshots differ. Do not claim chronology after an entirely equal snapshot.
- Atomic closed mapping/seed validation: missing second target, duplicate/extra/unknown/swapped/mistyped or unselected malformed row; wrong name/content; seven-key/extra-key/hash casing/type/empty/mismatch; old singular fallback all reject.
- Preserve the existing protected-target oracle explicitly: production mapping protected=true is now atomic-invalid because both adopted rows are false; separately a strict pure Layout seed with protected=true must still project allowed=false/reason=protected. Split these assertions rather than deleting the old safety property.
- Full first/cancel/second and held-key/release/echo cases; stale context, hidden/offscreen quote, pending duplication, move/focus/floor/page loss preserve zero/one intent rules.
- Wrong equal-stat target report, uid/character/loadout, extra enemy/wave/casualty/outcome, altered same-ID arena/content, stale plan/report/receipt reject atomically before state/RNG/save.
- Save-failure preservation and fresh explicit retry; two eligible same-day fresh target actions yield consecutive distinct crime identities without the old receipt lock.
- Preserve existing A-He deterministic content/setup, rival spar/disturb, automatic spatial movement/obstacle/contact/report cues, tea/rest/medicine, market, caravan/return/save/cold reload, collision/roof and all A18 UI assertions. Migrate old schema fixtures atomically, never remove/weaken their behavior oracles.

Run targeted suites plus full GUT, compile, content/RNG/boundary/project/docs/freshness and Python gates. Freeze exact source/tree; independent reviewer (not the writer) consumes it; final import follows reader release. Tests, committed/pushed Draft PR, CI, native multi-frame evidence, presentation receipt and HUMAN_ACCEPTANCE remain separate. No runtime acceptance is asserted by this contract-only commit.

## Ownership and stop line

Root owns shared docs/registries/central copy and Git transport. One later runtime writer receives an exact baseline/tree, enumerated function/path lease, pinned geometry/core/A-He/Journal files, negative cases, consumer and handoff. No source writer is authorized by this document alone. No retired-task dependency, unknown WIP overwrite, shared-history rewrite, paid generation or gate weakening.

Current: adopt and independently verify this exact-baseline contract. Ready: bounded runtime bridge. Following: frozen independent QA, original-resolution native gameplay and actual art admission. B capture limitations do not block A. Other six residents, complete skill/sprite/art kit, full life buffs/housing, continuous full loop/audio/subtitles and Human Acceptance are not completed here.
