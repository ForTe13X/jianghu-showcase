# Bamboo layered presentation integration

## Status and boundary

`labs/skeleton_lab/encounter_layered_region.gd` is an inactive presentation helper.
This change adds no call site and changes no existing screen, scene, tour, template,
Main transaction, state, save, or RNG authority. V36 ground is still being repaired;
the helper's existence does not admit that art into normal runtime.

The implementation was checked against the current
`labs/skeleton_lab/screens/encounter_tile_screen.gd` and `.tscn`, plus the V35 tour.
No Godot process, runtime test, or screenshot was run for this helper in isolation.

## Imported descriptor

The intended production directory is
`res://labs/skeleton_lab/assets/bamboo_pass_v1/`. Copy accepted native PNGs there
without resampling and make `objects.json` reference those production resources.
Preserve the generation/source manifests separately. The helper does not read PNG
pixels or construct `ImageTexture` resources at runtime.

`descriptor_from_manifest(manifest, imported_ground, base_dir)` converts the
existing V35 JSON geometry into the following validated descriptor. Missing
resources or malformed geometry produce an empty dictionary.

- `ground`: an imported `Texture2D`.
- `ground_origin`, `ground_size`: `Vector2`; size must match the imported texture.
- `ownership_core`: `Rect2`, entirely inside the ground bounds.
- `objects`: dictionaries with unique `name`, imported `texture`,
  `world_top_left`, `world_foot`, and `world_footprints: Array[Rect2]`.

Current geometry is ground `(358,288)` / `1042×512`, ownership core
`Rect2(390,320,978,448)`, and the 14 native V35 objects with their 17 bases.
New object textures stay at native size. Their declared feet determine depth;
their independently declared bases determine collision.

## Screen integration order

1. Keep the normal template validation and reset. Build terrain, backdrop, biome
   props, nature, actors, and actions as today.
2. For Bamboo only, create `SkeletonEncounterLayeredRegion` and call
   `attach(self, descriptor)`. The helper adds itself to `_world_root`; do not
   add it beforehand. On failure, retain the original presentation, report
   `last_error`, and free the unattached helper. Attachment preflight finishes
   before any visual or collision mutation.
3. **Restore `_requested_position` only after final blockers have been built.**
   Move the existing request-position check from its early position in
   `_apply_template` to this point. Keep the existing finite/walkability guard.
4. Call normal `_sync_player()`, then the helper's `sync()`. Continue to call
   `sync()` after accepted movement, player frame changes, and actor advancement
   / awareness updates. Calls made directly through `try_move()` and
   `advance_actors()` need the same synchronization as `_process()`.

The helper is attached once per new Encounter screen. Main's existing narrative
or resource return creates another screen and therefore another helper. No
re-attachment, template mutation, or save-backed presentation state is needed.

## Ownership and depth

All legacy prop and nature views use ground contact
`position + size * Vector2(0.5, 0.93)` for ownership. A contact outside the core
retains the **whole** view even when its canopy overlaps the replacement ground.
Contacts inside the core retire the whole view. Do not return to V35's image-rect
intersection test: it removes outside trunks merely because their canopy crosses
the core boundary.

One retained-prop selection drives both views and collision. The helper removes
all old district/prop bases, calls the existing `_add_prop_blocker(kind, position,
size)` once for each retained prop, appends new native-object bases, and removes
exact duplicate rectangles. Nature has no collision. It refuses attachment unless
the entire old backdrop and every old district base fit inside the ownership core.

The new ground is after `Shade`. One common depth root then sorts **all** retained
world prop/nature views, new objects, the player, and NPC views by ground contact.
Actions remain above it. Original actor and player nodes remain the animation,
patrol, proximity, position, and tint authorities. Proxies share the same texture
resources (including their mutable `AtlasTexture` objects) and copy their current
placement, flips, and modulation. The player shadow remains at its original size
under the foot carrier, so the player's 0.75 texture scale cannot shrink it.

Legacy scenery originally appeared before `Shade`. Its after-shade proxies alone
use `COLOR.rgb = mix(COLOR.rgb, previous_shade.rgb, previous_shade.a)` and preserve
alpha. The uniform is the current Shade color including its modulation:
`Color(0.018,0.022,0.017,0.12)` in the current scene. This applies the shade after
texture/source modulation and retains its small RGB addition. New artwork and
actors do not receive that material. Rendered equivalence still needs capture
verification; copying `modulate` or multiplying by 0.88 alone would omit the RGB
addition.

## Required admission evidence

- Compile the helper and integrated screen through Godot MCP Pro. Check imported
  textures, all retained boundary props, common depth ordering, correct shadow
  size, marker placement, and the repaired ground joins in the real renderer.
- Inspect `report()` for retained/retired prop and nature counts, object count,
  and final blocker count. Compare the actual retained visuals and bases; counts
  alone do not establish ownership correctness.
- Enter from the normal World screen, walk the west connector and both north/south
  joins, push a pavilion post, and walk the open front gap.
- Dispatch real **E** narrative from pavilion foot **`(1166,508)`**, corresponding
  to requested player top-left **`(1154,475)`**. Verify the new Main-created screen
  keeps that position using the final layered blockers, preserves canonical state
  and the saved state, and shows the authored stone-pavilion receipt. This point
  lies within the obsolete baked pavilion blocker, so testing it detects an early
  request-position check that would incorrectly fall back to spawn.
- Exercise canonical forage and check the resulting state/receipt/save. Capture
  screenshots and MP4 for the normal integration. Keep observational visual
  acceptance separate from canonical logic checks and broader regression scope.

Ground repair and these integration checks remain admission gates.
