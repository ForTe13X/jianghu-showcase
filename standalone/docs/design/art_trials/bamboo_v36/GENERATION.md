# Bamboo V36 seam repair

2026-09-26 continuation: prior work produced two native returns and the V35
evidence package. The interrupted merge had not executed. Current assembly uses
`repair_seams.py`, pasting ONLY each job's binary mask into the current base;
stale crop context cannot overwrite other repairs. All 44,106 road pixels stay
identical. The outer 32px ring and V34 interior above halo y352 stay exact;
the southern 40px of the former retained V34 interior is explicitly reopened.

This revision retains the V35 asset/evidence snapshot. It changes only native
ground pixels inside documented masks. Object positions, road ownership,
collision footprints, actor motion and canonical actions remain V35's.

## South-west job

- Tool: PixelLab `inpaint_image`, opaque output, `crop_to_mask: true`.
- Native input/mask: `south_west_input.png`, `south_west_mask.png`, 512×256.
- Job: `739da8de-4fb1-4a18-af0b-d756ddb58fa3`.
- Asset: `fa0ac478-17bf-5138-858d-84c5b7601094` (pending at submission).
- Seed: `260957`.

Prompt:

> Repair ONLY white-mask pixels in this native pixel-art forest ground. Replace the straight horizontal boundary above the bottom 32-pixel reference strip with a coherent irregular natural material transition. Continue the exact small moss flecks, short leaf litter and tiny muted olive-gray pebble pattern from the bottom and left reference ground UPWARD into the masked area. Near the bottom boundary match its brightness, fine-grained detail density and scale seamlessly. Within the upper part of the mask gradually break the darker coarse forest floor into interlocking irregular moss patches and fine ground detail; no straight line, rectangular patch or new border. Keep it FLAT low-contrast traversable ground. Existing open muted gray earth above remains open. Do not add trees, tall plants, roots, paths, stones as objects, water, structures, shadows of buildings, platforms, text, outlines or UI. No blur, smooth gradient, transparency, vignette or antialiasing. Crisp sparse hand-clustered native pixel detail, historical Chinese bamboo forest palette, no size changes. Everything outside the mask stays pixel-identical.

Generation is not visual acceptance. Inspect source seams, merge only owned
pixels, restore the unchanged native road pixels, then review the same live tour.

## East and north/south caps job

- Tool: PixelLab `inpaint_image`, opaque output, `crop_to_mask: true`.
- Native input/mask: `east_input.png`, `east_mask.png`, 512×512.
- Job: `3db6dfc5-3a44-46c9-a3ba-836ff6f4ed00`.
- Asset: `455c6b38-911e-5781-a9bc-a832980f14eb` (pending at submission).
- Seed: `260958`.

Prompt:

> Repair the masked EAST edge and NORTH/SOUTH corners of this flat bamboo-forest ground. Eliminate the straight vertical seam inside the right side and straight horizontal top/bottom material cuts. Extend the exact fine-grained muted slate-olive moss and scattered tiny leaf-litter pixel texture visible in the unmasked outer strips naturally INWARD across the mask. Match brightness, pixel cluster size and detail density at all outer boundaries perfectly. Break the coarse dark inner material into irregular islands of fine moss and quiet soil so it meets neighboring ground without any straight border. Keep gray clearing open and flat, dark subdued historical Chinese woodland palette. No trees, shrubs, tall foliage, roots, water, terrain slabs, new paths, large rocks, structures, fences, shadows of objects, text or UI. Use crisp native pixels and sparse natural clusters, no blurry/airbrushed gradient, transparency, vignette or antialiasing. The white mask is editing permission, NOT a shape to outline. Everything outside white mask must stay pixel-identical.

South-west and east returns completed and were saved in PixelLab. Source review
finds the southern fine-moss transition and east vertical boundary improved.
The east return introduces a pale northern notch ending in a straight line;
this intermediate result is not accepted as a final source.

## Southern middle job

- Tool/settings: regular PixelLab inpaint, opaque, crop to mask.
- Input/mask: `south_east_input.png`, `south_east_mask.png`, 512×256.
- Job: `cc88e660-65b5-4839-8c8d-f411f2c1abe8`.
- Asset: `ca8ab4e2-4ee1-5aaa-a0b9-ce55ff947398`.
- Seed: `260959`.

> Flat native pixel-art forest ground seam repair. Replace ONLY the masked lower strip with irregular shaded moss, tiny leaf litter and sparse pebble specks. Exactly continue the fine olive-gray mottled moss texture from the unmasked bottom32px and left32px upward into the mask, so there is NO horizontal material cut. Match brightness and fine pixel density at the bottom boundary. Near the irregular upper mask border dissolve the larger dark patches into small moss clusters and quiet worn forest soil. Keep top gray clearing open, no new objects, trees, shrubs, roots, walls, large stones, new roads, water, text, buildings, terrain slab, vignette, blur or antialiasing. Crisp pixels, subdued slate olive palette. Do not outline the mask. Preserve unmasked pixels exactly.

## Northern notch correction

- Tool/settings: regular PixelLab inpaint, opaque, crop to mask.
- Input/mask: `north_input.png`, `north_mask.png`, 370×192.
- Job: `cfae1312-f6b0-48b9-8b65-285f0680303a`.
- Asset: `e566fc43-1774-5b10-9d00-942eda764040`.
- Seed: `260960`.

> Replace ALL pale gray dirt and orange specks inside the white mask with quiet olive-gray moss forest floor. This is flat ground texture, NOT a clearing or road. Continue the exact fine-grained dark olive moss and tiny muted leaf-litter texture from the upper32px border downward across the mask, smoothly in MATERIAL using irregular crisp pixel patches. Match boundary brightness and detail density. Remove the artificial straight horizontal division at y64 by extending the same moss texture across it. No pale dirt strip or clearing at all inside the mask, no new roads, roots, tree silhouettes, plants, shrubs, rocks as objects, water, props, text, buildings, grids, borders or UI. Keep native sharp pixel clusters without blur or color gradients. All unmasked pixels stay identical.

All four jobs completed and were saved. The north correction is **rejected**:
it creates a lighter, flat patch with the mask silhouette visible in its edge.
Its return and temporary merge report remain for provenance, but final assembly
excludes its pixels.

## Native boundary finish

`native_boundary_finish.py` rebuilds from the three useful southern/eastern
returns, then selects exact same-coordinate pixels from V35's
`runtime_shaded_context.png` under a curved binary ownership mask. That context
is the existing native PixelLab terrain atlas and its existing display shade.
This finishes the northern transition and removes an unsolicited east-edge dirt
spur from the east return. It does not resample, repaint, recolor or alpha-blend
any source. The source image hash, 62,306 owned pixels, 60,592 changed pixels,
and retained 44,106 road pixels are recorded in `native_boundary_finish.json`.
The outer 32px ring and upper V34 interior stay byte-identical.

Source review: the straight north/east cuts and northern pale notch are removed;
the southern material changes follow moss/soil shapes. The assembled ground is
retained for live comparison with the unchanged V35 objects and route. The old
outer ground still repeats, and source review alone does not establish runtime
collision, joins, production admission or all-region completion.
