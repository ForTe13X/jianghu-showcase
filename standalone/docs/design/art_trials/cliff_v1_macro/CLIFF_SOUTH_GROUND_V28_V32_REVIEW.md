# Cliff scree shoulder extension, V28–V32

2026-10-02. **Decision:** isolated art study. V19 remains the playable opt-in Cliff candidate; the normal Cliff map is unchanged.

V28 used PixelLab Pro Flash job `d3453ea7-415f-4d99-a008-7edf847c7e81` to inpaint the **256×256 physical capture** section immediately right of V24. These physical pixels cover only 128×128 logical/world pixels in Godot's 2× output; the earlier “native” wording was incorrect. The 512×256 physical context image supplied V24 on the left and the untouched V19 camera section on the right. Exact RGBA comparison found **51,018 changed pixels inside the right mask and zero outside**.

The V28 pair retained a straight vertical join. V29 used job `cd17aabc-e682-40c3-942d-a9eef396c28e` on a 256×256 central crop, with a narrow seam mask; it changed **11,302 pixels inside and zero outside**. V30 added measured per-channel palette correction and an outer feather to a single 512×256 scree-shoulder Sprite2D in a separate PackedScene. The normal Godot render shows a larger region with less internal tile structure, but a visible left material contact and different stone rhythms.

V31 used job `a17ded22-cc24-43eb-baf4-9a3c759b8b3d` on the left paving-to-scree contact, changing **13,762 pixels inside and zero outside**. V32 instances that narrow correction over V30. The aligned 1280×720 Godot screenshot softens the straight join, yet the scree still reads as a darker patch within the broad repeated paving. It is **not admitted** as complete ground. The 8-frame AVIs are static review captures, not gameplay recordings. No new action, collision, save or movement claim is made for V32.

The next work is to replace the shared lower-shelf base material according to the V27 world-space ownership plan, including the tested south route, western worn stone and the front rim. More isolated 256 px inpaints cannot remove the surrounding repeated pattern by themselves. Retain the accepted PixelLab source sections as material references and recheck at moving-camera scale before mounting a final region scene.

| File | SHA-256 |
| --- | --- |
| `cliff_south_right_inpaint_v28_raw.png` | `5128717AF074BFA104B78262398678006490AB649CBD04C05D96077AB72E1ED4` |
| `cliff_south_seam_inpaint_v29_raw.png` | `68EC947F380CE124D4B733B3AB4641F4804D61B5C9C082566FB8974EE8992F1D` |
| `cliff_south_pair_overlay_v30.png` | `29F38610DFF3A82DAD181483572035851EEB938324DC0124757D6C31D62EA310` |
| `cliff_south_left_join_v31_raw.png` | `51AFF2229879CC4A37824BE7CC4FCE2DB7A20BA1AC7C27D15256B3F0E93F8204` |
| `cliff_ground_v32_south.png` | `32EEF2A90AA509283843594AD3F8CDC3554253792294446214CFE0F32E38DCF5` |
