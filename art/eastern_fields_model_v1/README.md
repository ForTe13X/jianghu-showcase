# Eastern Fields editable environment

Project-authored scene reconstruction, 2026-10-21. The current package is editable
Blender V3 plus core GLB V4. Revised-art Q8/nativeV2/mediaV2 closed successfully
for their exact earlier runtime, with their original limits retained below.
The package bytes are unchanged in the current two-source renderer. Q6 adds
six fresh compiles and seven fresh related suites,75cases/3779assertions;
Q4's imported cache and original cold import are reused support, not a new import.
Bamboo nativeV2 reciprocal traversal: [NativeV2](E:/Jianghu/evidence/bamboo_continuous_scene_20261021_v1/native_v2/receipt.json) CLOSED PASS: actual Main 5,241 frames / 87.35 s with 25 PNGs / 22 milestones; cold Continue 109 frames / 2 PNGs; independent 640 input 2,281 frames / 13 PNGs / 11 milestones. Inputs are ordinary synthetic keyboard/pointer; no Bamboo Q inspection or battle is claimed.

[MediaV1](E:/Jianghu/evidence/bamboo_continuous_scene_20261021_v1/media_v1/media_receipt.json) CLOSED PASS: all 5,241 original frames once at 1x/60Hz, 87.35 s; 1280x720 gameplay plus a 160px caption band. Eight complete Edge 7.3.1 zh-CN-YunxiNeural +0% cues, 21 paired sample checks, full original/final AV decode, video PTS and 48kHz audio-clock checks passed. Original PCM samples were all zero, so audio is narration only. Whole-film viewing, listening and ASR were not run. The new Bamboo route does
not repeat every prior Eastern-only inspection scenario or confer final art
acceptance. Current results belong in [game status](../../godot/game/STATUS.md);
authoring and structural checks alone do not establish runtime acceptance.

## Packaged files

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| `eastern_fields_editable_v1.blend` | 57920396 | `4691b13fedc4c06fee8953fb4ceb6e905126503fe9f95a285e76d189e760f6ee` |
| `../../godot/labs/skeleton_lab/assets/eastern_fields_model_v1/eastern_fields.glb` | 87042004 | `ec05a10d362abb998ee2d5a53edc243be1e7a1dd379279209a0d5ea47195c0fb` |

Open the blend's `JH_EasternFields_Cohesive_V1` scene. It contains editable named
ground, river, crops, waystation, bridges and trees, vertex palettes, a packed
ground image and authoring cameras/lights. Other retained scenes are not the
runtime field. `Keeper_Editable_Preview_NotFieldExport` is composition reference
using the existing [keeper source](../keeper_hut_model_v1/README.md); its geometry
is excluded from this field GLB. Runtime reuses the keeper's separate admitted
GLB. No reference images, video/audio, generation weights or Blender software
are packaged as field assets.

## Source registration

The source is the existing `tile.qinghe.eastern_fields` plane, 3072×2048 pixels.
Sixteen source pixels map to one presentation unit: Blender
`(source_x/16,-source_y/16,height)`, Godot `(source_x/16,height,source_y/16)`.
These units do not define world metres. All legal actor feet and bridge decks
remain H0. Raised crop beds, buildings, trunks and rails occupy source blockers;
water is recessed visually. Mesh presentation adds no collision, elevation,
terrain cost, lightness, action, resource, service, NPC, time, RNG or save rule.

The adopted recipe is
`E:/Jianghu/design_review/eastern_fields_scene_reconstruction_20261021_v1/source_layout_proposal_v1/LAYOUT_PROPOSAL_H0_V2.json`,
SHA-256 `be8b3887db12eb1a1d4f25092d2d3aeb90f4f40a277c940aa308756fb5b83ba0`.
An unused V3 naming proposal is not the adopted geometry. Core GLB V4 preserves
the source identity in scene/root extras, per-tree source records and ten H0
anchors. The [runtime manifest](../../godot/labs/skeleton_lab/assets/eastern_fields_model_v1/ASSET_MANIFEST.md)
lists those anchors. Source collision, existing actions and keeper interior
portals remain independent of model loading.

## Production and provenance

Geometry, vertex palettes and ground albedo are project-authored procedural
work. Offline authoring variation does not consume gameplay RNG. The retained
chain under `E:/Jianghu/tools/eastern_fields_cohesive_scene_20261021_v1/` is
`field_mesh_tools_v3.py`, `build_eastern_fields_v3.py`,
`bake_ground_albedo_v1.py`, `finish_bridge_water_v1.py`,
`retire_hidden_deck_ground_v1.py`, active-scene/selection-only Blender export,
then `pack_glb_core_colours_v4.py`. These external producers use absolute paths;
the packed blend is editable, but a portable scripted rebuild is not claimed.

