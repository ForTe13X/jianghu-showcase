# PixelLab art provenance

Existing Qinghe buildings, actors, trees, town furniture, and teahouse room PNGs were copied unchanged from the source project's `labs/skeleton_lab/assets` tree. Their source IDs and digests remain in `qinghe_town_v3/ASSET_MANIFEST.md` and `qinghe_teahouse_room_runtime_v1/PROVENANCE.md`.

Two transparent production objects were generated for this standalone scene with PixelLab `create_object_pro_flash` on 2026-09-24. Both use a high top-down view, 96x96 source canvas, one direction, and native nearest filtering. The generated PNGs have transparent backgrounds and were reviewed beside the 24x36 visible actor before integration.

| Runtime PNG | PixelLab object ID | SHA-256 | Alpha bounds (96x96 canvas) |
| --- | --- | --- | --- |
| `assets/tea_cart.png` | `2806017a-bedf-4ee5-82ce-4358d243ab65` | `eef4464f4b0208ce42e78745115a5c77c083542b3a26921d148f6e16e1359ffd` | `(19,13)..(75,82)` |
| `assets/herb_display.png` | `090d5466-1602-4cfc-a072-ff3c47104314` | `8da7e6d841861365f1986281dd7e837406f0148ae8b15c2985affb441f46aebd` | `(11,5)..(85,84)` |

The cart has a teapot, cups, wheels, and dark wooden body. The herb display has separate jars, drawers, and drying bundles. Both are separate props with small collision footprints and local E interactions. The street ground is code drawn; no design blueprint is used as a runtime image.
