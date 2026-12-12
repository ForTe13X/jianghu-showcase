# Qinghe Town deterministic art capsule

## Scope and provenance

This is an asset-only handoff for `QINGHE-TOWN-ART-P0-1B-DETERMINISTIC-SALVAGE`.
It contains no scene, code integration, IDs, gameplay facts, or acceptance claim.

The built-in image generator produced two source candidates, then failed on three corrected
NPC/props requests (connection/network errors).  No API fallback was used.  The retained town
source was cropped and nearest-neighbour resized; the candidate Chen Yu sheet was **rejected**:
it is `1086x1448`, so its width is not divisible by four and cannot make a strict equal-cell
4x4 sheet without uneven cropping.  All selected actor and prop outputs are original,
deterministic integer-pixel art from `generate_qinghe_town_assets.py`.

Reproduction command (from repository root, with Pillow available):

```text
python godot/labs/skeleton_lab/assets/qinghe_town/generate_qinghe_town_assets.py
```

The Codex bundled Python executable was used in this recovery. The generator writes only this
folder and checks output sizes, RGBA alpha, non-empty every sprite cell, and palette-only pixels
for the generated sheets/atlas.

## Palette and import

Palette: outline `#1c2228`, ink `#40352c`, indigo `#263b59`, indigo-light `#496887`, jade
`#4f8878`, clay `#a95242`, sand `#c6a66d`, wood `#77523a`, gold `#e5b856`, cream `#f2d8a0`,
skin `#d79a70`, grey `#77818a`, white `#d7dfd2`.

Import with nearest-neighbour filtering, no mipmaps, and integer scaling only. The background is
opaque RGB; sheets and atlas are straight RGBA with real alpha. The recommended actor pivot is
the bottom-centre of each cell `(16, 44)`; use the lower 12 pixels as the visual feet/collision
silhouette, not the full robe width. Interaction anchors are described below and are visual-only.

## Files

| File | Dimensions / grid | SHA-256 | Notes |
| --- | --- | --- | --- |
| `qinghe_town_background_640x360.png` | 640x360 | `2a282351157a44713d4f11fde59a6a62c0c4c11467fd2218a0ad63b765cec745` | Source crop `(36,20)-(1636,920)` from 1672x941, 0.4x nearest resize. Central street is the readable lane; buildings/walls are silhouettes only. |
| `chen_yu_sheet.png` | 128x192, 4x4 cells of 32x48 | `eda06a90431c8a8907548fc488c11921aab00d86f9491bbec75c8b79def71ac9` | Chen Yu deterministic replacement. |
| `a_he_sheet.png` | 128x192, 4x4 cells of 32x48 | `4889e32e25e0ec7fd5bdb2614c01cb30d698705f4015758b9ab8025def16cf00` | `lore.person.qinghe.a_he` / 阿禾: tea-shed operator only; fourth column serves tea. |
| `lu_qing_sheet.png` | 128x192, 4x4 cells of 32x48 | `0308807643b871e48252e7ff84dc7c893c6d046491f57b53b6e24e2788a45faf` | `lore.person.qinghe.lu_qing` / 陆青: junior Six Doors constable; fourth column patrol/public-notice pose. |
| `lin_wan_sheet.png` | 128x192, 4x4 cells of 32x48 | `d276f4fabe8e25563f77b3dfebdfea07d82519dd967a8b8b9bf60738290a3e9c` | `lore.person.qinghe.lin_wan` / 林晚: medicine-hut healer; fourth column medicine-sorting/weighing pose. |
| `rival_sheet.png` | 128x192, 4x4 cells of 32x48 | `4661fb6eb573949e1b5e5886e6ec26ccdcec3439042642de351e7482d92ccca8` | `npc.qinghe.rival` / 校场对手: anonymous open-yard practice rival; fourth column practice-blade pose. |
| `qinghe_props_vfx_atlas.png` | 160x128, 5x4 cells of 32x32 | `22598a448f891f2d4a02f169993280abf5aecceeef0c46dbcd89558d8ada0363` | RGBA props/VFX. |
| `composite_preview.png` | 640x360 | `52808ad1bf22530aa6aa8792d9fc0b6651fa3d347e13c6591e04785490faaf58` | Art QA placement only; not a gameplay screenshot or acceptance evidence. |

All sprite sheets share semantic rows: `down`, `left`, `right`, `up`; columns: `idle`, `walk_1`,
`walk_2`, `role_work`.  The fourth column is an optional role pose, never a substitute for the
three movement frames.  Suggested collision footprint per actor: 12x8 pixels centred at the
bottom pivot.

Props/VFX atlas semantic order, row-major: tea table, kettle, tea tokens, market stall,
baskets/grain; public-office gate, blank public-notice wall, town gate/wall, cart, lantern;
training post, dust, interaction glow, impact spark, cloth roll; crate, sacks, tea-shed closing
cloth, blank road marker, reserved transparent cell. Suggested anchors: props bottom centre;
glow/spark centre; dust bottom centre. No cell contains readable text, case material, criminal
claims, or hidden-world content.

## Source candidates and limitations

| Source | SHA-256 | Disposition |
| --- | --- | --- |
| `qinghe_town_background_source.png` (1672x941) | `b470a6e143d84024777fbf36f838a2a96a7ba01f3dd4ac340885a20ace693544` | Retained as source only; normalized output listed above. |
| `chen_yu_sheet_source.png` (1086x1448 RGBA) | `1891a294d0ff302ac6fd4d5c90cc998b29862c6747afd70db95301e395b7a9f9` | Rejected as runtime sheet: non-divisible 4-column source width and irregular pseudo-pixel cells. |

The background source itself is image-generated provenance, while all replacement characters and
props are procedural original art. The original handoff was asset-only; runtime integration, collision,
input, interaction, battle and save verification are recorded in
`reports/qinghe_living_town_playtest_validation.md`. Screenshot capture, polished presentation, visual
acceptance and HUMAN_ACCEPTANCE remain **NOT_RUN**.
