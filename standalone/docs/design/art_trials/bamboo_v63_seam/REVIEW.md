# V63 bounded Bamboo terrain seam trial

This is a candidate-only PixelLab inpaint, following `D:/Documents/Dev/pixellab/COOKBOOK.md` recipe 10. The source is a native-scale 640×360 Godot camera centered at world `(710,500)` with V7 roads and ground visible, while props, actors, and vegetation objects are hidden. `seam_input_512x360.png` crops that image from screen x=128..640; its world top left is `(518,320)`.

`seam_mask_512x360.png` is an L-shaped, 42,303-pixel mask around the west vertical and north horizontal district contacts, including the west road join. The source outside the mask is intended to remain pixel-identical. The prompt asks for a terrain-only shaded-moss/road transition at existing scale, with no objects or new route branches.

The first PixelLab `inpaint_image` job `14664c43-cde9-4c15-b9ff-a72de0e929eb` (gallery asset `ac2fa8fc-8896-5907-a518-641fc5958281`, seed `260964`) completed, but it used `no_background=true` on an opaque terrain input. Its returned PNG contains transparent gaps and changed 34,183 pixels outside the mask. This fails the preservation gate. The output is kept as `pixellab_seam_result_transparent_rejected.png`, with its unusable overlay separately named `seam_overlay_transparent_rejected.png`.

The corrected opaque retry is PixelLab job `1c9dec7f-25c9-497d-b268-560eea4c79d1`, gallery asset `d35b9b98-3edf-5a63-ad46-f703bcbce4f8`, seed `260965`, `crop_to_mask=true`, with background handling omitted so PixelLab auto-detected the opaque input. Its PNG SHA-256 is `74AE107566E6A2A1A2C851B658EA02C50CD50B0E9F390362B66CFC0D92D243C4`. `compose_seam.py` found **41,890 changed pixels inside the 42,303-pixel mask, zero changed pixels outside its 142,017 unmasked pixels, and zero transparent pixels**. The extracted terrain-only overlay SHA-256 is `FF3EFC566089FA657604E31C5F73D8635F642B0A7725CEFD6A3F7D5494E7B3CC`.

Godot MCP Pro was connected to the standalone project, rescanned the imported PNG, and compiled the V63 preview and V7 route scripts. The prop-layer `seam_preview_v63.png` (SHA-256 `3BFBE07D724CC3BACB30FC69B9491B52EC759414ABAFCF6DACE97CF382EDC9FA`) shows a more organic west contact. A Main-host ordinary-input run with this overlay completed 46 inner and 42 return samples with unchanged canonical state hash and world RNG. Its 436-frame/14.53-second H.264 MP4 is `west_loop_v63.mp4` (SHA-256 `9840DEB0CED7BB52F816B1B4A7B3FB1B63889610BB459336A1421062EFCD5764`).

**Visual decision: local improvement, not district acceptance.** The 4-second gameplay frame shows the west road joined without a rectangular texture cut, though the road shoulder becomes broader and stonier. The 10-second frame still shows a hard lower district rectangle beyond this mask's world y=680 boundary. V64 maps that southern contact with the V63 overlay included as context. No normal Bamboo scene was edited.

No normal Bamboo scene was edited for V63.
