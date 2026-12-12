# ADR-0034 — Opt-in midpoint commit for ordinary walking

Status: Implemented opt-in candidate; final engine regression and retained M4 replay compatibility passed. Native comparison and human/controller feel verification pending.

## Why

The indoor M4 sprite interpolates across a step while its canonical cell and grounded hit body stay at the source until completion. The owner's mobility GDD §06 proposes a discrete midpoint cell commit, truthful occupancy/reservation cues and a separate compatibility review. This follow-up addresses controller realtime ACT in the existing room. It does not complete GDD M5, which is the mixed 2v3/companion/netter slice, or the original world's settlement/farm objective.

## Decision

Ruleset schema12 requires movement_commit_policy with closed values end_step and midpoint_v1. Earlier schemas reject that field and retain their exact serialized shape and end-step behavior. New rules/content identities pin the candidate; no global policy version, RNG stream or checkpoint envelope is changed.

For midpoint_v1, start locks commit_tick=start+ceil(duration/2) and the existing finish tick. The actor owns the source and reserves the destination before commit. P1 atomically releases source, occupies destination, consumes its reservation and sets move_committed before that boundary's command/hit processing. The actor remains moving until finish, then clears its new commit fields. No second step starts during that commitment. Existing ordinary-walk attack permissions and stable contention/no-swap rules remain intact.

Accepted root or hard interruption before commit cancels at the source and releases the destination; after commit it retains the destination. New-policy root cancels immediately in hit resolution, preventing a later P1 transfer. Downing and first terminal selection cancel remaining ordinary movement at the currently committed cell, including terminal paths with pending flight or released projectiles. Surrender retains its existing preemption before P1: a surrender requested at the upcoming commit boundary retains the last processed cell. Lightness's existing paid trajectory and terminal drain remain authoritative. Objective escape still requires the segment to finish.

Only midpoint actors carry move_commit_tick:int and move_committed:bool. Factory and reinforcements initialize them to0/false; completion/cancellation reset them. New-policy semantic validation uses the last processed spatial_tick, including frozen drafts. Content-backed checkpoint restore pins the policy, board and base move timing to the loaded definition, rejecting inconsistent clocks, cell/occupancy/reservation combinations and incompatible field injection, including new metadata in loaded old-schema content. A self-hash is not proof of history: a coherent locked duration is not recalculated from the current movement rate, which may change mid-step. Recomputed command replay verifies that history. Earlier checkpoints keep their interpretation.

Observation schema14 exposes public movement boundaries for midpoint actors, without enemy cards, future input or RNG. The grounded body follows the canonical cell; ordinary walking does not gain continuous swept-body physics. Presentation keeps character interpolation/soft shadow separate from a solid authoritative cell and a hollow actual destination reservation. It uses processed boundary time, and cancelled animation converges to the retained cell. Windup/shot cues retain actual wall/body intersections and use a distinct dark-backed vermilion/ivory style.

## Consumer and evidence

Independent escort_midpoint_v1 and escort_midpoint_end_step_v1 bundles each contain one pinned ruleset and reuse M4 geometry, stats, deck order, techniques, roles and production art. End-step and midpoint timing scenes have the same explicitly authored comparison starts; the full midpoint encounter keeps M4's starts. The whole-screen [concept](E:/Jianghu/design_review/indoor_midpoint_20261013/README.md) is reference only. No concept pixels become runtime assets and no world sink or reward is added. Original M0–M4 scenes remain regression baselines.

Required checks include even/odd duration boundaries, exact-commit hit/height, root/hard control on both sides, reservation contention/following/no-swap, locked timing, pause/mode switching, restore and recomputed replay, malformed self-hashed states, terminal/projectile drain and reinforcement initialization. Full runtime regression is required before promotion. Native640/1280 capture must show authoritative markers at commit−1/commit/commit+1 and actual projectile exposure under hold/early/window/late input, separating geometric contact from accuracy and shield damage. Complete encounter footage needs subtitles and narration.

Human/controller feel and route benefits remain open even when deterministic checks pass. B01 production Start/Resume stays held for the owner's human playtest; that hold does not block independent ordinary-encounter adapter work. After this bounded movement follow-up, return to ordinary encounter admission/settlement and GDD mixed combat rather than adding detached maps.
