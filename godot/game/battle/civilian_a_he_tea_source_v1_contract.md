# A-He tea source V1

`CivilianAHeTeaSourceV1.project_source(origin_world, town_geometry, scene_binding)`
returns `{ok, setup_snapshot, setup_hash, content, diagnostic}` on success;
failure has `ok=false`, empty snapshot/content and a diagnostic.
`content_for_setup(..., frozen_setup)` independently rebuilds and compares the
whole plain snapshot. `build_opening(..., frozen_setup, battle_id, seed)` returns
`state`, `checkpoint_payload`, `setup_hash`, after factory/checkpoint round-trip.
It allocates no seed. The host supplies an independently verified origin world;
these read-only producers neither authorize admission nor reconstruct law.

Binding has exactly schema_version1, target_id `npc.qinghe.a_he`, site_id
`qinghe.east_teahouse`, floor_id `floor_1`, and player_source_cell of two integers.
The player cell is a parent-supplied fact; its pixels/facing/return authenticity
remain host responsibilities. The resident cell comes from actual canonical
life after whole-source validation, including cooking or meal arrivals. There
is no legacy-anchor requirement, fixture relocation or fallback world actor.

The complete15×15 tea source retains80 real blocked cells and145 walkable cells.
The geometry helper remains unchanged. This source alone authorizes one `E` at
local[7,14], after validating the actual reciprocal door_out[53,18]→street[53,19].
The scenario uses `defeat_or_escape`, explicit schema18 `escape_actor_id=player`,
and the existing90-tick escape hold. The loaded scenario binds this role in
checkpoints; historical scenarios retain the `hero` default with no new field.
Door
metadata does not authorize any other exit. No surrender is added. Flat H0,
fixed20-tick walking, no invented cover/cost/heights and no lightness apply.

Own bundle/source/ruleset/scenario/deck IDs are civilian-specific. Four ordinary
techniques retain the accepted source-derived realtime timing/damage profiles
under civilian IDs; public `rt.skill.huqishi` retains its catalog identity.
Actual InventoryV2/current martial selection goes through `JianghuBuildResolver`;
owned occurrences/order, equipment, main/sub laws, meridians, reactions and
support modifiers are preserved. Unknown effects/options fail closed. Current
HP/Qi and caps come from the actual player. Supported beishui uses the public
source-attack projection. Source attack/defense divide by5; action timing uses
the public positive cumulative source-speed policy at reference14. Legacy-turn
effects use30 ticks. Provisional hero/NPC poise40/25 are RT tuning, not world stats.

NPC stats72HP/0Qi/7attack/4defense/10speed/4evasion and regen0 come from the real
A-He legacy character source, with empty skill slots/passive/lightness. Its
legacy zone/cells are not used. The explicitly authored RT self-defense card is
basic-equivalent:0Qi, damage1, poise0, raw phases10/3/15, adjacent range1, physical
neutral, no effects/counter/cooldown. It grants no learned source skill.

Ruleset16/scenario18 explicitly opt into player-offensive-start retaliation.
The NPC remains policy-idle and cannot start foreground attacks until the kernel
accepts a targeted player basic/attack-card start. A miss still counts as a start;
guard/move/support/draft/rejected commands do not. The serialized first-start
marker is a hostility/save-barrier signal only. Crime/victim alert derives from
the host's independently replay-verified accepted event. Other residents are not
combatants; injury persistence, third-party sight/guards and balance/human feel
are outside this producer.

The plain setup pins relevant source/life/geometry/build/catalog facts and the
materialized definitions, not whole-world or RNG-cursor hashes. Host battle seed
allocation therefore leaves source setup equal. No Main/GameState/session/save
writer, D01/private helper or fixture dependency is introduced.
