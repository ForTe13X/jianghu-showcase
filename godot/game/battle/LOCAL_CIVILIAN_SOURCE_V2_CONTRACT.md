# Authored local resident professions V2

Public `materialize_injury_participant(world,geometry,binding,anchor_target_id="")` uses V1's same public adapter and the actual profession converter for [V6](LOCAL_CIVILIAN_SOURCE_V6_CONTRACT.md) construction. It does not start an old-tuple battle or authorize resources. Fresh V1/V2 admission refuses an adopted injury child rather than resetting its people; historical pending tuples remain unchanged.

`JianghuLocalCivilianSourceV2` exposes the same `project_source`,
`content_for_setup` and `build_opening` signatures and result shapes as
[V1](LOCAL_CIVILIAN_SOURCE_V1_CONTRACT.md). V1 remains independently available
for existing active6/receipt5 saves. V2 is new content, not a migration of saved
combat or a claim that legacy loadouts contained occupational skills.

## Explicit anchor-window composition

The additional `project_source_for_anchor(origin_world,town_geometry,scene_binding,anchor_target_id)` calls V1's public anchor projection, then the same actual profession materialization. It carries the actual canonical anchor window and usual target authority; a distinct source-valid in-window neutral may be disconnected. It grants no connectivity or attack authority. It is a composition input for SourceV4, not a standalone V2 opening/restore route.

Original `project_source`, serialized setup/hashes and V2 `content_for_setup`/`build_opening` retain their prior meanings. The shared active6/7 transaction saves source-authorized player return on Town4/5 in the same settlement image; existing NPC snapshot-reset, resource/law/count/seed and receipt semantics remain unchanged.

## Actual source and explicit new content

V2 calls the public V1 producer to authenticate the actual player build,
canonical resident life pose, base identity/loadout, complete Town geometry,
local region and authorized exits. It preserves those frozen facts exactly.
It re-parses the actual resolved player skills and owned deck under the new
ruleset; the static hero template never replaces the world build.

`local_civilian_profession_catalog.gd` reads the eight ordered profiles in
`data/local_civilian_professions_v1.json`. The exact LF JSON bytes have a pinned
SHA256. Each row explicitly names its role, skill, deck, copies, positioning
policy and provisional-content note. A combined catalog hash binds both the V1
base catalog and this new authored pack. No occupational name generates stats.

| Actual resident | New provisional skill | Raw startup/active/recovery | Cost/cooldown | Positioning |
|---|---|---|---|---|
| 沈说书 | 远投醒木 |24/1/24|0Qi /0 action windows|Ranged, minimum2/preferred3|
| 陆青 | 擒拿 |20/2/20|0Qi /2 action windows|Close gatekeeper;24tick stun on hit|
| 梁四海 | 横拦扫击 |30/2/28|0Qi /1 action window|Close gatekeeper; four cardinal adjacent cells|

Each new profession deck has two separately identified occurrences. The other
five residents retain one basic self-defense card. Base resident HP, attack,
defense, speed, evasion and zero-Qi sources are unchanged. Damage and poise values
are explicit starting tunings in the new skill JSON, resolved by the actual
kernel; none are recovered legacy facts. The storyteller is not a scholar.
Decorative people gain no canonical identity from these profiles.

Shen's real projectile advances at5ticks/cell. The H0 reducer checks the next
cell with `Grid.is_walkable`, then the actual enemy occupancy/side; it can expire
against walls. Presentation uses those same public grid/occupancy facts for its
flat ray and visual interpolation, without claiming H1 swept contact. Lu and Liang can use ordinary basic actions while
their head card is cooling down. Only completed foreground actions advance these
cooldowns; movement and idle time grant no action windows. Shen intentionally has
no card cooldown, with finite prepared occurrences and ordinary redrafting.

## Flat ground role policy

The new ruleset is schema17, `npc_action_policy=flat_roles_ready_v1`.
Its public observation is schema16 and its policy identity is
`rt_policy_v4_flat_roles_ready`. The additional observation exposes only the
actor's own cooldown ledger, not hidden opponent queue/deck/RNG information.
Rulesets through16 keep their previous serialization and behavior.

A role's allowed cells are the sorted, cardinal-connected component of actual
passable region cells containing the resident's actual opening cell. All remain
H0. No fictitious elevation, walls, terrain cost or free movement is introduced.
The existing role algorithm uses public cells, occupation and real path/ray
queries. An unready card is ignored for that decision without changing its queue
or ledger; basic attack/contact/reposition remains available under normal rules.
Existing elevated role scenarios retain their height and same-floor checks.

## Identity, reconstruction and host ownership

Source `local_civilian_source_v2`, mapping1; encounter
`encounter.qinghe.local_civilian_assault_v2`; ruleset
`rt.ruleset.local_civilian_v2`; scenario `rt.scenario.local_civilian_v2`;
directory `res://labs/combat_rt_lab/data/local_civilian_v2`.

The setup retains V1's exact top-level key set. The resident combat profile gains
the explicit `profession_pack`; its genuine base `npc_source`, `npc_loadout` and
legacy template hash remain unchanged. Typed resolved skills, player deck,
scenario and materialized content hash describe the new executable content.
The hash protocol `local_civilian_materialized_v2` additionally binds the exact
V1 setup hash. Independent reconstruction rejects a self-hashed edited pack,
role, geometry or skill. Factory/checkpoint round-trip validation remains required.

The shared transaction selects only the closed V1 active6/receipt5 or V2
active7/receipt6 descriptor. Save17 adds that explicit union; old active battles
retain their original source/content. Source projection consumes no RNG, allocates
no attempt and commits no mutation. Main remains the CAS owner for crime,
checkpoint, exactly-once terminal resources and physical return. Presentation
receives the actual frozen pack for labels; labels cannot authorize a skill.

The [ADR](../../../docs/adr/0047-authored-resident-professions-and-flat-role-policy.md)
records the compatibility decision. The idealized visual blueprint is composition
reference only: its invented resource numbers, broad amber area and ghost pose
are not runtime facts or assets. This contract grants no officer arrival,
arrest, persistent injury, loot or human/controller acceptance.