The ground bake uses authored colour and procedural noise, without lighting or
shadow baking. Its source PNG is 4096². The current GLB embeds one 4096² JPEG
derivative, 736409 bytes, SHA-256
`4b0122ea2b3d9a01ff13e5389a60adda1cd3a579cbddf45cbb3a708153796f14`.
It has no external image URI. The generated
`EASTERN_FIELDS_COHESIVE_TARGET_V1.png` is planning reference only (SHA-256
`51e61cf36b0b69d7d79ee442b25a04f3c4c7dc69c80bb21a5d5a6968a489f790`);
its pixels are not sampled, projected or embedded in runtime materials.

This is an owner-authored project asset; no new MIT/CC0 asset grant is introduced.
Blender and preparation software licences do not relicense the artwork. The
keeper, existing PixelLab sprites and other assets retain their separate rights.
See the [asset register](../../assets/LICENSES.md).

## Current visual correction and export bridge

Blender V3 removes exactly 59 low, flat, downward-facing road-track quads from
GroundWear, preserving paver boxes and shrubs. A replay of the previous bridge
underlay carve retired zero further faces. Legal source geometry and all node
transforms remain unchanged. The GLB now contains 1,222,037 triangles; the older
1,222,155-triangle figure belongs to core V2.

The editable ground material multiplies its image by a **linear 0.45** factor.
This Blender exporter omitted that multiply from the float GLB material, and its
`export_extras=False` pass also omitted provenance extras. Core packaging V4
therefore explicitly serializes Ground-only
`baseColorFactor=[0.45,0.45,0.45,1]` and restores the unchanged semantic extras from
core V2 by unique node name, updating the scene recipe. This is an explicit
compatibility bridge, not a claim that Blender exported those fields unchanged.
The encoded image channels are not multiplied by 0.45. Ground has no COLOR_0,
emission or unlit extension; roughness remains 0.94 and metallic 0. Other
materials are unchanged by packaging.

Core V4 also packs 153 float RGB accessors into normalized unsigned-byte RGBA,
adding alpha 255. Maximum linear channel error is `0.0019607836124943545`, at most
1/510. Relative to float candidate V4, non-colour payload/accessor bytes,
geometry, UVs, normals, transforms and the embedded JPEG are preserved; JSON
exceptions are the explicit Ground factor and semantic metadata bridge. The
re-exported JPEG differs from older core V2 bytes. No pixel-equivalence claim
follows from structural preservation.

## Retained evidence and limits

External evidence is under
`E:/Jianghu/design_review/eastern_fields_cohesive_scene_20261021_v1/blender/`:
`ART_REWORK_BLENDER_V3.json`, `BLENDER_FINAL_EXPORT_V3.json` and
`CORE_COLOUR_PACK_V4.json`. Independent read-only inventory/payload verification
is `E:/Jianghu/tools/eastern_fields_cohesive_scene_20261021_v1/CORE_V4_INDEPENDENT_STRUCTURE_V1.json`.
It confirms all 153 non-GroundWear mesh attribute/index payloads match core V2,
all node transforms/hierarchy/extras are preserved, and ten field anchors are
exact. It does not inspect imported Godot materials or rendered appearance.

Previous candidates, their images and failures remain retained lineage. Native
V1's6408-frame full trace was stopped at the outer producer for visual rework;
cold/640/media qualification stayed incomplete.

Revised-art [Q8](E:/Jianghu/validation/eastern_fields_cohesive_scene_20261021_v1/qualification_v8/receipt.json)
is CLOSED PASS: fresh cold import, five compiles and seven complete related
suites,85cases/6797assertions. [NativeV2](E:/Jianghu/evidence/eastern_fields_cohesive_scene_20261021_v1/native_v2/receipt.json)
is CLOSED PASS for the full actual Main journey, cold Continue and independent
640×360 input. [MediaV2](E:/Jianghu/evidence/eastern_fields_cohesive_scene_20261021_v1/media_v2/media_receipt.json)
retains all7474 original frames once at1×/60Hz with eight complete Edge cues,
Chinese captions and full AV/clock checks. Native PCM measured zero; audio is
narration only. Root observed ten named native PNGs and five delivery PNGs;
this is not full-film viewing/listening, performance/LOD, physical-controller,
human-playtest or final art acceptance. Evidence prose was finalized afterward;
the delivery record binds that documentation-only delta.

The current Bamboo continuation still has dark/schematic terrain, cropped keeper
framing, a notes-marker/body overlap and a strong palette/brightness change on
entering Eastern Fields. No physical-controller, full-film/listening/ASR, normal
performance/LOD or final-art acceptance follows from its selected stills. Current
source/evidence and the documentation gate are bound in the
[delivery record](E:/Jianghu/validation/bamboo_continuous_scene_20261021_v1/DELIVERY.md).
