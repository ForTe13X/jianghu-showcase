# Burial wetland V2–V4 terrain and forest review (2026-10-01)

The normal `mass_grave.tscn` is unchanged. These are nested, opt-in PackedScene trials over the V1 Bézier route network. Review the [V2 whole map](burial_candidate_v2_full.png), [V3 whole map](burial_candidate_v3_full.png), [V4 whole map](burial_candidate_v4_full.png), and [V3 ordinary-input H.264 tour](burial_macro_tour_v3.mp4) at native camera scale.

## V2: reusable PixelLab terrain boundary

PixelLab standard high-top-down 32×32 Wang generation `2d14319b-d3cf-4707-bed9-da84c6a440ae` produced a complete 16-corner soil/grass set. The exact sheet and metadata are `burial_soil_grass_wang32.png` (SHA-256 `066BE16A5A9373F68D37E6744B1D3797DF1DEDD9E15CE31CABEFB85EC85908FC`) and `.json`. The lower terrain is flat umber damp soil; the upper is muted olive grass; the transition is same-height, lineless and narrow. `burial_wang_ground_v2.gd` uses the metadata `bounding_box` and corner bits, a fixed-noise land-use field, and 64×36 world cells; it excludes roads and the approved grave painting from grass. This is a reusable terrain system, not a flattened preview.

**Visual decision: reject V2 as production floor.** The set is seam-compatible but the upper tile reads as flat olive fill, and the lower soil forms dark isolated blotches and a rectangular halo around the approved painting. The road and old pond/outcrop props remain disconnected. The result is useful to test macro land-use and route clearance, not art admission.

## V3: dense PixelLab forest mass

PixelLab Pro Flash generated two transparent, separate objects using exact crops of the approved grave painting as style references:

| Object | PixelLab object ID | Native size | Local export and SHA-256 |
| --- | --- | --- | --- |
| Rooted conifer cluster | `e1e438ff-f232-4f00-949b-3f7593f979d5` | 160×160 | `burial_conifer_cluster_160.png` — `52892D73AC5A71EDA6F7355D5C04B7B475DD6C64AD6BE71796B95F7C3F5B89F6` |
| Reed/fern undergrowth | `a2137e7a-311e-41d1-abbd-a26e65bc03ac` | 160×96 | `burial_reed_undergrowth_160x96.png` — `83DC1DA5BEC872796A4332E6A6993FAF229F86DBF03531939A715108B7D0B1EC` |

`ForestMassV3` instances the trees as `WorldProp` with a rooted collision footprint; undergrowth remains separately movable and nonblocking. Fixed local placement seeds fill northwest, northeast and southern forest bands. Route, action and existing-prop clearances are checked before every placement. This presentation-only local RNG does not consume canonical world RNG. The [2 s gate](tour_v3_2.png), [15 s west mud](tour_v3_15.png), and [20 s drainage](tour_v3_20.png) frames show how the masses frame the path.

The 1280×720 H.264 V3 tour runs 1,349 frames at 60 fps for 22.483 seconds; SHA-256 `E10292F3335077BB25390AD8F870C48A694496530A6B1612FD6C9EC74FA39A48`. The real Main host reaches the south edge and returns, reaches west `wild_forage`, then reaches northwest `trail_clue` and presses E for the exact catalog receipt. Canonical state hash and world RNG are unchanged, and the candidate scene survives the interaction refresh. This proves those routes remain traversable with tree colliders mounted; it does not prove every forest gap or other action.

**Visual decision: retain V3 as a macro layout/collision candidate only.** Forest density and silhouette improve substantially. The repeated tree/reed shapes, oversized flat olive gaps, hard approved-painting rectangle, and detached pond/outcrop still fail the cookbook's representative-asset and native-camera gates.

## V4: small grass cover trial

PixelLab Pro Flash object `7340c242-5590-4655-8c2e-6fbe3f27afa1` exported a transparent 64×64 grass tuft (`burial_short_grass_tuft_64.png`, SHA-256 `E64C9DC6288B8E20EE396587126659FCD98B73EAC1E1B22C2A6F007ACD0F4B44`). `GrassCoverV4` places fixed-seed instances in one `MultiMeshInstance2D` outside the road and grave-painting margins. **Reject V4's cover density and appearance:** at whole-map scale the same tuft becomes a field of visible stamps and does not supply a continuous ground material. No V4 gameplay pass is claimed.

Godot MCP Pro v1.16.0 successfully compiled the route, Wang ground, forest and grass scripts and opened V3. Native Godot 4.6.2 imported and rendered V2–V4, and the V3 Main-host recording passed. The PixelLab cookbook's geometry, top-down projection, bounded asset review, separate object and gameplay checks guided each trial.

## Next macro gate

Keep V3's traversable forest geometry while replacing the V2 flat olive/soil field with a coherent, low-frequency wetland surface and authored drainage. Integrate the approved grave painting through terrain-only masked contacts on all sides; review its gate, west excavation and east prop bases from moving cameras. Vary forest silhouettes and cover without stamped repetition, then test the east lookout, remaining canonical actions and cold Continue before admitting any scene to normal gameplay.
