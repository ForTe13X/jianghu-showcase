# Cliff upper PixelLab rock face, V11

Status: opt-in macro art candidate, 2026-10-01. The normal Cliff map and canonical gameplay catalog are unchanged.

## Source and integration

The V8/V10 native camera showed the upper route as a floating paved strip. V9's untextured layered mesh made flat geometric planes and was rejected. For V11, `make_cliff_upper_wall_source_v11.py` crops a 512×384 region from the native V10 Godot render at world origin (1234,301). Its 96,217-pixel mask follows the upper ledge's south/east contour and leaves the walkable surface as context. This screenshot crop is a PixelLab generation input, not a runtime asset.

PixelLab standard inpaint job `f17731c4-96eb-4374-b3cb-164f8719d313`, gallery asset `103454a9-7b9c-5992-82f0-2099875b5475`, generated `cliff_upper_wall_inpaint_v11.png` (512×384, SHA-256 `A489DED7EDB0297CE00AF69B2FE26B5FE60574A806B96513090C21B2B2746473`). `verify_and_extract_upper_wall_v11.py` compared source and output: 95,382 changed pixels inside the mask and **zero outside**. It exports only masked generated pixels into `cliff_upper_wall_cutout_v11.png`, SHA-256 `23E15F8A2A04369B76202FE8E47124B37273B45A754618E91A82B027DAFF14F9`, fading only at the outer right/bottom bounds into the void.

`cliff_upper_pixellab_wall_v11.tscn` instances that transparent cutout below the route/props at native scale. `cliff_region_rock_v11.tscn` inherits V10 and moves the inherited opaque Ground behind the cliff silhouettes. The wall's placement was shifted 20px left after the first native render to close a gap at the paved rim. No collision, anchor, action, state, or RNG authority moved.

## Evidence and decision

- Inspected native `cliff_rock_v11_upperd.png` and whole-region `cliff_rock_v11_fulld.png`: the upper strip now has a tall, detailed slate face and stronger height read than V8 or the rejected V9 mesh. The added right-hand stone cap still has a visible top-edge join and the painted district's rectangle remains clear at the whole-region scale.
- `cliff_upper_clue_v11b.mp4` is normal-render H.264 at 1280×720/60 FPS, 466 frames, SHA-256 `342673E9A97D97544ED690997F66E841FF26FEBAC9AD55707BB9B3D4277F5D6D`. Ordinary movement reaches the inscription, E produces the exact catalog narrative, state and world RNG remain unchanged, and the refreshed scene retains the bridge and a loaded V11 wall sprite. The inspected `cliff_upper_clue_v11b_receipt.png` is the receipt frame.
- Godot MCP Pro opened the V11 PackedScene and compiled the modified upper capture script.

V11 is a useful component source and playable candidate, not final production admission. The right cap/ledge seam, west shelf edge, repeated paving, sparse surrounding terrain, district actions, full collision/occlusion, cold Continue, and broad regression remain open. The whole 2048×1152 region still has large undecorated void areas; one improved ledge cannot stand in for a complete macro composition.
