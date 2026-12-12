# Cliff lower south ground, V38–V40

2026-10-02. **V40 is an opt-in visual review candidate, not admitted runtime art.** V19 remains the playable Cliff candidate. The normal Cliff map and its collision, action anchors, canonical state and RNG are unchanged.

## Cookbook method and scale

`D:/Documents/Dev/pixellab/COOKBOOK.md` recipes 10 and 11 call for a contextual, masked terrain edit at the game's native scale, followed by separate checks of the in-game composition and gameplay. Godot's 640×360 logical viewport stretches to 1280×720 physical output. V24–V32 used physical screenshot pixels, making their edits finer than world pixels. V38 takes a 1280×720 V19 camera capture centered at world `(1250,1040)`, reduces it by nearest neighbor to 640×360, and crops a **512×360 logical/world-pixel** context at world `(994,860)`. The source is `cliff_lower_south_context_v38.png`.

`build_logical_ground_mask_v38.py` creates a wavy lower-landing mask, roughly crop x14–498 and y109–283. It leaves the stump, lantern, cliff rim and outside context protected. PixelLab classic inpaint job `c88fce86-a814-4f6e-a4b3-c628ef4647e0`, gallery asset `fa7d2abe-e7b8-5bb4-ba87-eb12618000eb`, produced `cliff_lower_south_inpaint_v38_raw.png`. Exact RGBA comparison against the source gives 84,245 changed pixels inside the 84,391-pixel mask and **zero changes outside**. The raw edit trades the lower landing's repeated slabs for smaller, varied stones, a worn middle path and a narrower scree shoulder.

`build_logical_ground_overlay_v39.py` fades the edited pixels with a 5px Gaussian mask and mounts them at 1:1 world scale in an independent `Sprite2D` PackedScene at `(994,860)`, z=-11. The eight-frame south, logical and full Godot Movie Maker captures are static visual reviews, not gameplay. The native south view shows much better stone scale than V37 but a visible near-horizontal join below the props. The whole-region view still has V19's repeated paving beyond the edit, a hard front edge and large empty margins.

V40 changes only the alpha fade to 28px and retains the same PixelLab source and scene position. Godot successfully imported it and rendered eight-frame south and whole-region review AVIs; both extracted PNGs were inspected. The wider transition softens the lower landing join but does not resolve the front silhouette, repeated stones elsewhere, upper cap or empty region. V40 needs a coherent whole-shelf material/contact design and its own movement, collision and E-action run before it can replace V19. There is **no V40 gameplay MP4 or interaction acceptance claim**.

| File | SHA-256 |
| --- | --- |
| `cliff_lower_south_context_v38.png` | `8DE2E972CB5EC75096C16AD358776A661454875156EFE5C3EC5A7A0F91EE7B35` |
| `cliff_lower_south_mask_v38.png` | `CE53A38995B0B1CECD2BD5B85B1CA19AD30E20AABF8618C8AA38AB3ED1BB8C53` |
| `cliff_lower_south_inpaint_v38_raw.png` | `BFA2558612DDC13BD54A544D7ADBE953C78CC80638AFCDDAE7DEC394B61A0273` |
| `cliff_lower_south_overlay_v39.png` | `489469AF7E954C6C0583D753DD209C35B8F686C5E5427E9ED427C61A18B6AF70` |
| `cliff_lower_south_overlay_v40.png` | `68A1C261FF9AD1F92D5B63C8C3442EF79CC596DDC1AE9BDF59809C213A0CB9EF` |
| `cliff_ground_v40_south.png` | `B0B6786A97C74906975D72F3565F1317E29E88099A00308C1F96690BA47652AB` |
| `cliff_ground_v40_full.png` | `A134D4C2BA3BA94D08843FDDEC5909400406D0257A191DF7636FF6C7A7E49208` |
