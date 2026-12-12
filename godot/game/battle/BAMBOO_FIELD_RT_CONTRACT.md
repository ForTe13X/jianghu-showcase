# Bamboo field realtime source

This is the concrete Bamboo ordinary encounter. It does not change the D01,
voluntary spar, civilian, companion or legacy encounter protocols.

## Authority and entry

`SkeletonMain` owns live visit adoption, fixed exploration scheduling, disk CAS,
mounting and return. `BambooFieldSource.compile()` independently compiles the
canonical public Bamboo layout into a read-only physical Context.
`JianghuBambooFieldVisit` computes detached reducer candidates and actor projections.
The encounter view supplies movement intent and displays accepted poses. In owned
Bamboo exterior mode it cannot advance player positions or NPC patrols itself.

Actual `engage` and `wild_engage` actions require Main's current template,
actual action availability and an independent source-pose reach check. Rolled
`enc.qinghe.bamboo_ambush` arrivals use the same source transaction after the
travel commit. The source also requires the actual Bamboo tile, an able player,
a valid visit and its fixed trigger. Source or projection refusal precedes
attempt allocation and the working battle RNG draw.
These realtime routes apply to the current hex world with its actual rich
inventory and martial build. Historical square-world and pre-rich hex saves
retain their existing legacy resolution; no rich adoption is imposed on them.
Local pre-rich hex actions still require actual source-pose reach. A rich
source refusal never falls back to legacy resolution. Square-world local
views retain transient ownership; hex exploration uses the owned visit below.

## Physical source and visit

Context public APIs are `is_valid`, `source_id`, `source_hash`, `geometry_id`,
`world_size_subpx`, `player_foot_offset_subpx`, `player_body_bounds_subpx`,
`actor_definitions`, `entry_body_subpx`, `snapshot`,
`collision_rectangles_subpx`, `body_is_walkable` and `segment_is_clear`.
Returned containers are detached. The hash covers physical geometry, dimensions,
feet offsets, entries and the authored patrols; it grants no combat stats.
Active continuous water, solid features and source prop bases are used. Old
district walls do not reappear. Rectangle boundaries are half open, quantized
outward at one millipixel where necessary; sweeps do not sample past thin rails.

Visit1 is closed: `{schema_version,source_id,source_hash,elapsed_ticks,
player_body_subpx,facing}`. Coordinates are integer millipixels. `create`,
`validate_snapshot`, `step`, `project`, `reenter` and `with_terminal_body` are
the public visit operations. Accepted transitions use the core reducer.
`step` accepts only `{move:[-1..1,-1..1],run:bool}` for one 60 Hz tick.
Walking/running retain 118/194.7 px per second; diagonal normalization uses
707107/1000000 and deterministic integer phase rounding. Accepted displacement
sets facing, with vertical ties; blocked movement retains facing.

`project` derives herbalist, scout and raider poses from source patrols and the
elapsed tick. A view cannot submit an NPC position or elapsed time. Main steps
only during unpaused exterior exploration. Menus, draft, battle, focus/save
holds and the keeper interior do not advance this visit. Interior walking and
its temporary room pose remain the existing presentation consumer. Returning
outside uses the authored keeper entry and preserves the patrol clock.

The optional `bamboo_field_visit` is adopted on concrete entry and persisted at
existing save/interaction/battle barriers, without a per-tick disk write. Its
bookmark can remain while away; reentry uses the source entry and preserves its
clock. No held input is serialized or replayed by cold restoration.

## Combat projection and build

`BambooSceneRegion.extract`, `validate` and `terminal_body` project the existing
32 px source grid. The full 96×64 field exceeds the existing 4096-cell kernel
ceiling. Deterministic cardinal connecting routes, actual participant starts
and four available source-cell margins determine a crop. Oversized or
disconnected projections fail closed; the kernel ceiling is unchanged.

Positive-area obstacle overlap blocks a whole cell. Common actor bounds can
exclude further boundary cells, which are distinguished from physical walls.
Each distinct admitted center is at most 64 px from its real feet and requires
an exact source-clear segment. Source origins, actual/snapped poses and route
proofs remain in the geometry. This conservative cell policy deliberately
differs from point-foot exploration. Terminal inverse mapping checks the actual
source again. All walking is H0. Flat opaque blockers do not infer model heights,
stairs, terrain costs, ceilings or lightness arcs.

`BambooSourceAdmission` independently rebuilds the physical source, visit, crop,
actual encounter/unit/loadout definitions, owned build, skills, decks and scenario.
It reuses the pinned Lu bundle as mechanics and the public Escort identifier
tables as skill mappings; neither reuse imports that encounter's identity or
geometry. Bamboo has distinct ruleset/scenario IDs. Current flat movement is
20 ticks with midpoint occupancy commitment. Selected 追风纵 is explicitly
unsupported and refuses admission before allocation, rather than being removed
from a player's selection or given invented links.

The four published Lu JSON payloads retain their exact original CRLF bytes via
four explicit Git `-text` paths. The raw-byte loader and existing
`09681ba0b15c5bfcb8facf745f5784bfb12233c636b16cdd33049ab3b16911eb`
bundle identity are unchanged, including for saved Lu attempts. A checkout or
archive must preserve those bytes; newline aliases and loader normalization
are not admitted.

Battle actors are `player`, `netter`, `thug`; field bindings are player, scout,
raider. Netter/thug retain the real Bamboo source characters, loadouts, stats,
regeneration and original wave0/1 provenance. Both participate concurrently under
the explicit `concurrent_source_roster_v1` realtime policy. This is not legacy
wave-timing equivalence. Each enemy source skill has two deck copies; the player
deck preserves the owned, selected occurrences. The neutral
herbalist gains no combat profile and is excluded from battle actor rendering.

