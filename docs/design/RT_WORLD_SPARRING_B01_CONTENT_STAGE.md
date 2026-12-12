# B01 Qinghe source duel — closed content stage v1

This versioned `RtContentLoader` bundle stages the owner-selected B01 1v1
candidate in the RT data root:
`godot/labs/combat_rt_lab/data/rt_b01_qinghe_source_stage_v1/`. It is loadable
and checkpointable, but **does not authorize a world Start, Resume or
settlement**. The live Qinghe preflight continues to show its experiment-only
mapping blockers. The separate experiment bundle and the legacy narrow-alley
arena are unchanged.

| Staged item | Source identity | Deliberate limit |
|---|---|---|
| Baseline Chen Yu | `npc.qinghe.chen_yu` | Four exact source skills, two instances each, eight cards. |
| Control Chen Yu | `npc.qinghe.chen_yu.control` | Four exact source skills, two instances each, eight cards. |
| Qinghe rival | `npc.qinghe.rival` | Two exact source skills, two instances each, four cards. |
| Arena | `topology.arena.narrow_alley_rt_v2` | Three open stand/alley portals; passable north and south stand cells cost 2; west exit remains a cell, while the staged `defeat` objective does not enable retreat. |

The six `rt.skill.world_candidate_*` definitions preserve the source-checked
profiles from `rt_world_sparring_skill_candidates_v1.json`, including their
`（试招）` display labels. The deck card instances and per-card target policies
preserve the source-checked baseline, control and rival rows from
`rt_world_sparring_deck_candidates_v1.json`. New stage IDs and a new byte-level
bundle hash keep this content distinct from the earlier experiment. Both
scenarios use `world_rival` as the enemy actor ID to match the source mapper
and pending checkpoint bridge. They use the source pair's new-game
full-resource values:
Chen Yu 120 HP/60 Qi and rival 135 HP/50 Qi. They are **content templates**;
a future world setup must replace current HP/Qi and apply equipment exactly
once from the live `EncounterSetup` before committing a battle.

This stage retains the selected fixed-median damage conversion, actor action
window cooldowns, per-skill deterministic hit rolls, 30 RT ticks per legacy
turn for Qi regeneration, chill as a future-action delay, source-speed action
cycle scaling, RT cell range, two card copies per unique source skill, and
40/35 poise. Startup/active/recovery, counter windows and poise damage remain
**playtest tunings**, not source stats or accepted encounter balance. The
source-checked adjacent-all and card target selectors are 1v1 candidates;
legacy zone-hop ranking and RT cell ranking differ. No other world build,
Jin'gang encounter, group fight or reward is included here.

`test_rt_b01_source_stage_content.gd` loads all four closed files, begins both
scenarios, restores their checkpoints against their own content hash, compares
skills/cards/stats/passives/Qi cadence to the live source mapper, compares the
board to the authored geometry projection, verifies the pending bridge accepts
the canonical actor pair, and rejects a changed legacy skill profile. This
verifies the staged source chain and loader compatibility. It is not a
gameplay, save transaction, recovery, input or balance test.

Before world entry, a code-owned producer must reassemble the live source
duel; pin the selected build, authored geometry, content and dynamic scenario;
and recheck the world at Start. Main must then save the pending attempt before
mounting the RT scene. Cold Resume needs an independently recomputed approved
source descriptor; the saved active record cannot approve itself. Existing
checkpoint replay and exactly-once settlement code still needs a real B01
route test, including stale saves, failures and cold recovery. The native
movement-cost cue has separate two-viewport evidence; ordinary player input
still needs review, and the cue does not approve the world route.
