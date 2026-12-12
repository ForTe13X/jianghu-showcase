# V35 separate central moss-stone source

2026-09-25. **Retain the first generated native transparent source for placement review.** No second generation was needed. No runtime script, canonical blocker, actor position or action anchor was changed for this source task.

## Source and native style reference

PixelLab `create_object_pro_flash` produced [stone_cluster.png](stone_cluster.png), object `fd9963ca-187e-40b7-b4b5-d6009dda49ac`, job `3a505c3a-a9f4-4b6e-8dbf-df6d2a918e8e`, group `3500331f-2399-4349-89f8-631c7aa02c7d`, seed `260946`, one high-top-down direction at **128×128**. The PNG SHA-256 is `566CB972D43E5587C04923607CDF758EEE612775DAD190A008FCBD82F798EBF3`, 16,576 bytes. Alpha bounds are `(13,12)..(111,115)` exclusive: **98×103** visible pixels, 10,070 fully transparent pixels and zero partially transparent pixels. The PNG is unscaled, untrimmed and unpainted after generation.

[prepare_stone_reference.py](prepare_stone_reference.py) preserves a broad native crop `(304,212)..(452,372)` from the existing production `bamboo_wilderness_688x384.png` as [stone_context_reference.png](stone_context_reference.png). The actual style input, [stone_style_reference.png](stone_style_reference.png), is the native 128×128 crop `(312,236)..(440,364)`, chosen to fit the provider's 128×128 target canvas without resizing. The reference specifies cool dark stone, olive moss, small pixel clusters and the existing high three-quarter view. Its ground is reference context only.

[STONE_GENERATION_REQUEST.json](STONE_GENERATION_REQUEST.json) preserves the exact prompt and generation options. [STONE_SOURCE.json](STONE_SOURCE.json) and [stone_metrics.json](stone_metrics.json) record source/reference/contact hashes and dimensions.

## Native review

[stone_native_contact.png](stone_native_contact.png) shows the old native stone crop, the new transparent asset on a checker background, and the existing Chen Yu sprite at its real Encounter **24×36** display size. [stone_ground_contact.png](stone_ground_contact.png) places the new source without resizing beside that actor on a native crop of the final V34 ground. These are offline review plates, not gameplay screenshots.

The group has two taller uneven stones, a shorter central stone and two low broken front stones. Their rough side faces, chipped moss caps and varied heights read clearly beside the actor. The taller visible stone faces are approximately 50–60 pixels high; the complete group includes overlapping front/base stones, giving its larger 103px alpha height. The visible base is approximately 98px wide by 40–50px deep. It has no text, engraved symbols, carved figures, grass circle or opaque terrain slab. Small moss and gravel contacts remain close to the stone feet.

The new upper highlights are somewhat brighter than the old baked cluster. Retain the source as a separate layer, with final placement, surrounding shade, player occlusion and integration still to be reviewed in the real scene. Source acceptance does not approve the whole V35 camera or all neighboring terrain joins.

## Suggested placement only

The existing canonical central blocker is world `Rect2(1006,608,104,108)`, and the existing player spawn foot is `(978,691)`. Keep these and the existing action routes unchanged.

A candidate native art top-left of **world `(994,586)`**, with source sorting foot **`(64,108)`** / world **`(1058,694)`**, places the asset's alpha extent at world `(1007,598)..(1105,701)` and its visible lower contacts within the existing blocker's horizontal span. The leftmost visible stone remains about 29 logical pixels east of the spawn foot. This is an art-placement suggestion, not a new collider or a runtime traversal result. The existing blocker is deeper than the visible stone-contact band and remains authoritative; no collider may be inferred solely from the PNG.

This task performed no Godot run or runtime integration. Review both the player passing behind/in front of the tall stones and access to the existing action anchors before promoting the source into normal rendering.
