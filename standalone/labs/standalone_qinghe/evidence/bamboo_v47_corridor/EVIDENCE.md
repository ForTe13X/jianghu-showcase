# Bamboo V47 southwest corridor gameplay trial

Godot 4.6.2 captured the ordinary Main-host Bamboo Encounter after applying the PixelLab V47 texture to the existing `southwest_bamboo` PackedScene instance. The native route painter, placement `(438,641)`, sprite offset `(-88,-145)`, rooted footprint `Rect2(-20,-21,40,28)`, and nine interaction anchors remain unchanged.

The focused map suite passed **4/4 tests with 117 assertions**. Its new test verifies the 160×160 V47 texture, an empty alpha band at local x=122..143, unchanged prop geometry and action-anchor count, and ordinary player collision clearance through x=480 from y=560 to y=680.

The Main-host Movie Maker driver reached all seven waypoints, including `(480,608)` and `(480,352)` beside the revised clump. It checked that transient traversal left the canonical state hash and world RNG cursors unchanged. The H.264 MP4 is **1280×720, 30 fps, 501 frames, 16.7 seconds**. The raw AVI, encode log, capture log, GUT log, driver source and hashes are pinned in `EVIDENCE.json`.

![Player on the west road beside the revised bamboo clump](route_south_leg.png)

![Player at the road turn toward the northern leg](route_north_leg.png)

This verifies only the southwest clump's local clearance and a scoped route through Main. The southern y=800 branch continuation and the full Northwest loop remain unfinished. The V46 road overlay stays out of runtime; gameplay uses the existing native road painter.
