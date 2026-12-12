# Indoor M4: gatekeeper and gallery archer

Independent four-JSON bundle escort_roles_v1/, consumed by [the M4 scene](../../demo/rt_escort_roles_detached.tscn) and optional indoor launcher wrapper. [ADR-0033](../../../../../docs/adr/0033-opt-in-indoor-npc-position-roles.md) defines the opt-in compatibility seam; [concept](E:/Jianghu/design_review/indoor_roles_20261013/README.md) is presentation reference only.

Same14×10 M3 board, stairs and directed drain crossing. Same combat stats, techniques, regeneration and hero eight-card deck. Guard starts [8,6], with H0 region [7,5],[7,6],[7,7],[8,6],[8,7],[9,6],[9,7], home [8,6], range1/1. Archer starts/home [12,5], with H1 region x10–12/y1–8, minimum2/preferred3. These profiles guide ordinary NPC choices; they grant no new hit, range, speed or action.

Scenarios after rt.scenario.escort_roles_: trial_v1, compare_walk_v1, compare_fast_v1, compare_lightness_v1. All use the same live NPCs, hero capability, deck and starting positions. Only fast uses movement rate15000 instead of10000. Ordinary lower and upper routes are distinct choices; same-route normal/fast isolates walking rate. Lightness still requires an actual offered/prepared queue-head card and legal source/landing.

Verified factory fixture: seed2813, battleID rt.battle.escort_roles_comparison_v1 offers 寒潭掌、破风刀、追风纵、柳叶飞刀、柳叶飞刀. This is a pinned development seed chosen through public initialization; no deck order or live RNG reseed is forced. Preserve complete transcripts and failed approaches.

No world character substitution, save write, reward or settlement. Different routes/controls are not three learned builds, nor proof of balance or human controller feel.
