# Local civilian source V1

For explicitly adopted Town7, the public `materialize_injury_participant(world,geometry,binding,anchor_target_id="")` supplies authored definitions to [V6](LOCAL_CIVILIAN_SOURCE_V6_CONTRACT.md) construction only. Fresh old-tuple admission refuses `resident_resources`; saved old tuples retain their own restoration. This adapter neither patches World versions nor writes health.

`JianghuLocalCivilianSourceV1.project_source(origin_world, complete_town_geometry,
scene_binding)` returns `{ok,setup_snapshot,setup_hash,content,diagnostic}`.
`content_for_setup(..., frozen_setup)` independently rebuilds and compares the
entire setup. `build_opening(..., frozen_setup, battle_id, seed)` uses the public
factory/checkpoint codec and verifies the encode/decode round trip before returning
`state/checkpoint_payload/setup_hash`. The source allocates no seed or attempt and
authorizes no crime, persistent mutation or world admission.

Binding has exactly schema_version2, supported actual target_id, nonempty site_id
and floor_id, and player_source_cell of two integers. The host independently
authenticates the player/scene geometry and local return placement. The origin
world must contain the actual supported rich Chen Yu build and valid canonical
life on the complete supplied Town source. The source accepts neither fixture
world actors nor view-supplied resident poses. It uses `Life.projection` for the
actual current resident site/floor/cell/activity/movement facts. A-He, Shen,
Lin Wan and Lu Qing require canonical life; four originally nonlife named residents
may use their explicit authored Town pose only when absent from a valid saved life
variant. That authority is recorded as `authored_named_town_pose_v1`. A later valid
eight-person projection takes precedence automatically; a missing required life
pose never falls back. This is not a migration or silent life adoption.

## Explicit anchor-window composition

`project_source_for_anchor(origin_world,town_geometry,scene_binding,anchor_target_id)` returns the same projection result shape for a higher-level multi-person producer. The anchor must be nonempty actual canonical same-plane life. The normal extractor selects its connected player/anchor window; usual named-target pose authority still applies, and the target must occupy distinct passable ground inside it. An in-window target may be in a separate component; no path, cell or movement authority is invented. Geometry explicitly records `town_actual_anchor_32x24_margin4_v1`.

Original `project_source` still selects its connected player/target window and preserves serialization/hashes. V1 `content_for_setup`/`build_opening` reconstruction is unchanged. Anchor projections are composition inputs, not a different admission/restore path for old active6 saves; SourceV4 independently rebuilds them within its complete frozen source. Neither projection draws RNG, allocates an attempt or writes the world.

## Explicit combat content

`JianghuLocalCivilianCombatCatalog.load_catalog()` returns the eight ordered named
profiles with catalog/source pins. Names come from current BattleLog name keys.
The JSON catalog hash is StateHash of the complete authored JSON. A-He and Shen
read their genuine pinned EncounterSetup/LoadoutDef sources, including72HP,
0Qi/regen, attack7, defense4, speed10, evasion4 and empty skills/passive/lightness.
They retain their source identities; legacy source zone/cells do not define poses.

The other six profiles are **new deliberately authored provisional content**:

| Resident | HP | Attack | Defense | Speed | Evasion |
|---|---:|---:|---:|---:|---:|
| 林晚 |64|6|4|12|6|
| 陆青 |96|12|10|12|6|
| 柳云娘 |58|5|3|12|5|
| 梁四海 |88|10|6|10|4|
| 宋嫂 |64|7|3|10|4|
| 赵驿丞 |76|8|5|11|4|

All have explicitly authored0Qi/stamina/regen and basic-only loadouts. These are
not copied A-He legacy facts or profession-derived martial skills. All eight use
the explicit RT self-defense card (Qi0, damage1, poise0, raw phases10/3/15, adjacent
range1, neutral physical, no counter/cooldown/effects), which grants no learned
source skill. Resident poise25/player40 are starting RT tuning.

The actual InventoryV2/current martial selection goes through BuildResolver.
Owned card occurrences/order, equipment, main/sub mindlaws, meridians, reactions,
support modifiers, source current HP/Qi and caps are preserved. Four attacks use
the accepted previous source RT tunings under new local IDs; public Huqi keeps
`rt.skill.huqishi` identity and its actual resolved support/timing. Fixed median
attack/defense divide by5, positive cumulative source-speed reference14 and30ticks
per legacy-turn effects retain their accepted meanings. Unknown conditions,
effects or unsupported builds refuse rather than dropping behavior.

## Geometry and authorized exits

The source uses the distinct `town_local_region_32x24_margin4_v1` helper, admitting
up to768 actual cells, preserving H0 blockers/poses with fixed20tick walking.
No terrain cost/cover/elevation/lightness/stair traversal is invented. Each
materialized typed scenario replaces the parser template's complete geometry,
units' actual cells/resources and player deck before any factory call. The2×1
static scenario is a content-parser template, never a substitute world arena.

`authorized_exits` is an explicit source policy array. Each record is exactly
`{id,policy,cell,from,to,direction}`: local terminal `cell`, full source `from/to`
addresses and cardinal direction. Whole interiors authorize actual outward
`reciprocal_door_v1` links only after verifying the corresponding actual return
door. Upstairs with no real direct door has no inferred stair escape. A cropped
interior gains no border exits.

Exterior street windows use **local_disengage_v1**: each source-walkable boundary
cell with a validated same-plane source-walkable outside neighbor may become an
escape cell. Region metadata alone grants nothing. This source explicitly chooses
one neighbor per local cell, the first north/east/south/west record in the region's
deterministic enumeration, and freezes a unique selected exit identity/direction.
It sets only these authorized source-open cells to `E` in the RT scenario. The
geometry projection remains unchanged `.`/`#`; these are local disengagement
points, not invented doors/walls or source-map edges. Existing90tick escape hold
and explicit escape_actor_id player apply. Terminal return must use the selected
cell's frozen `to` address. If no exits are authorized the objective is defeat;
otherwise defeat_or_escape. The RT parser independently validates reachability.

## Source identity and frozen snapshot

Source `local_civilian_source_v1`, mapping1, encounter
`encounter.qinghe.local_civilian_assault_v1`, ruleset `rt.ruleset.local_civilian_v1`
version1/schema16, scenario `rt.scenario.local_civilian_v1` schema18, content directory
`res://labs/combat_rt_lab/data/local_civilian_v1`. Participant roles are exactly
`{player:"player",resident:actual_target_id}`. Host-supplied battle ID/seed are not
part of source setup and no RNG cursor is consumed here.

Setup schema1 freezes binding, actual participant map, resident pose authority and
projection, complete-source geometry hash/selection, authorized exits, all authored
JSON pins, resident catalog/profile, genuine legacy template hash where applicable,
actual character/loadout/regen, full build provenance/selection, resolved skills,
player deck, typed scenario and materialized content hash. New profiles have an
empty legacy source_template_hash; their catalog/profile pins are authoritative.
Materialized content hash includes the new raw bundle hash, catalog/actual target,
authorized exits and all typed definitions; setup_hash is StateHash of the entire
setup. Editing a self-hashed source pose/profile/exit does not bypass independent
rebuild. Returned setup data is detached. Frozen setups do not pin unrelated world
or RNG cursor hashes; the owning transaction separately verifies immutable origin.

Old A-He source/content, active5/receipt4 and old consumers remain separate. This
producer adds no save union, settlement, officer/arrest, persistent NPC injury,
human/controller or finished-art acceptance. Root integration owns the explicitly
new protocol/admission branch and its exactly-once Main/CAS lifecycle.
