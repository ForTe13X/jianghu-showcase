# Persistent Qinghe civilian source V5

Implementation contract for the explicit Town6/Life4 path. [ADR-0048](../../../docs/adr/0048-real-lu-qing-assignment-and-terminal-resources.md), [slice design](../../../docs/design/RT_LU_QING_WORLD_COMPANION.md) and [World contract](../../labs/skeleton_lab/CONTRACT.md) define the owning boundaries. This document records implemented interfaces. Executed qualification and its exact source, scope and limitations are recorded in [game STATUS](../STATUS.md); this contract does not confer native interaction or human acceptance.

## Identity and compatibility

| Pin | Value |
| --- | --- |
| Source | `local_civilian_source_v5` |
| Rules / scenario | `rt.ruleset.local_civilian_v5` / `rt.scenario.local_civilian_v5` |
| Encounter / context | `encounter.qinghe.local_civilian_persistent_v1` / `local_civilian_persistent` |
| Content directory | `res://labs/combat_rt_lab/data/local_civilian_v2` |
| Mapping / ruleset version | `1` / `1` |
| Active / receipt | `12` / `11` |
| Battle / settlement policy | `rt.battle.local_civilian_v5_%06d` / `qinghe_local_civilian_persistent_v1` |

Save21 permits the optional owned companion child and Town6/Life4; loading an old save never adopts them. Existing SourceV1–4, active6–9 and receipt5–8 retain their saved identities and recovery paths. Their fresh old-source entry refuses an adopted Lu rather than reinitializing him at96HP. Other historical residents keep their old entry behavior. Explicit V1/V2 `materialize_persistent_participant(world,geometry,binding,anchor_target_id="")` returns source definitions for the new owner; it does not start an old-tuple battle or write resources. V5 uses this public adapter, not a patched World clone or another module's private method.

## Public producer and transaction APIs

`JianghuLocalCivilianSourceV5` exposes:

- `project_source(world,town_geometry,admission,mode="local")` and `project_pursuit(world,geometry,contact)`; success returns `{ok,setup_snapshot,setup_hash,content,diagnostic}`. Failure returns empty source outputs and a diagnostic.
- `content_for_setup(world,geometry,binding,frozen)` independently rebuilds and compares the complete frozen setup. A self-consistent supplied hash cannot authorize edited resources, identity, geometry or occupation.
- `build_opening(world,geometry,binding,frozen,battle_id,seed)` requires the existing host-allocated bounded seed, constructs through the public Factory and verifies checkpoint round trip. Success returns `{ok,state,checkpoint_payload,setup_hash,diagnostic}`.
- `scene_binding_for_contact(contact)` translates the authenticated public contact bookmark; `officer_on_duty(life_row,minute)` checks the authored work/patrol schedule and actual commitment.

`JianghuLocalCivilianPersistentTransaction` exposes `begin(...,bookmark,mode="local")`, `begin_response`, `begin_pursuit`, `prepare`, `checkpoint(world,geometry,payload,segment)`, `settle(world,geometry,withdrawal=false)`, `lookup_receipt(world,battle_id,sequence,outcome_hash)`, `local_terminal_export` and `terminal_drain_diagnostic`. Mutating plans return a detached complete `candidate_state` and `pre_state_hash`; Main alone performs save CAS and adopts the result. `prepare` returns the independently restored origin, materialized content and checkpoint state. A matching checkpoint or receipt retry returns the existing durable result without another crime, seed allocation or resource charge.

New starts allocate exactly one attempt and one value from the existing named `battle` stream. Source queries, source restoration, checkpoint verification and receipt lookup do not allocate another World seed. Checkpoints retain the whole companion child preimage. Origin restoration reverses only the owned assault-law transitions, not companion resources or Town facts.

## Actual modes

