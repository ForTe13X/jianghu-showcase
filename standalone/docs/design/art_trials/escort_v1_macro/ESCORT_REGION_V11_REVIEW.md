# Escort outer-region V11: PixelLab shelterbelt and crop blocks

Date: 2026-10-01. Independent project: `D:/Documents/Dev/jianghu-standalone-20260924`. V11 is an opt-in PackedScene descendant of V10. The normal Escort map and canonical gameplay owners remain untouched.

## Cookbook application

`D:/Documents/Dev/pixellab/COOKBOOK.md` recipes 2, 4, 10 and 11 inform this slice: fix scale and view first; derive related art from an accepted reference; keep a movable object separate from terrain; inspect joins and native-scale placement; test collision and interactions independently of art. The cookbook summarizes older tutorial recordings, so its UI/model details were not treated as current API specifications. The actual PixelLab MCP tool schema was inspected for this generation.

The reference `escort_tree_style_128.png` is an exact 128×128 crop of the approved Escort master at x105..232/y256..383. PixelLab Pro Flash job `104bb004-ba71-476a-ae11-5c6ac29f0a25`, image `f3062554-bf18-5ee6-be3a-0b4cd565d35a`, seed 4121, produced transparent 128×160 `escort_roadside_tree_128x160.png`, SHA-256 `2AF0C50B9A88A52C27CE1ABAABE629528A3A21BA6FBBCC7D5DB3BB174290DB0E`. The art was inspected before integration. Each new tree is an instance of the existing `WorldProp` PackedScene with a narrow root footprint. The crop and hedge art is reused from the project's PixelLab encounter nature pack.

## Candidate composition and evidence

`escort_region_candidate_v11.tscn` instances independent crop and shelterbelt scene blocks over V10. Nineteen tree roots form northwest/southwest clusters outside the documented gate and route centerlines. Two northeast/southeast crop blocks extend the existing eastern field and farmstead visually; hedges mark some field edges. `escort_crop_fields_v11.gd` and `escort_shelterbelt_v11.gd` both compile under Godot MCP Pro. The new PNG imported successfully, and native Godot Movie Maker captures completed with exit 0 and no logged errors.

The 1280×720 [`escort_macro_candidate_v11_full.png`](escort_macro_candidate_v11_full.png) uses camera center `(1024,576)`, zoom `(0.3,0.3)` under this project's stretch settings. It shows broader vegetation mass and agriculture at whole-map scale. The 1280×720 [`escort_macro_candidate_v11_west.png`](escort_macro_candidate_v11_west.png) uses center `(510,850)`, zoom `(1.3,1.3)` and shows the tree, overturned cart and search area together at gameplay scale.

## Review result

V11 is **not admitted** to the normal map. Its repeated trees form a sparse orchard rather than a convincingly dense forest patch. The vegetable rows read as straight, isolated strips without a matching PixelLab soil/transition bed. The approved yard's rectangular ground edge and repeated grass motif remain visible. West cart/road/grass contacts also need a coherent ecological edge. The new tree root collisions and crop placement have not been tested by Main-host movement in V11; V10 movement recordings cannot establish V11 clearance. Next pass should repair the ground/vegetation boundaries and crop-bed kit at the macro scale, then repeat whole-map and moving-camera capture before adding more individual props.
