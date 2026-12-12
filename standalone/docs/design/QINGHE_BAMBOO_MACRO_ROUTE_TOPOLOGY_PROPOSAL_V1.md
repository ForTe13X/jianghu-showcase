# Qinghe Bamboo Pass — macro route topology proposal V1

> **Historical planning sketch.** V1's route bands were not runtime geometry. V56 now proves its tested reachability sequence, while the [macro composition V2](QINGHE_BAMBOO_MACRO_COMPOSITION_V2.md) supersedes this route-only sketch with a Bézier, layered-mesh and biome-block proposal. Neither proposal is yet production art or an accepted runtime layout.

Status: **reviewable route graph; not collision-validated or integrated** (2026-09-29).

This follows the [live-scene macro audit](QINGHE_BAMBOO_MACRO_LAYOUT_AUDIT_V1.md). It keeps every canonical anchor in place while replacing the current equal-weight rectangular loops with a simple route hierarchy: one north–south spine, a west forest/wetland loop and an east field/rock loop. The route image draws broad world-space centerline suggestions on the actual map render.

![Proposed Bamboo Pass route hierarchy](QINGHE_BAMBOO_MACRO_ROUTE_TOPOLOGY_PROPOSAL_V1.png)

## Proposed world-space corridors

The point lists in [the machine-readable proposal](QINGHE_BAMBOO_MACRO_ROUTE_TOPOLOGY_PROPOSAL_V1.json) are design markers for a wide corridor. They are not final road centerlines.

- **Primary spine:** north entrance → clue at `(988,182)` → district → south exit.
- **West loop:** district hub → west bamboo/wetland approach → wild forage at `(510,944)` → south-route return.
- **East loop:** district hub → field forage at `(1774,518)` → southeast patrol at `(1620,858)` → cache at `(1790,1000)` → south-route return.

The proposal keeps the current gameplay actions and saves their anchors for integration. Its paths overlap the district painting by design so the focal area's real road openings and traversal can be reconciled together. The wide bands in the diagram show topology and do not represent an approved 11px road texture.

## Required checks before art integration

1. Compare all segments with actual prop and district blocker footprints; preserve actor-width clearance at turns and junctions.
2. Use normal movement to cover the spine, both exits, both loops and every canonical action approach, returning to the same loop or spine.
3. Review each route/biome/district contact in moving 640×360 frames. Keep ground and visible road ownership continuous across all reviewed seams.
4. Revise this topology first if any route is stranded, visually hidden, or forced through a landmark/blocker. Only then create PixelLab road/ground art and group accepted composition blocks into reusable PackedScenes.

See the audit extraction at [audit_bamboo_macro_layout.gd](../../tools/audit_bamboo_macro_layout.gd) and the diagram renderer at [render_bamboo_macro_route_topology_v1.py](../../tools/render_bamboo_macro_route_topology_v1.py). This proposal does not yet change runtime scenes or gameplay anchors.
