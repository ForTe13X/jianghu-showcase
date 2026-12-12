# Active UI font sources

Original, unmodified Google Fonts files pinned to repository `google/fonts`, commit `47d54ca1ebb14fd864695f1d39dc734f39017c33`.

| Local file | Upstream file | Git blob | SHA256 |
| --- | --- | --- | --- |
| NotoSansSC-Variable.ttf | ofl/notosanssc/NotoSansSC[wght].ttf | fb0637bafbcd804fe32152370a1225990745b4bc | a3041811a78c361b1de50f953c805e0244951c21c5bd412f7232ef0d899af0da |
| NotoSerifSC-Variable.ttf | ofl/notoserifsc/NotoSerifSC[wght].ttf | eab063faf229160a52d3760f5555150e4eb9e5bf | 050080d9255a86808f2945bffac582b31ef32bc36411ce29563b4961670c66f9 |

Original license texts are bundled as `NotoSansSC-OFL.txt` and `NotoSerifSC-OFL.txt`. Original metadata and download receipts are retained on E under `design_review/compact_world_context_20261019_v1`. No glyph subsetting, outline conversion, font metadata editing or system-font dependency is introduced.

`../jianghu_body.tres` selects Sans weight450 for controls; `../jianghu_title.tres` selects Serif weight600 for short headings. These are Godot variation resources, not modified font binaries. Base font display names may retain the upstream variable-font default style (Thin/ExtraLight); the declared OpenType axis selects the actual role weight. Import uses grayscale antialiasing, light hinting and automatic oversampling, with system fallback disabled and no implicit fallback family.

The old Fusion Pixel font and its original licenses remain unchanged for explicit legacy report columns. Current UI layout uses actual shaped widths and heights rather than the historical 2:1 report grid. Glyph availability and font imports do not establish visual acceptance; actual Godot UI captures are required.
