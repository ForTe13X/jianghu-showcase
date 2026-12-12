# A59 R1 independent source / export REFUTE

**PASS_BOUNDED_CHEN_SKILL_R1_SOURCE_AND_EXPORTS.** This is a technical contract/export/delta decision. It neither replaces independent R1 native visual review nor retroactively clears V1's pudao visual HOLD.

Frozen R1 source manifest: **`f1381c62ceea73574fac9733e157739dbcef6edf066dcfda760d1c37d0ddfdd6`**, **422 members / 5,022,305 bytes**. V1 remains `8aa3e33422f8ecdcb5f3ac8c1eeac79608f9ab12f6f3115dd52961996ee7ff76`. The unchanged independent contract manifest is `06c35fe250e096a4d43c2d7763665f87c6ac66280a1b1bf8c4794168c9c4a0ba`, with exact A54 HEAD/tree lineage preserved.

## Full R1 rerun

The reviewer copied its own frozen V1 decoder/validation tooling into this fresh lease and reran all gates against R1. Author code was never imported or executed, and no test was executed from or written into a frozen old directory. Tooling provenance is recorded in `TOOLING_REUSE.json`.

- **112 body + 28 FX bindings** and all seven exact skill/cue/actor maps, ordinals, original rectangles, pivots, fps, loop flags and export paths match the contract.
- **175 SVG/PNG pairs**, including strips, match exact RGBA after independently rasterizing **68,442 integer rectangles**. SVG geometry remains bounded and free of embedded/external raster elements.
- **231 PNGs / 342 decoded frames** were checked for valid PNG/APNG chunks, CRCs, sequences, bounds, binary alpha and the source palette. Bodies remain 48×48; FX remains 64×64.
- **35 source APNG cycles** have four distinct RGBA frames each, ordered exactly like the single PNGs and strips; delay is exactly **1/12 second**, duration **1/3 second**, **plays=1**.
- **Two four-frame overviews** have the same exact source clock and match their static timeline frames. All 35 nonoverlapping body/FX positions were independently inferred from source pixels, then checked in four phases each: **280 full source-tile placements**. Author placement/landmark fields were not used as the overview oracle.

The core run records **1,831 checks** (including 994 full-packet integrity/inventory checks) and rejects **33 actual semantic mutants**. `EXPORT_VERIFICATION.json`, `CHECKS.json` and `NEGATIVE_CASES.json` contain the results. These are source/export checks, not Godot or gameplay tests.

## Strict V1 → R1 delta

The independent comparison found **64 changed existing members, 357 byte-identical existing members, one added `REPAIR_DELTA.json`, and no removals**. It derived this set from actual file bytes, not the author's delta receipt.

Exactly **55 changed media files** are permitted and present:

- 16 pudao body PNGs and their 16 SVGs; all 16 PNGs have actual RGBA changes.
- Four pudao directional groups' eight strip PNG/SVG files and four APNGs.
- Eleven derived previews: the pudao body table, two animated overviews, four labelled timelines and four unlabelled timelines.

The other **96 body + 28 FX single PNGs and corresponding SVGs** are byte-identical to V1. All **31 unaffected groups' strips/SVGs/APNGs**, six other body tables, the FX all-frame table and FX background previews are also byte-identical. Non-media changes stay inside the explicitly checked metadata/recipe/document allowlist; palette, unchanged helper/export code and other members retain their original bytes where applicable.

For each changed overview frame, the reviewer reconstructed the expected full canvas from the V1 decoded frame by replacing only the four allowed pudao source tiles at independently inferred R1 positions, after confirming the V1 tile existed there. Every complete R1 RGBA canvas matches. The pudao 16-frame table was verified the same way after independently finding all 16 old source positions. **Labels, background and unrelated pixels are unchanged**, not merely visually similar.

`DELTA_VERIFICATION.json` records all paths and old/new hashes. The delta run adds **446 checks** and **seven actual mutants**: unexpected unrelated body/FX edits, reverted pudao, coincident grips, disconnected shaft draw, wrong grip interpolation and a preview background change. All were read back from disk and rejected by their corresponding semantic/delta gate. Combined coverage is **2,277 recorded checks and 40 actual mutants rejected**; detailed coverage above is more informative than the raw count.

## Source geometry, separate from readability

Static AST inspection verifies that the author takes `back` and `end` from one pudao shaft table and derives the hands using the same `along(t)` function at **0.60 and 0.30**. The same back-to-tip segment is stroked as one continuous shaft before hands are drawn. The FX function's AST is unchanged from V1.

Without running author functions, the reviewer separately computed all **16 facing/phase cases** using exact rational **3/5 and 3/10** interpolation and the west reflection `x=48-x`. Every calculated hand, shaft endpoint and weapon-tip coordinate matches the source landmarks. Both distinct hand centers are within the 48×48 tile and correspond to the expected actual skin/skin-dark pixels in the PNG. `SHAFT_GEOMETRY.json` records coordinates, hand distances and center colors.

This establishes source-coordinate consistency and pixel occupancy. It does **not** establish that the two hands, intervening handle, lever length or overall pose read clearly at native 1× scale. That judgment belongs to the separate native reviewer.

## Color, provenance and limits

The earlier color erratum remains explicit: my frozen A59 contract's “muted indigo robe” adjective was wrong for the adopted newer Chen identity. A56/A57 use **jade/青玉** (`#52786b`, `#7fa28c`, `#2f534f`) for the body; indigo `#48546b` is used for the carried sheath. R1 correctly preserves this jade continuity. `COLOR_ERRATUM.json` contains the old contract pin, actual reference pixel counts and static source evidence. No old packet was edited.

The source palette remains exactly A56's base plus seven current `SPATIAL_CUE_COLORS` accents, used as advisory aesthetic continuity. Static AST/import/read-site inspection found no bitmap-input decoder or dynamic author execution; actual reads concern activation/manifest metadata, output replay comparison and fonts. All declared source input pins were checked. This is evidence about the frozen recipes, not a proof of all historical author activity, legal originality or public distribution clearance.

Source 12 fps / 1/3-second cycles remain separate from normal 120 ms body/FX Tween playback and static snapshot selection. FX retains fixed target-marker-center placement with no facing rotation, mirroring, tracking or world travel. Direct inspection of the R1 labelled overview confirmed separated body-facing and FX columns and source/non-gameplay labelling. It contains no encounter layout, invented path or gameplay facts.

Both complete runs passed without failed checks. The core log retains a Pillow `Image.getdata` deprecation notice from reviewer tooling; no gate or decoded result was changed. R1, V1, the contract, selected identity/palette evidence and declared source input pins are rehashed at seal. No Godot, source/repository/Git/task writes, paid tools or successor work occurred. Runtime, gameplay, full four-reference aesthetic acceptance and Human Acceptance remain outside this PASS.

Handoff: `A59_CHEN_SKILL_R1_SOURCE_EXPORT_REFUTE_COMPLETE`. Freeze, report and stop.
