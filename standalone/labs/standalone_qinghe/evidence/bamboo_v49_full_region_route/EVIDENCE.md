# Bamboo full-region route V49

The normal Main-host capture traverses the existing Bamboo route graph through the southwest wetland loop, southern connector and exit, eastern field/rock loop, north connector and exit, then the Northwest forest loop before returning to the start. All 22 waypoints are reached through ordinary movement and collision. The canonical state hash and world RNG cursors match before and after the tour.

![Movement through the southwest wetland loop](west_wetland_loop.png)

![Movement on the east field and rock route](east_field_rock_loop.png)

![Return through the Northwest forest loop](northwest_return.png)

[`bamboo_v49_full_region_route.mp4`](bamboo_v49_full_region_route.mp4) is H.264 at 1280×720, 30 fps, 1,524 frames / 50.8 seconds. The driver stages the Bamboo tile in `user://bamboo_v49_full_region_trial_saves` and uses the real Main host for all movement.

This closes a full-route traversal check across the current Bamboo route graph. The frames also show the remaining macro visual issue: outer ground is still repetitive, the road has little shoulder detail, and several biome objects sit on the shared ground as isolated cutouts. Route traversal does not pass the V2 ground, water, road-contact or biome-art acceptance gates. No runtime scene art or gameplay authority changed in V49. File hashes and exact waypoint list: [`EVIDENCE.json`](EVIDENCE.json).