## Durable transaction

Save23 adds an identity boundary. Genuine Save22 images migrate unchanged,
including absent visit keys and old pending hashes. Pre23 envelopes cannot claim
the Bamboo child, active14 or receipt13. Entry adoption does not heal, grant
items or rewrite an old pending source.

`BambooBattleProtocol` owns closed active14/receipt13 shapes and Bamboo IDs.
`BambooTransaction` exposes `begin`, `prepare`, `checkpoint`, `project_terminal`,
`terminal_drain_diagnostic`, `settle` and `lookup_receipt`. The existing named
`battle` stream and attempt sequence allocate an opening; no new stream or live
reseed is introduced. Main publishes the complete begin against its actual last
saved base, with the accepted live visit included. Checkpoints require independent
command replay, matching pins and saved lineage. A self-hashed checkpoint alone
cannot authorize damage or a return pose.

Settlement requires a supported drained terminal, no ordinary/airborne movement
commitments or projectiles, and source-valid grounded endpoints. It atomically
clears active, writes receipt and verified visit, applies ordinary records and
injury costs, retains exact terminal HP/Qi within durable caps, increments
`battles_fought` once, and grants actual Bamboo win loot through the owned ledger.
The legacy `next_seed` is unchanged. This source admits no HP healing mechanic.
Duplicate acknowledgement matches the durable receipt before source loading or
random work. Disk failure adopts neither the candidate nor its working cursors.

An able terminal returns to the actual exterior feet. A downed terminal retains
that bookmark and uses the existing World medicine/recovery surface. A fresh
ordinary attempt retains player costs and reconstructs its recurring hostile
roster from source initial values; this does not implement persistent field NPC
injuries or death.

## Presentation and evidence

`BambooWorldSession.configure_bamboo_geometry` is called before tree entry,
alongside the existing materialized pending-content and checkpoint APIs. Only
the exact hosted source tuple is admitted. Live ACT uses the coherent Bamboo
model, cardinal zero-yaw projection, source-aligned grid and three accepted
actors. Prepared icons remain small above the player. X releases and Y cycles;
the queue follows selection order. Paused draft reuses compact offers, one fixed
detail area and a neighboring clipped frozen battlefield, without manual sort.
The first paused model frame and paused resize request one visual redraw; they
do not advance simulation. Concept images are planning references, never runtime pixels.

`BambooBattleArt` selects body pixels without changing an actor. Committed action
phases use locked `action_facing`; ordinary movement uses the accepted edge and
idle uses actual facing. The selected direction also supplies the packet's row,
so named palm pixels and their reported direction cannot disagree. Action poses
use `combat_tick`; idle locomotion uses `spatial_tick`, including terminal drain.
The existing four-direction palm pose also presents a basic hand strike, without
borrowing a named skill's effects. Unsupported card motions use genuine cardinal
idle poses, explicitly marked as stance fallbacks: they do not claim throwing or
sweeping animation. Hostiles use their original four-direction idle rotations;
only a matching west-facing active attack can use the retained west attack frame.
Other hostile actions and walking still have explicit static stance fallbacks.
Downed frames retain their original single source direction. No mirroring or
rotation fabricates a missing direction. `actor_art` reports selected direction,
source direction, fallback and animation coverage, texture, region, pivot and
frame alongside the actual model sprite facts; these are local visual facts.
The [source manifest](../../labs/combat_rt_lab/assets/bamboo_actor_facing_v1/PROVENANCE.json)
preserves exact original PNG provenance. These additions do not certify complete
directional enemy animation or final character art.

The battle-owned model keeps the exact pavilion roof in opaque shadows-only
mode throughout draft, action and pause, exposing its floor and enemy lanes.
Posts, benches, cast shadows, lighting and camera registration are preserved.
Ordinary exploration uses its separate source-coverage cutaway unchanged.
`battle_roof_policy` describes the battle policy; `faded_owners` and the model's
`pavilion_cutaway.covered` continue to report actual player/source coverage.

`BambooBattleCues` is a detached read-only flat presentation projection. It reads
locked action fields and canonical `combat_tick`, not future targets or a render
clock. Single-target melee marks only its current eligible locked target cell;
the sweep marks the four cardinal neighbors. Flat melee gains no new wall LOS
rule. A dashed projectile startup ray follows the accepted cardinal facing and
stops at a nonwalkable boundary or the first opposing occupied cell under current
occupancy; it is intent, not guaranteed future damage. Actual flat projectile
records remain visible independently of the owner's later action phase, with
visual wall caps and no invented elevation or aim-z. Small phase/progress badges
distinguish startup, active, recovery and control. A counter-window badge uses
the accepted half-open timing interval and does not promise an effective counter.
Badges place beside visible body/action canvases and the prepared stack; dense
crowds use the least-obstructed local placement. Existing hollow walk destination
ink means an actual reservation, not a lightness landing or invulnerability.

At an interior focus where the accepted crop encloses the viewport, the Bamboo
follow view exposes at least 19 columns live or 13 columns during draft, and at
least 8.5 rows in both modes, at 640×360 and 1280×720. These bounds are exercised
by explicit detached presentation-only interior-pose probes. They do not promise
that an actual opening near a crop edge exposes those spans, fits the entire
crop, or shows every hostile. Source feet, model registration, grid, actor hit
rectangles, cardinal directions and picking consume the same host scale. Card
icons and the compact draft/HUD keep their existing sizing and interaction.

Unit/replay evidence, native synthetic input, visual inspection, performance and
human/controller playtests are separate claims. Current execution records and
remaining gates belong in [STATUS](../STATUS.md); this contract does not certify
that a test or interaction ran.
