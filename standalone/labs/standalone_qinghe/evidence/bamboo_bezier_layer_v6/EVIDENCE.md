# Bamboo V6 connected west forest candidate

Review date: 2026-09-30. **Candidate only; no canonical Bamboo terrain or route replacement.**

## Composition change

The [V6 layer installer](bamboo_bezier_macro_layers_v6.gd) starts from V4's full 2048×1152 Bézier route and four PackedScene biome blocks. It expands the northwest forest floor using one sampled Bézier boundary and Godot `Geometry2D.merge_polygons`; the installed floor remains one connected Polygon2D with the original PixelLab 32px understory texture. Three additional transparent PixelLab bamboo sources are instanced through `vegetation_mass_2d.tscn`, each with a small rooted footprint. A seeded `grass_cover_patch_2d.tscn` adds 550 low tufts. This is an isolated Main-host overlay and preview; the normal map scene was not edited.

The sources already have PixelLab provenance in `labs/skeleton_lab/assets/bamboo_pass_v1/PROVENANCE.md` and their source reviews. V6 uses `dense_bamboo.png` (SHA-256 `FBDFB4C79C8B33B3F7B5B2C22D3380D13D3C6B7660A2FEDC48A55B0E62E63C40`), `bamboo_edge_mass_candidate.png` (`B942B967B89AE26B0BED5FFB4C8B17FF5713FA86320A885DBB9FF88D4560F5BC`), and `bamboo_lateral_corridor_v47.png` (`708F5DCE943971E871E689DC8C515E3DBDBC95AEFBD8519DFA75D243B8A77E69`). Native source pixels are rendered with nearest filtering in the existing reusable scene components.

## Visual evidence and decision

- [Whole-map Godot render](macro_preview_v6.png), 1280×720, SHA-256 `1A481871D1D95D757EEAB40351E4C55842CDB1164304DE6DABD5D639EB35F91B`.
- [Aligned V4/V6 west comparison](west_v4_v6_comparison.png), SHA-256 `E0BF6C57EB9A6210A6D566011DA55FD914DADC7F689A3539B81F8E1D558C5087`.
- [5-second west branch frame](5s.png), [10-second junction frame](10s.png), and [35-second north approach frame](35s.png) extracted from the MP4.

The additional masses make the western bamboo band denser and connect it visually toward the wetland. The moving camera still reveals a dark, cutout-like forest-floor boundary; the repeated outer grass texture remains broad, and the detailed district ground still appears as an island. **Keep V6 as a density/route candidate, not approved production art.** A shared ground/material replacement across the district remains the art gate.

## Route and authority evidence

[new_footprint_clearance.json](new_footprint_clearance.json) samples all five V4 cubic Bézier paths against the three new rooted rectangles. Their nearest distances to a route centerline are 205.53, 135.41 and 328.26px, all above the 30px full-ribbon-plus-foot margin. This geometric check covers only the three new footprints.

[bamboo_bezier_route_v6.mp4](bamboo_bezier_route_v6.mp4) is a normal Main-host, input-driven Godot Movie Maker traversal with V6 installed transiently. FFprobe confirms H.264, 1280×720, 30fps, **1,799 frames / 59.97 seconds**; SHA-256 `A63D28BEC4E98C32DB16B9C322846E8F927C98565FDE063A6538B905E133F085`. The driver begins with an isolated save staged on the canonical Bamboo tile. It reached all **408** sampled targets across the west branch, south route, north connection and east branch, including returns, without a reported stall. The final canonical state hash and world RNG cursors matched the initial values. The capture does not exercise E interactions or prove all free movement, and its initial Bamboo access is staged.

The driver is a V4 route runner copied with the V6 layer reference and its own isolated save directory; [its source](capture_bamboo_bezier_route_v6.gd) SHA-256 is `24B63F0C3643F11DC4A33CD175A319C3E4FE49E25D86E9B660FD29A83E69CBBB`. The V6 installer SHA-256 is `F89EAEC098D8CEB5B264DDA7C3453E4295B0A199B6DB590CEF72F0FA6809B7E1`. The MP4 and PNG were made by the Godot 4.6.2 CLI and FFmpeg because the active MCP Pro bridge was selecting another open editor project at this review time; no mutating MCP command was sent to that project.

## Remaining gate

V4/V6 route branches are still a proposal and do not establish the V1 loop/topology acceptance. The west/north district contacts, common ground/water/road materials, all action approaches, and final moving-camera art remain open. The next material pass should replace complete camera-visible ground ownership across the district edge, using the PixelLab kit, before this candidate is considered for normal gameplay.
