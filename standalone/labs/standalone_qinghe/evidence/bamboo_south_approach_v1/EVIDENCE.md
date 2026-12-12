# Bamboo south approach V1 collision trial

**Disposition: rejected.** A normal Main-host Movie Maker run tested the map proposal with the regular player controller and collision. It reached the district's southern trail edge and followed the visible path northwest until collision stopped the player at foot `(870.0038, 687.0667)` before target `(858,676)`. The obstruction is the existing `southern_understory` footprint at `(780,682)`, extending to x=861 and y=706. The proposed corridor therefore does not pass the collision gate.

![Collision frame](collision_frame.png)

[Watch the 12.57-second H.264 collision trial](collision.mp4).

The test stages only Bamboo tile access in a separate save, then traverses with ordinary directional input through the Main→World→Encounter stack. It reached ten of the planned route targets. The runner terminated on collision, so the route did not reach the central approach; the herbalist interaction and after-route canonical state/RNG comparison were not performed. This is evidence of a collision failure, not a completed gameplay path or human playtest.

The successful segments confirm the west loop can reach `(608,800)` and the south edge `(930,768)`. The remaining work is to find a collision-clear line on the east side of `southern_understory`, or revise the macro composition if no natural bypass reads well. No runtime scene, prop, footprint, road art, or action anchor changed.

## Capture details

- Godot 4.6.2 Compatibility renderer, Main scene, 1280×720, 30fps.
- 377 frames / 12.566667 seconds; H.264 MP4.
- Staged access: `tile.qinghe.bamboo_road` in isolated `user://bamboo_south_approach_v1_saves`.
- Driver: [`capture_bamboo_south_approach_v1.gd`](capture_bamboo_south_approach_v1.gd); result: [`capture.log`](capture.log).
- Full-region overlay hypothesis: [`QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V1.md`](../../../../docs/design/QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V1.md).

SHA-256:

| File | SHA-256 |
| --- | --- |
| `capture_bamboo_south_approach_v1.gd` | `62AEB6148BA48DE21FFC965DE07FE6D595654D01FE5B4806BC9892516E4D4026` |
| `capture_bamboo_south_approach_v1.tscn` | `74481D3D74BE60373300A228175BBAC791E6F424CA19B859987B3ECD36DF1A73` |
| `capture.log` | `AB5214CFEB940939EC0384EBCBCE8F695A682374D11FD97E4BEBF9F37CB22CF8` |
| `collision.mp4` | `5091EB35B95C3135E2FF68FE128E92F2B41C5B56AD2D792FFE01466F79B8604C` |
| `collision_frame.png` | `FC41A53A8386BC35CC7C5782F3A7DF1CA2840034F12F12E5FB6E45F8495F65DF` |
