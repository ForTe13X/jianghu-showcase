# Cliff south ground material trial, V20–V22

2026-10-01. This trial remains isolated under `art_trials`; the current playable Cliff candidate is V19 and the normal Cliff map is unchanged.

## Question and setup

The aligned south camera in V19 shows the 256 px ledge image stamping the same paving blocks across the landing. The camera is centered at `(1250, 900)` with zoom `1` and a 1280×720 viewport. `capture_cliff_shelf_v19_south.tscn` produced `cliff_shelf_v19_south.png` from the V19 PackedScene.

## PixelLab trials

- V20 Pro job `a2501eee-e228-4f23-8780-3f12c9c204cb`, gallery `e1dfa7c0-8006-54aa-be1f-948ec4ce3301`: a 512×512 style-reference generation based on the old paving. `cliff_ledge_terrain_v20_raw.png` repeated its recognizable flags in four large groups. Rejected before runtime integration.
- V21 Pro job `d48b6be9-0f38-46b0-94b3-f63e48627478`, gallery `3b8bff91-0b50-59e5-b8c9-59bde9acb327`: a 512×512 natural scree and lichen prompt using the accepted wall for palette only. `cliff_scree_ground_v21_raw.png` has a compatible blue-gray palette, but its principal stone plates are too large and its dark fissures read like a cliff face at player scale.
- V22 cut one irregular 512×224 patch from V21 with a feathered alpha edge. `cliff_scree_patch_v22.tscn` instances that material over the lower south landing in `cliff_region_scree_v22.tscn`. A normal Godot Movie Maker render of the same south camera produced `cliff_scree_v22_south.png`. The result looks like oversized slabs laid on top of the route, with a conspicuous dark seam. Rejected. No gameplay or collision claim is made for V22.

## Evidence and boundary

| File | SHA-256 |
| --- | --- |
| `cliff_ledge_terrain_v20_raw.png` | `7103742D409E5B7425ECF0FFFE7D5D14ADCBC867B0A51A885BA0946D96DE4C85` |
| `cliff_scree_ground_v21_raw.png` | `25659195DD937EE2AE14067D5C652890FA0732C549E71639A95828AA88A875FB` |
| `cliff_scree_patch_v22.png` | `B6E5D318949FD267E78851CEA2CE26C8DE1A786A52934622D37F28E2AEF88668` |
| `cliff_shelf_v19_south.png` | `2B5669492F9D0D75073F9E675D5A5335B64842CB88AF306052EF6581B7963C8F` |
| `cliff_scree_v22_south.png` | `A177595EFF0474482AFB4152BF3D7BE55E2837B311301C79A87C9804E48C9BDE` |

Next material work should allocate the *whole* lower shelf to route, worn stone, scree edge, and moss/soil zones before generating a replacement. The new ground needs source-context geometry and native-scale comparison at the stair, stump, shrine and front edge. A single overlay or seamless tile cannot repair those contacts. Preserve V19 movement and E evidence while doing this art pass, and repeat the gameplay gate on the final accepted scene.
