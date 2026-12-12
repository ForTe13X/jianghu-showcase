# Escort V21 north-canopy silhouette trial: rejected

Date: 2026-10-03. Standalone opt-in scene: `escort_region_candidate_v21.tscn`, derived from V19. The normal Escort map, approved 688×384 yard painting, blockers, actors, interactions, game state and RNG code were not changed. No PixelLab call was made.

## Trial and evidence

V20 showed that replacing the top soil with grass exposed a straight grass-to-painted-sky cut. V21 kept the V19 ground and yard shader, then instanced eight copies of the existing Escort roadside-tree sprite as an upper canopy layer. A candidate-only shader fades each sprite below its foliage so trunks do not cover the buildings. The middle is left open for the main roof. The foliage layer adds no collision or interaction.

Aligned native Godot Movie Maker stills at 1280×720 are [V19 north edge](escort_macro_candidate_v19_north.png) and [V21 north edge](escort_macro_candidate_v21_north.png). The [V21 yard camera](escort_macro_candidate_v21_yard.png) and [whole map](escort_macro_candidate_v21_full.png) show the same layer at wider scales. All four eight-frame captures exited 0 with no logged Godot errors.

## Verdict

**Reject V21 before gameplay capture.** The reused canopies make two nearly level, repeated bands. At whole-map scale they sit as separate strips above the compound rather than one forest mass connected to the western shelterbelt. The brown horizontal strip persists over the central roof gap, and the yard still reads as a rectangular image. At the focused camera, the repeated silhouette draws more attention to the seam. The approved roof and action area remain visible, but the visual gate does not pass; another movement video would not resolve it.

V19 remains the better opt-in ground-ownership diagnostic, and V12 remains the Escort candidate with documented outer-route gameplay. The next north-edge treatment should extend the environmental background behind the approved roof and walls at native scale, with irregular forest depth tied into the existing western belt. Review a representative north contact and whole-map silhouette together before applying more foliage or adding furniture. Any image edit must preserve the existing building and actor pixels outside its mask.
