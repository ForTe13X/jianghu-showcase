# Build workspace v1 production icon provenance

These are original pixel drawings authored with the official PixelLab `pixelart_workbench` / pixel-tools `draw` operation on transparent canvases. They are not image-generation-model output, TLBB artwork, concept-image crops or third-party game assets.

- Representative drawing: `975a4e41-836a-4115-a376-e1c2d3ac4cce`, original32×32 sword, visually reviewed before pack creation.
- Production drawing: `88c0d638-795e-41a9-8631-3ce6282916fd`, original256×256 sheet of64regular32px cells. Provider response, full recipes, source PNG and index retained at `E:/Jianghu/art/build_workspace_20261015/`.
- Source sheet SHA256: `15e012682ebb3b50e5048ba1b7842432889f274a3323252fcc83aec2babb8147`.
- Runtime manifest SHA256 at creation: `a775f2eb292b89171dd8c466f276d200e219b32a66175bc7a0e4a0924035ab3c`.
- Extraction: `split_icons.py` on E performs only lossless32×32 cell crops. `split_receipt_v1.json` confirms all64pixel-equal crops, binary alpha0/255 and clear outer edges. No resampling, interpolation, neighboring fragments or source inputs.
- Actual visual inspection: full sheet and representative; then native32px Qingzhu cloak, Shouxi mindlaw book and Huqi shield. Root separately inspected the representative and sheet. Native full-workspace layout and controller evidence remain separate Root engine work.

Palette: ink `#171c1b`, dark `#2b3431`, steel `#657776`, silver `#bdc9bd`, ivory `#e8ddbc`, brass `#a8874d`, wood `#73533c`, jade `#4d816d`, jade-light `#91aa7f`, cinnabar `#874c39`, cloth `#505c54`.

Motifs are deliberately reused across empty slots/basic gear/set variants; no claim is made that every item has unique art. `manifest.json` records each visual key, exact filename/hash, source cell, alpha bounds, motif and palette variant. Display names, stable instance IDs and variant/affix labels distinguish ownership and options. Unknown semantic content does not receive a fabricated mapping.

## Retained terms, not a fresh legal check

The actual PixelLab terms snapshot checked2026-10-12, showing last-updated2025-11-23, is retained at `E:/Jianghu/art/build_workspace_20261015/pixellab_terms_snapshot_checked_20261012.txt`. Its exact hash is in the runtime manifest. It states ownership/commercial usage and tool-output distribution rights together with its model-training restriction and Open RAIL-M reference. This pack does not relabel provider terms as CC0 or a repository-wide licence. The dated snapshot is not a claim that current terms were freshly verified in this implementation turn.

The existing Chen Yu sprite and Fusion Pixel font are reused by reference, not copied into this pack. Their own existing provenance/OFL files remain authoritative. Code-native panel/focus geometry is original project code.