| Mode | Admission and roster | Executable behavior |
| --- | --- | --- |
| `local` | Current saved Town player plane/cell and a real available target. `player`, `resident`, then other available in-window residents sorted by canonical ID as `resident_00...`. | Rules19/scenario20 `neutral_retaliation_v1`; each NPC remains neutral until an actual offensive start or collateral hit authorizes retaliation. No police arrival or capture is inferred from a profession. |
| `response` | Outdoor distinct victim, actual Lin Wan reporter and actual available on-duty Lu, no unfinished response job. Exactly `player,resident,reporter,officer`; an additional available body refuses this bounded response admission. | Existing `physical_report_v1`: real witness sight, messenger movement, stationary reporting, officer approach and engagement. A failed response admission can use the independently valid local mode; it does not lock all Town conflict. |
| `pursuit` | Exact independently rederived eligible `World.civil_pursuit_contact`. `player`, actual Lu as `officer`, then sorted actual neutral bystanders in the same source window. | Existing neutral-retaliation policy with initially hostile Lu and six-cell cardinal source/occupancy sight memory. No unseen terminal player pose replaces last-known memory. |

All modes require a valid Town6/Life4, matching actual Lu civilian/profession catalog hashes and actual owned rich hero build. The binding must match the saved current player plane/cell. A ready physical interception cannot be double-claimed as a local start. The real32×24 maximum H0 source window, source starts, reciprocal/local exits and actual profession decks are materialized and reparsed; no new kernel, stat tuning or RNG stream is introduced. Unsupported selected skills/conditions remain explicit source refusals, including the retained Town mapping limit for selected authored lightness; an owned skill is never silently dropped.

## Frozen facts and closed persisted records

The setup retains the V2 source provenance/build/geometry fields and adds `civilian_mode`, whole `companion_before`, `source_geometry`, `reserved_bodies`, `source_participants` and `pursuit_contact`. `scenario` contains the actual initialized resources; authored `npc_source`/combat-profile baseline data remains provenance, not permission to overwrite owned Lu HP. `setup_hash` covers the whole emitted snapshot; content hash covers the serialized executable definitions and their source inputs. Setup acceptance additionally requires independent full producer equality, not shape/hash checks alone.

Critical nested records are closed:

- Scene binding: `{schema_version:2,target_id,site_id,floor_id,player_source_cell:[x,y]}`.
- Participant row: `{id,life,npc_source,npc_loadout,combat_profile,source_setup_hash}`. Actor IDs map uniquely to the eight supported real residents; no generic C02 person becomes a World identity.
- Reserved body: `{id,life,source_cell,cell,presence:"recovering"}`. It is the actual present Lu row translated into the source window, outside the combat participant map.
- Companion child: `{schema_version:1,next_assignment_seq,lu_qing}`; its Lu row is `{character_id,source_profile_hash,profession_hash,hp,hp_max,qi,qi_max,phase,assignment_id,last_battle_id}`. Current authored caps are96HP/0Qi. World and the companion helper own its validation and phase/presence cross-binding.

`Protocol.active_keys()` is the exact active12 key set:

```text
schema_version,battle_id,attempt_seq,seed,context_kind,encounter_id,
participant_map,player_actor_id,world_revision_hash,mapping_version,setup_hash,
ruleset_id,ruleset_version,content_hash,content_directory,scenario_id,
setup_snapshot,checkpoint_payload,checkpoint_seq,return_context,frozen_cost_policy,
source_admission_id,source_origin_world_revision_hash,origin_law_baseline,
first_assault_commit,additional_assault_commits,last_checkpoint_commit
```

The origin baseline is exactly `{wanted_before,tile_id,tile_state_before}`. Per-victim commits retain exact crime event, affected actor, source witness identity, ordered World hashes and the accepted replay step/event proof. Each newly recorded victim must be checkpointed in that immediate final submitted step before simulation continues. Verification independently replays the segment, original trigger and ordered public crime-ledger/reducer consequences; matching victim names alone are insufficient.

Receipt11 is exactly `{schema_version,battle_id,attempt_seq,outcome_hash,settlement_policy_version,receipt_payload}`. `RECEIPT_PAYLOAD_KEYS` is the exact payload key set:

```text
schema_version,context_kind,source_admission_id,participant_map,result,
combat_tick,combat_tick_limit,checkpoint_state_hash,source_pins,player,residents,
first_assault_commit,additional_assault_commits,battles_fought_before,
battles_fought_after,record_before,record_after,npc_persistence,return_context,
scene_binding,return_evidence,response_settlement,law_resolution,civilian_mode,
companions_before,companions_after,lu_resource_transition
```

