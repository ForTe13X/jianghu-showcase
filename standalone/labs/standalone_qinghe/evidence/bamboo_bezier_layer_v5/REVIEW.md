# District edge blend V5 visual review

Status: rejected as a seam fix; retained as a candidate-only comparison.

## Trial

Kept the V4 route graph and vegetation unchanged, then widened the district Sprite2D alpha transition from 72px to 96px, moved the fade offset from 34px to 28px, and increased edge variation from 24px to 32px. The candidate uses the same 2048×1152 full-map camera and the same 1280×720 MCP Pro preview as V4.

## Review

The V4/V5 side-by-side crop changes some edge pixels, but the district ground still reads as a painted island against the outer moss texture at normal map scale. The shader width adjustment does not solve the source-ground/material mismatch, so this V5 variant stays out of Main and is not visual acceptance. The next terrain pass should reconcile source ground ownership/materials across the district contact before another shader-only tweak.

- [`district_edge_contact_preview_v5.png`](district_edge_contact_preview_v5.png) — MCP Pro full-map preview.
- [`v4_vs_v5_district_contact.png`](v4_vs_v5_district_contact.png) — aligned crops, V4 on left and V5 on right.

## Provenance

The shader is derived from the candidate-only V1 edge blend source. The V5 layer installer still loads the V4 macro route plan and existing V2 vegetation PackedScenes. The canonical map scene and its gameplay/state ownership were not edited.

## SHA-256

- V5 full-map preview: `D80BE9D594CA82C19D542B3718219FDAACC307FBE652DB8373AF64AE56FF4DBC`
- V4/V5 contact comparison: `67F1C8C81BB04C6D0CE95CA9A57AF05D66CA7F5B1D1300E4447E72AD091F02DB`
