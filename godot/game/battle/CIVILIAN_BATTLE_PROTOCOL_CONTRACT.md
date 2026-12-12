# Civilian battle persisted protocol

`JianghuCivilianBattleProtocol` is a pure structural consumer with no GameState/source-producer import, SceneTree, RNG, disk or canonical writer. It does not authorize a source, replay event, crime, return placement or settlement.

## Public API

- `active_keys() -> Array`: exact common RT active keyset plus the five civilian extras below.
- `frozen_cost_policy() -> Dictionary`: detached eight-field policy, `qinghe_civilian_assault_v1`; preserve HP/Qi, existing `collapse_bruise_v1`, no loot/death/surrender, assault handled at the accepted offensive start.
- `active_diagnostic(value,next_attempt_seq,current_owned_revision_hash) -> String`: closed active5 structural validation. Empty diagnostic means shape only.
- `first_assault_diagnostic(value,active) -> String`: empty commit or closed proof1. The active-like dictionary supplies the immutable origin and current owned revision pins.
- `last_checkpoint_diagnostic(value,checkpoint_payload,first_assault={}) -> String`: empty opening record or closed checkpoint commit1.
- `checkpoint_payload_hash(payload) -> String`: SHA256 of exact UTF8 payload bytes. Segment/first-assault hashes instead use `StateHash.of` of their complete canonical dictionary, including `{}` before offense.
- `receipt_diagnostic(value,battle_id,next_attempt_seq) -> String`: closed receipt4/payload1 shape, payload StateHash, capped resources, count/record rules and return bookmark. GameState separately checks its existing collapse arithmetic.
- `return_context_diagnostic(value,allow_escape=false) -> String`: closed canonical bookmark shape; escape receipts may opt into the street bookmark below. The caller must validate actual scene/cell/passability and restore placement.

All return data is detached. Inputs are not mutated. Canonical data checks refuse unsupported values, nonstring dictionary keys and cyclic/excessively deep containers before recursive hashing. Checkpoint payloads use the existing bounded `rtcp1:` shape; this module does not decode or replay them.

## Active5

Identity: source `civilian_a_he_tea_source_v1`, encounter `encounter.qinghe.a_he_teahouse_assault`, context `civilian_assault`, battle `rt.battle.civilian_a_he_tea_%06d`, participants `{player:player,a_he:npc.qinghe.a_he}`, mapping1, ruleset `rt.ruleset.civilian_a_he_tea_v1` version1, scenario `rt.scenario.civilian_a_he_tea_v1`, content directory `res://labs/combat_rt_lab/data/civilian_a_he_tea_v1`.

All existing common RT active fields remain. Exactly five additional fields are admitted: `source_admission_id`, immutable `source_origin_world_revision_hash`, `origin_law_baseline:{wanted_before,tile_id,tile_state_before}`, `first_assault_commit` and `last_checkpoint_commit`. `world_revision_hash` is the current owned revision for this variant only. Old variants retain their own exact meanings/validators.

Before offense, first commit is `{}` and owned/origin revisions are equal. After offense, proof1 is exactly `{schema_version:1,crime_event,witness_rule,witness_npc_ids,accepted_attack_proof,world_revision_before,world_revision_after}`. Crime event is the exact `ClCrimeEvent.to_dict()` shape for `crime.assault`, witnessed true. Witness rule is `targeted_action_alert_v1`, with exactly the admitted actual target `npc.qinghe.a_he`; no third-party witness, LOS or officer arrival is claimed. Accepted proof has exactly `base_checkpoint_payload,proposed_checkpoint_payload,replay_segment,segment_hash,step_index,event_index,event`. The selected event must be the structurally recorded offensive `action_started` from player to A-He. The host must independently replay the same complete segment, establish the earliest accepted offense, derive the public law transaction and save it atomically with its checkpoint.

Last checkpoint commit is `{}` at checkpoint_seq0; later it is exact `{schema_version:1,base_checkpoint_hash,proposed_checkpoint_hash,segment_hash,verified_state_hash,first_assault_hash}`. Its proposed payload and complete first-commit hashes must match the current record. This shape does not prove host lineage or grant a retry acknowledgment.

## Receipt4 / payload1

Outer fields remain exactly `schema_version,battle_id,attempt_seq,outcome_hash,settlement_policy_version,receipt_payload`. `outcome_hash` is the StateHash of this civilian payload, and policy is `qinghe_civilian_assault_v1`.

Payload fields are exactly `schema_version,context_kind,source_admission_id,participant_map,result,combat_tick,combat_tick_limit,checkpoint_state_hash,source_pins,player,resident,first_assault_commit,battles_fought_before,battles_fought_after,record_before,record_after,npc_persistence,return_context`. Source pins are exactly `world_revision_hash,source_origin_world_revision_hash,setup_hash,content_hash,mapping_version,ruleset_id,ruleset_version,scenario_id,seed`.

Player fields are exactly `hp_before,hp_after,hp_max_before,hp_max_after,qi_before,qi_after,qi_max,downed_tick`. Actual terminal healing is allowed within frozen caps. Player downing uses the owning GameState's existing collapse formula; this protocol adds no arithmetic copy. Resident fields are exactly `id,character_id,hp,hp_max,qi,qi_max,downed_tick`; downing is battle-local, with `npc_persistence:"battle_local_nonlethal"`, no persistent NPC injury/death or loot. Record before/after must remain equal. Battle count increases once iff first assault exists. Legacy seed/world time remain the transaction caller's unchanged-state responsibility.

Results are `player_win,defeat,draw,timeout,escape,withdrawal`. Withdrawal is before offense only and permits combat_tick0; other results require positive tick. Outcome/replay/terminal/escape legality is independently checked by the transaction owner.

## Canonical return bookmark

Exactly `{schema_version:1,screen:"town",tile_id:"tile.qinghe.town",site_id:"qinghe.east_teahouse",floor_id:"floor_1",player_position_milli:[int,int],transition:"none"|"door_in",facing_row:0..3}`. Scale1000 is implicit; no scale/camera/Vector2 extras. Structural bounds cover the actual Town2560×1792; source and Town callers enforce the selected plane, passability, cell and restoration. Live camera remains local; cold camera is derived by its presentation owner.

Active5 always retains this teahouse entry bookmark. Receipt4 additionally admits `site_id:"street",floor_id:"exterior",transition:"door_out"` for `result:"escape"` only; other results require the teahouse plane. This shape grants no exit authority. The transaction derives escape placement from the independently rebuilt source's reciprocal door link and validates terminal placement before Main restores it.

Envelope15 introduces the new union without altering root GameState4 or old D01/spar hashes. Genuine native save14 fixtures plus the dedicated identity/rejection migration cover compatibility. Structural fixture tests are explicitly not source/replay/CAS/native admission evidence; executed qualification belongs in game/STATUS.md.
