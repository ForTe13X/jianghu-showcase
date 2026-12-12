# B01 live-source admission candidate

`WorldSparringSourceAdmission.plan_start(world_state, legacy_libs, item_defs)` is a detached producer for the Qinghe voluntary duel. It returns `{ok, candidate_only, world_entry_allowed, request, diagnostic}`. The result and every nested request value are read-only. Both flags remain `candidate_only=true` and `world_entry_allowed=false`, including on success. No caller in `Main` uses this producer to start or resume a battle yet.

## Source and projection

The producer independently loads `encounter.qinghe.duel_rival` and calls `SkeletonWorldEncounter.assemble` with the current player, inventory, and item definitions. It never imports `Main`. It requires a valid, able Qinghe world state with no pending battle and selects the baseline or control B01 scenario from the persisted, unlocked `player.loadout_id`. Other builds fail closed.

It verifies the assembled source against `WorldSparringMapper.inspect_duel`, the authored alley geometry, and the closed `rt_b01_qinghe_source_stage_v1` content hash. The mapper's two experiment-only skill/deck reasons are admissible only after the producer compares the staged skills and cards with every selected source slot. Any other mapping reason rejects the request. The source encounter hash, participant hashes, mapping version, geometry projection, base scenario hash, actor identities, decks, target roles, board, and ruleset capabilities are pinned in the setup snapshot.

The dynamic scenario starts from a duplicate of the pinned stage scenario. Current player HP and Qi, assembled equipment stat effects, mapped hit effect, passive, actor speed and evasion, and per-legacy-turn Qi regeneration are projected from the live source once. The rival is checked against its assembled source as well. A current resource above the staged ruleset cap, an unsupported equipment stat or status, source skill drift, or a mismatched actor/deck/board refuses admission. Runtime schema validation is the final gate. The v1 stage hash is intentionally fixed; a content change requires an explicit admission update and new evidence.

The request has the exact twelve keys expected by `Main`'s RT attempt interface. `source_world_hash` is the pre-allocation freshness check in the request; it is deliberately absent from `setup_snapshot`, which must be comparable after the RT attempt sequence and RNG cursor advance. This method neither allocates a seed, commits state, writes a save, nor starts simulation. `WorldSparringPendingBridge.build_opening_checkpoint` accepts its baseline and wounded/equipped requests in detached tests.

## Held boundary

The admitted stage is still candidate tuning. World Start, cold Resume, and settlement remain held. In particular, the staged `defeat` objective and voluntary surrender/retreat terminal policy still need one consistent live result contract before production entry. The source admission result cannot authorize that route by itself.

## Verification

Godot 4.6.2 was run in an isolated copy at `E:\Jianghu\validation\b01_source_admission_20261011\project\godot`, with app data and temporary files also on E:. Direct source/test script compilation passed. Focused GUT passed 5/5 tests (74 assertions), covering baseline and control selection, wounded Qi/HP with Beiming equipment, source drift, unsupported armor stat/status, cap rejection, ineligible state, request immutability, and no world mutation. Adjacent suites passed: world mapper 30/30 (1040 assertions), B01 stage content 4/4 (71), and pending bridge 2/2 (26). These are detached checks, not live world-entry or human gameplay evidence.
