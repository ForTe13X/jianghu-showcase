# Qinghe Town macro block proposal V1

**Status:** planning proposal. No runtime town geometry or art is changed by this document.

**Live-view adjudication (2026-10-02):** the [Main-host whole-town and six-floor review](art_trials/town_macro_review_v2/REVIEW.md) shows a coherent street spine and two service frontage bands at actual runtime scale. Keep the current road/building anchors while verifying upper floors, room circulation, and service actions. The overlay remains a proposal for block-edge refinement, not a mandate to move doors.

## Layout decision

Keep one readable west-to-east main street and make the center behave as a public square. Organize services into two legible frontage bands around it: shops and clinic above the spine; inn, post station, and Six Doors below it. Shape the outer houses into continuous block edges so the playable streets read as connected town space instead of isolated buildings on a large map.

The current 96×56 source map already has most of this structure, but the junction, north service lane, southern lane, storefront thresholds, market stalls, and outer house fragments compete across several narrow branches. This proposal treats the existing arrangement as the base for a block-level revision, rather than adding new streets or scattering more prop detail across it. The [proposal overlay](QINGHE_TOWN_MACRO_BLOCK_PROPOSAL_V1.png) highlights four planning envelopes on the source-derived [current layout](QINGHE_TOWN_MACRO_LAYOUT_DIAGNOSTIC_V1.png); it retains every authored road, building, door, and anchor coordinate. Its [machine-readable report](QINGHE_TOWN_MACRO_BLOCK_PROPOSAL_V1.json) and [rebuild tool](../../tools/build_qinghe_town_block_proposal.py) keep this a reproducible planning artifact. The [ordinary-input entrance tour](../../labs/standalone_qinghe/evidence/town_macro_door_tour/EVIDENCE.md) records current traversal coverage.

## District zones

1. **West arrival:** preserve the gate, spawn, and declared west exit. Give the first street segment a clear arrival view and keep its centerline open.
2. **North service frontage:** group cloth shop, clinic, and teahouse as one readable row with short, direct approaches into the spine. Use the backdrop houses to close block edges without covering door silhouettes or access lanes.
3. **Central public square:** make the existing market/junction the visual and circulation center. Keep a continuous walkable loop around the stalls; place notice and rival interactions at its edges so they do not pinch crossings.
4. **South service frontage:** present inn, post station, and Six Doors as a connected civic lane reached directly from the main spine. Keep each door approach visible from the crossing.
5. **Town edge:** use the remaining backdrop-house groups and boundary treatment to close the view and guide the player back to the spine. Preserve the current gate and region-transition contract.

## Anchors and instance boundaries

Before any block moves, freeze the six building IDs, service action IDs, west exit, player spawn, market interaction, notice board, rival, resident home sites, and durable state/RNG ownership. If an anchor must move, update its authored source coordinate and its tests together. Never infer a new interaction or durable identity from generated art.

Use reusable PackedScenes for building shells, furnishing groups, props, actors, and depth visuals as already practiced by the project. A street/block scene can group composition and collision, while Main retains all canonical actions and state changes. The official [Godot instancing guide](https://docs.godotengine.org/en/stable/getting_started/step_by_step/instancing.html) is the project composition reference.

## Review gates

1. Mark proposed block edges, doors, roads, and public-space boundaries on a source-aligned macro diagram. Keep this proposal separate from production assets.
2. Walk the revised town from the west spawn with the same six ordinary-input entrance checks, then test the market, notice board, rival, and region exit. Check the player footprint at every lane and crossing.
3. Capture one consistent whole-town camera view and the moving street route. Accept the block rhythm, door visibility, market circulation, and boundary treatment together.
4. Only then refine frontages, room plans, furniture groups, and individual interactive props in that order. Verify every prop interaction through the existing Main-owned action path.

The current entrance tour establishes that existing door approaches are reachable; it does not approve the arrangement. No city-generator output, Blender asset, or new PixelLab production art is admitted by this planning pass.
