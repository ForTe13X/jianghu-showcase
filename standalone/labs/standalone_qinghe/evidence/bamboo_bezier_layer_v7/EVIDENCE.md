# V7 west loop and district contact

This is an isolated candidate composed from PackedScene bamboo masses, layered Bézier road/forest surfaces, and the V62 PixelLab terrain-only district image. The normal `bamboo_pass.tscn` art was not changed.

The world-space connector in `docs/design/QINGHE_BAMBOO_MACRO_ROUTE_V7.json` begins near the district west entrance `(680,608)`, curves through the western forest, and joins the existing west branch near `(510,944)`. The static checker reports all six candidate routes clear for player, 48 px ribbon, and 24 px road core against 50 listed blockers; this is a diagnostic, not a physics proof.

`capture_bamboo_west_loop_v7.tscn` mounted the candidate on the normal Main-host Encounter and drove the player with ordinary directional input. The actor reached 46 inner-loop samples and 42 return samples. Godot exited 0 and reported canonical state hash and world RNG unchanged. `west_loop_v7.mp4` is the Godot Movie Maker run encoded as H.264, 1280×720, 436 frames at 30 FPS, 14.533 seconds; SHA-256 `2FF3A792497BEB7AB2771851A61B46EEA744F563F7508A6A14F49D146BD43FD0`. Still frames at 4 and 10 seconds are `loop_frame_04.png` and `loop_frame_10.png`. The video proves this specific movement loop, not interaction, all entrances, or visual acceptance.

`macro_preview_v7.png` (SHA-256 `14861B350740917405E4D1DA3EF8A54C36EB4FB5899F34C081351E317DBE4D5F`) and `west_contact_v7.png` (SHA-256 `29A7401D84EDCB8A0DC7DC5B8C009C88CCF2FB30B69A548ADCF1820AF11361A9`) show the topology and local contact. In the moving recording the district's west ground edge remains a straight vertical color/texture break; a horizontal rectangular break is visible north of the lower road. The road also has a small offset at the west contact. **Visual gate fails; keep candidate isolated.**

The workflow follows PixelLab cookbook guidance: geometry before detail; object assets separate from inpainted terrain; inspect actual scale and motion; validate collision separately. Next is a bounded ground-only seam pass with exact outside-mask comparison, then another camera capture. Do not add furniture or prop detail until the shared terrain contact reads as one place.
