# Bamboo full-region to herbalist V56 (2026-09-29)

Godot 4.6.2 / Compatibility renderer; capture driver validated with Godot MCP Pro 1.16.0. The real Main→World→Encounter host mounted the editor-authored Bamboo PackedScene. The Bamboo tile is selected in an isolated save; player motion uses the ordinary move actions and collision path. The driver follows the 22 previously traversed region targets, returns to the Bamboo district through the tested north-spine connection, then completes four approach targets and the normal E interaction.

All 26 targets were reached. At the route endpoint, the canonical state hash and world RNG cursors matched their pre-traversal values. E displayed the herbalist's existing catalog narrative and left both unchanged. No game rule or production map resource was modified by this capture.

The gameplay clip is H.264, 1280×720, 30fps, 1,674 frames / 55.8 seconds. Inspected frames: [southwest/wetland route](southwest_wetland_route.png), [eastern loop](eastern_loop_route.png), and [northwest return](northwest_return_route.png). The [herbalist receipt](herbalist_talk_receipt.png) shows the final interaction.

**Scope limit:** this proves target reachability through the tested input sequence, not a designed road-following route or polished region. In particular, the western connector still crosses the district-edge composition and much of the outer region is repetitive ground with sparse, detached biome art. Route topology, continuous ground/ecology/road ownership and transitions remain open. The clip is automated and starts after the world-travel step; it is not a human playtest or exported-build check.

The prior V55 failure was a bad waypoint order that tried to move straight north at x=978 from the clearing. V56 instead uses the previously verified loop order and joins the north spine at x=1056; the V55 attempt remains archived as a negative test.
