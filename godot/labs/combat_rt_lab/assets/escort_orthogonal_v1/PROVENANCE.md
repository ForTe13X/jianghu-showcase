# Escort orthogonal v1 production art

Thirteen independent reusable runtime PNGs authored on 2026-10-13 using the official PixelLab MCP `pixelart_workbench` exact drawing tool. These are original pixel decisions, not crops, traces or distortions of the concept or previous isometric art.

The owner's orthogonal, unrotated battle board request defines the projection. The whole-screen concepts in [the E: review packet](E:/Jianghu/design_review/indoor_orthogonal_20261013/README.md) precede this pack and guide materials/UI hierarchy only. This pack is a scoped prototype production kit; no separate owner art approval is claimed.

## Art contract

- Floor footprint: 64×64 square pixels, screen-aligned x/y axes; rows and columns are unrotated.
- Wood, stone and mud are full-bleed opaque low-contrast floor swatches. Engine grid lines remain separate.
- Pillar, cargo and ledger desk occupy one 64×64 canvas with transparent margins. Their shallow front faces communicate material/depth without rotating the footprint. Full canvas center (32,32) aligns with the cell center; do not treat the alpha bottom as an actor foot anchor.
- `stairs_x_up.png` is a 128×64 two-cell strip, lower west/left to upper east/right, with vertical riser bands. Anchor (64,32). Visual steps do not move either cell's screen center.
- `drain_void.png` is an opaque 64×64 north/south channel surface. Walkability and lightness endpoints are authored separately.
- `gallery_fascia.png` is an optional wood wall-face material, not a floor or additional walkable cell.
- Four transparent 24×24 martial symbols: blade, palm, short throwing blade and lightness boot. Anchor (12,12), no key labels or card numbers. Current/front highlight and stacking belong to UI state.
- Nearest filtering. Muted cedar, cool weathered stone, olive mud, dark ink and ivory/ochre accents. All alpha values are exactly 0 or 255.
- Geometry, reservations, collision, targeting, height and costs are not encoded in the image files.

The [manifest](manifest.json) records every native size, alpha bound, anchor, source drawing ID, PNG URL and SHA-256. [source_recipes.json](source_recipes.json) preserves the complete pixel decisions.

## Source and licence

Source: official PixelLab MCP original exact drawings, with no input/source image. The [generation packet](E:/Jianghu/art/indoor_orthogonal_20261013/generation_packet.json) preserves recipes, tool receipts, failed requests and rejected alternatives. Local E: PNG copies preserve downloaded output bytes; runtime PNGs are byte-identical.

The project's [PixelLab terms snapshot checked 2026-10-12](E:/Jianghu/art/indoor_orthogonal_20261013/pixellab_terms_snapshot_checked_20261012.txt) is retained. Its source is [PixelLab Terms of Service](https://www.pixellab.ai/termsofservice), last updated 2025-11-23. That snapshot's sections 1.3/3.3 permit creation use, modification and redistribution; section 4 requires [OpenRAIL-M](https://github.com/CompVis/stable-diffusion/blob/main/LICENSE) compliance. This is service-output provenance, not a CC0 claim or a new 2026-10-13 legal verification.

No character images were generated or modified by this pack. Inherited character provenance remains with the original files.

## Review and retained alternatives

Every accepted asset was visually inspected through PixelLab's 4×/6× preview; source PNG dimensions, binary alpha, clear transparent margins, palette counts and SHA-256 were checked independently after download. Blade/throwing-blade icons were differentiated by blade length/orientation and motion marks. Engine placement, native scale, seams with grid overlays, stairs/readability and character overlap require the native Godot review owned by the integration task.

Four initial Pixen candidates were rejected: wood/stone/mud were too busy or varied in lighting, and the pillar retained a rotated footprint. Pro Flash refinement did not start because the service reported no generations or credits remaining. The final kit uses the supported free exact drawing workflow. The first throwing-blade drawing also resembled the saber too closely and was replaced with a shorter horizontal symbol. Rejected PNGs and receipts remain under [E: rejected](E:/Jianghu/art/indoor_orthogonal_20261013/rejected/); none are runtime files.