`source_pins` is `{world_revision_hash,source_origin_world_revision_hash,setup_hash,content_hash,mapping_version,ruleset_id,ruleset_version,scenario_id,seed}`. The player resource row is `{hp_before,hp_after,hp_max_before,hp_max_after,qi_before,qi_after,qi_max,downed_tick,terminal_hp}`; each keyed resident endpoint is `{id,character_id,hp,hp_max,qi,qi_max,downed_tick}`. Return evidence is `{schema_version:1,origin_bookmark,terminal_source_cell,authorized_exit}`. The closed Town bookmark retains schema1/screen/tile/plane/fixed-point position/transition/facing; an escape destination must be the actual source-admitted exit, not the opening position.

## World terminal and recovery boundary

After independently replaying the saved checkpoint, Tx calls only public World plans:

- Local `plan_civilian_local_terminal(state,geometry,dto)` consumes exactly `{schema_version:1,battle_id,setup_hash,actor_map,actor_poses,player_pose}`. NPC pose keys are precisely the non-player actor keys. Life `rebase_local` installs actual present endpoints together, rejects body/player overlap and rebuilds legal routine continuation without creating or deleting a response job.
- Response `plan_civil_response_terminal` retains the existing closed physical-report export; pursuit `plan_civil_pursuit_terminal` retains the closed original-job/memory export. Both additionally admit only active12 with their corresponding explicit mode.
- When Lu is actually a combat participant, `plan_lu_qing_local_terminal_resources(state,geometry,dto,town_after)` consumes exactly `{schema_version:1,battle_id,setup_hash,checkpoint_state_hash,lu_actor_id,hp,hp_max,qi,qi_max,downed_tick}`. It returns companion and Town before/after transitions, events and `resource_transition_kind`, never an intermediate invalid pending World. Tx composes them with hero costs, law, receipt and clear-active in one reducer image.

Lu's exact terminal HP/Qi replaces the entry resources only at settlement. Positive HP leaves him `ready`; HP0 stays0 and creates a real `recovering` Life hold with child `rest_required`. If an initial unassigned Lu is first downed in Town, World allocates the next recovery-only handle/sequence; it records no invitation or departure. An existing handle is retained. The receipt distinguishes `none` (Lu absent), `town_resource_consumption` and `town_recovery_episode`, and checks the exact endpoint/handle arithmetic. No fallback to96, free revival or replay reward is authorized. Only Lu has this new persistent NPC resource row; other residents retain their existing authored-resource/nonlethal semantics, not a general persistent injury simulation. Paid5coin/480minute/+30HP recovery belongs to the separate World service.

Away Lu contributes no body or combatant. Recovering Lu is not initialized as a fake HP1 enemy: the source pins his actual body and blocks that exact derived collision cell. It must not overlap a player/participant start. The original source terrain is retained separately, so occupancy is not described as a new masonry wall. The view draws this reserved body with a small recovery/static-fallback label, no HP allocation or target ID; combat picking and damage target only real participants.

Life4 may keep an unfinished Job1/2 whose officer is explicitly recovering. Its closed fields, original crime and phase are retained. A real messenger can still reach the stable body and report through accepted source edges/time. Approaching/search/sight/contact officer progress is paused; held officer route progress does not advance. Paid release resumes the original work. An away officer remains invalid for an unfinished job, and invitation still refuses unfinished work. No delivery, completion or dismissal is fabricated to make recovery valid.

## Settlement and evidence limits

Pre-offense local/response withdrawal is allowed; pursuit withdrawal is refused. After an offense, ordinary nonterminal exit checkpoints the pending attempt and opens Menu. Terminal settlement requires released projectiles, pending terminal state, movement reservations and ordinary/lightness movement to drain, with nonescaped bodies on real source ground. It does **not** promise every ordinary attack recovery has finished. The existing hero collapse policy remains; only an actual response/pursuit capture uses the existing Law consequence and capture HP floor. Local/response adds a fought count only after an offense; pursuit adds one for the existing interception. Farm record and inventory are unchanged, and no new loot is granted.

The focused Source/Tx tests use actual parsers, public World planners and real Step/replay; low-HP/locality arrangements are explicitly unit fixtures. The Life suite checks source-valid report delivery and incapacitated-officer pause/resume. At this contract's creation those V5 engine tests and native flows have not run. Static review, hashes, synthetic commands, native pixels, real controller use, human timing/balance, listening and finished-art acceptance are separate claims. No new image or animation asset is introduced; the owner-accepted labelled idle-frame fallback remains explicit.
