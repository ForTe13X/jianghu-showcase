# Shared Battle float readability

The V19 outer Temple gameplay capture exposed a long damage breakdown stretching across the board and over both zone labels and fighter sprites. The Battle screen now renders only the HP loss as the transient hit float, centered over the target at 11 px. The complete breakdown remains in the existing focus text and battle log; report parsing, simulation, settlement and state authority are unchanged.

The same 354-frame Main-host outer approach was captured before and after. `temple_outer_action_v19_5_3s.png` and `temple_outer_action_v19_battle_layout_5_3s.png` are matching-time 1280×720 frames from the H.264 clips. The latter removes the wide numeric/breakdown float. The `temple_outer_action_v19_battle_layout.log` records ordinary E at the live hostile anchor, valid Battle entry and unchanged pre-action state/RNG. Focused `test_skeleton_battle_presentation.gd` passed 39/39 tests and 3,222 assertions, process exit 0; log: `battle_layout_focused_gut.log`.

Zone captions and skill-name floats still share the upper board row. This change improves the worst horizontal overlap but is not a full Battle UI layout approval. Other battle scenes and the complete regression were not visually reviewed in this pass.
