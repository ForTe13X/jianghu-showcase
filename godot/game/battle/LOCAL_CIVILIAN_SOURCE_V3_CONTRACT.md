# Local civilian source V3

Implementation candidate; actual qualification is recorded in [STATUS](../STATUS.md). [Design one-page](../../../docs/design/CIVIL_RESPONSE_ONE_PAGE.md).

## Admission and content

`local_civilian_source_v3.gd` is a pure producer, not a world writer. It requires a valid explicitly enabled Town4 or Town5 with Life3, no unfinished response job, actual player/build, a street/exterior schema2 binding and a victim distinct from actual Lin Wan (林晚) and Lu Qing. All three residents must have real canonical same-plane cells and fit the existing32x24 source window; each must have a connected legal route. The first producer refuses an additional actual resident inside that window rather than ignoring its occupancy or inventing a location. Other cases use V2; this is not universal police admission.

SourceV3 calls the public V2 producer separately for each actual resident, preserves genuine base characters/loadouts and explicit profession packs, then reparses actual player/resident skills/decks against Ruleset18 and Scenario19. The unchanged V2 backing JSON directory is deliberately reused; materialized IDs are `rt.ruleset.local_civilian_v3` and `rt.scenario.local_civilian_v3`. Its hash binds base setup, actual participant source hashes/rows, explicit duty policy, authorized exits and all executable definitions. Frozen setup equality is independently rebuilt for every restore. Host alone allocates the existing battle-stream seed. No new RNG stream or runtime concept pixels.

Participant map is exact `{player:"player",resident:<actual victim>,reporter:"npc.qinghe.lin_wan",officer:"npc.qinghe.lu_qing"}`. Duty `scheduled_work_patrol_commute_v1` checks the actual officer commitment and current authored work/patrol period, including travel to that duty; need-driven rest/food commitments do not qualify. Canonical source poses are required; no authored fallback/start substitution.

## Durable transaction

`local_civilian_response_transaction.gd` and protocolV3 own active8/receipt7, prefix `rt.battle.local_civilian_v3_`, with the existing source/checkpoint/return fields plus ordered distinct affected-person commits. Recovery reverses only actual law changes to reconstruct the frozen origin, independently replays every original offense proof, requires absence of that victim in its proof base, exact original trigger in proof/current state and nonrewound current tick, then reproduces the full ordered ledger arithmetic. Each new affected person is an immediate replay/save barrier. Retry matches the exact payload and segment, producing no second crime.

Kernel reporting/arrival progress stays inside the pending checkpoint. Ordinary life remains frozen. Terminal settlement consumes only the saved drained result and public Life/Jobs rebase, exact capped terminal HP/Qi, source-authorized physical return and nonlethal NPC endpoints. The receipt freezes result, first crime, actual participant identities, full response export, raw terminal HP and explicit law-resolution hashes/heat. Capture alone permits HP1 from raw0 and existing LawSim lose consequences. No new loot, permanent resident death/injury, legacy seed/day change or farm record occurs; battle count increments once iff any assault occurred.

Main CAS-saves life/unfinished response job/player pose/law/resources/receipt/clear-active atomically. A committed escape cannot erase a still-moving messenger. Town4's Job1 exploration clock retains reporting, real officer travel and one-minute last-known search. Town5's newly created unfinished response jobs opt into Job2, including actual-presence occupancy for a remaining messenger; absent presence cannot turn the stored bookmark into a body. Retained Job1 records keep their old meanings. Save/Continue retains exact people and physical player bookmark. SourceV1/V2, active6/7, receipts5/6 and historical saves keep their own source/content and meanings.

## Verification limits

Four-body source, snapshot, replay, job/life, save compatibility and presentation checks require actual execution on the recorded revision. An idealized bridge image is composition guidance only; it is not an in-game screenshot. Native scripted keyboard/pointer/joypad buttons do not certify human controller/analog feel, B01 timing/poise, balance, sustained performance or full civilization/off-screen pursuit. Missing animation remains explicitly labelled directional idle fallback.
