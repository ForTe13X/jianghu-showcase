# ADR-0032: opt-in authored lightness traversal

Status: Implemented and verified in detached M3, 2026-10-13. Human-feel and world-integration acceptance remain open.

## Why

The owner's indoor encounter request and mobility GDD call for a useful additional route with a resource and action commitment, within controller-first realtime ACT. M1 walking costs and M2 stairs remain independently usable. The [whole-screen concept](E:/Jianghu/design_review/indoor_traversal_20261013/README.md) establishes the historical Jianghu presentation before implementation; it is not a source of collision geometry or runtime assets.

## Bounded content

The separate `escort_traversal_v1` bundle retains the 14×10 M2 hall, both double-width ordinary stairs and the H1 gallery. Only `[9,5]` changes from solid partition to an explicitly nonstanding, non-solid drain. One directed authored link, `escort_drain_east_v1`, connects `[8,5,H0]` to `[11,5,H1]`. There is no inferred reverse jump or generic traversal of every obstacle.

The candidate 追风纵 costs Qi 8 and one head prepared card on acceptance. Its unscaled phases are startup 12, flight 18 and recovery 12 ticks at 60 Hz; arc height is 192 subunits and explicit roof clearance is 768. These are provisional geometry/timing values, not balance or human-feel acceptance. Ordinary movement speed changes neither this duration nor its route permissions.

## Ownership and phases

Commands use the existing prepared-card entry point with an authored link ID. The validator checks head card, capability, source, destination occupancy/reservation, resource, state and full swept body clearance before the reducer commits any cost. Invalid requests cost nothing. Startup interruption releases the reservation and retains spent Qi/card cost.

Startup occupies the source and reserves the destination. P1 takeoff releases source occupancy; flight has no ground occupancy but retains a vulnerable logical body. P1 landing atomically converts the reservation into destination occupancy. Recovery forbids move, attack, guard and another prepared action. Existing control expiry ticks run in parallel with the commitment, without restarting at landing. Ordinary M1/M2 walking still commits occupancy at completion; the GDD's separate midpoint proposal is not included.

The pure pose uses integer XY units of 128 per tile, a horizontal half extent of 48, foot-to-body offsets 8 through 112, and a muzzle offset of 96. A full-tile half extent of 64 was rejected during swept-clearance review because it touches the wall flanking the one-cell drain. Closed obstruction bounds and wall-winning ties are retained. Every accepted trajectory must pass the actual swept query; a picture or sampled centre alone cannot prove clearance.

Only the reducer writes the ledger. A dedicated spatial boundary tick prevents the returned next combat tick from advancing the displayed airborne body ahead of the last processed hit boundary. Draft and ordinary pause freeze it with the rest of the state. Rendering projects the same pose, separate shadow and reserved landing; it does not decide arrival.

## Damage, control and terminal safety

Airborne bodies participate in shared melee and projectile geometry. Ground short attacks may miss through vertical separation; there is no jump-state immunity. New attack/guard/movement starts are prohibited in flight. Ordinary hits damage immediately while the locked trajectory continues. Root, stun and poise-break use the existing control budget and absolute expiry, preserving the flight and recovery ledger. Remaining hard control can postpone freedom; root retains the existing distinction between movement and basic attack after recovery.

Airborne HP zero marks immediate incapacity, suppresses input, regeneration and further hits, and finishes the short committed flight. Downing occurs after landing with reservation ownership resolved. The first provisional terminal result is pinned and held until committed flights land; no new actions, drafts or reinforcements start during this drain. Already released projectiles continue and may change HP/downing, but do not revise that first result, matching the existing terminal projectile contract. `battle_finished` and session return wait for the flight commitment. A missing/corrupt reservation is a recoverable session failure, never a teleport, refund or settlement. Surrender is rejected while a lightness commitment is busy in this first detached implementation.

Card/in-flight ownership and actor action-window completion occur once, including cancellation and remaining hard control. No animation callback, replay renderer or visual effect completes an action or grants rewards.

## Explicit compatibility

Ruleset schema 11 opts in with `lightness_policy=authored_link_v1` alongside `terrain_stairs_v1`; scenario 14 adds authored links, explicit void cells and unit capability tags. Skill 7 declares the lightness profile and fixed phases. Command schema 2 adds a mutually exclusive link target to prepared-card play. Prior schemas retain their meanings.

M3 uses actor-aware fixed-point aim/contact and explicitly tagged `height_line_fp_v1` projectile records. Aim pins the observed current body, not a predicted landing or future input. Released cardinal shots do not retarget. M3 shots check each simulation boundary against relative moving airborne bodies; earlier M2 projectile cadence and record interpretation remain unchanged.

Checkpoint envelope/state and RNG serialization remain at their existing versions. New content identities, strict typed fields and content-pinned full-state validation define the opt-in meaning. There is no new random stream, global RNG, silent live reseed or world/save adapter.

## Required evidence and limits

Require strict loader rejection, full swept clearance, shared preview/start, same-tick destination arbitration, exact cost and phase boundaries, startup cancellation, air damage/control/incapacity, terminal drain, reservation corruption refusal, checkpoint/replay continuity, old-format compatibility and native 640/1280 UI evidence. Compare the same walk route at normal and faster walking rate with the one committed jump; distinguish accepted durations from input delay, pause, video time and wall-clock performance.

The three measurement fixtures share the same learned capability and deck, isolating walking-rate/action choices. They are not three distinct build tests. Sustained ranged AI roles, route-value balance, physical-controller feel, world entry/settlement, D01 source replacement, overlapping floors and dynamic bridges remain outside this change. B01 Start/Resume remains held for its human playtest.

Executed evidence: final full GUT **3,564/3,564, 130,355 assertions**; final focused traversal11/446, combat11/646, UI6/335; launcher74/74. Native640×360/1280×720 captures retain four independently replayed, byte-identical-across-resolution traces,100/68 walking ticks and one12/18/12 jump/Qi8. The uncut160.583-second native walkthrough adds16 measured Mandarin EdgeTTS/subtitle cues; full video/audio decode passed. [Validation](E:/Jianghu/validation/indoor_traversal_20261013/README.md) and [native evidence](E:/Jianghu/evidence/indoor_traversal_20261013/README.md) distinguish synthetic input, visual review and human acceptance.
