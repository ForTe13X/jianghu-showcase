# C01 AC-35 released-arrow interruption capture

## Capture

- Base checkout: `76d363d` (`codex/jianghu-next-stage`) plus the presentation/runtime working-tree edits present during capture. `RtBoardView` was updated in this working tree to accept projectile ledgers from 13 through 17 fields; the in-flight arrow now appears as a pink diamond on the board.
- Scene: `res://labs/combat_rt_lab/demo/rt_c01_group_decisions.tscn` on Godot `4.6.2-stable` through the connected Godot MCP Pro editor.
- Scenario: `rt.scenario.c01_ac35_row_capture`, an in-memory validated copy of the shipped C01 2v3 scenario with hero at `[1, 0]` and archer at `[6, 0]`. The other three actors and board remain from the fixture. It is created with `RtScenarioDef.from_dict` and initialized with `RtBattleFactory.begin`; no fixture file was edited. The deterministic offer search selected world seed `5`; the initialized state's custom-bundle hash begins `4e57dd34bee5bde0`.
- Setup: valid draft commits and the archer's `play_prepared` card command were sent through `RtBattleSession._run_recorded_step`. The heart arrow instance `c01_archer_10` was selected first from the archer's valid three-card draft selection. The player hero remained under manual control with no movement input.
- Capture: `Engine.time_scale = 1.0`. An evidence-only Godot node sampled `Viewport.get_texture()` once per physics frame, saving 90 frames to Godot's user-data folder. The retained first 32 frames are the live interval through impact at 60 fps and 1280×720. The encoded clip holds its impact frame while the Edge TTS narration finishes; total duration is 10.632 seconds. The clip has AAC narration and burned-in Chinese captions; `subtitles.srt` is also included.

## Runtime readback

The evidence driver applied the accepted hard-control result through `ActionRules.resolve_hard_control_requests` and committed its deltas with the Core reducer.

- At combat tick `27`, archer action `act_archer_0_ac35_viewport_heart_arrow` entered `hard_cc` for 8 ticks while projectile `act_archer_0_ac35_viewport_heart_arrow_p0` remained live.
- At combat tick `31`, that projectile hit the hero. Hero HP changed from `120` to `106`, the projectile list became empty, and the archer was still in `hard_cc`.
- [Archived Released-arrow viewport frame](../../ARCHIVED_GENERATED_MEDIA.md#media-738e568e350e437c) shows the pink projectile on the live board before impact; [Archived impact viewport frame](../../ARCHIVED_GENERATED_MEDIA.md#media-9abc5bb33cf6affd) shows the resulting HP.

## Deliverables and limits

- [Archived Focused narrated clip](../../ARCHIVED_GENERATED_MEDIA.md#media-9c138d30ded3a090), [subtitle sidecar](subtitles.srt), and [Archived Edge TTS audio](../../ARCHIVED_GENERATED_MEDIA.md#media-0920e1925e97cc10).
- [Archived Frame contact sheet](../../ARCHIVED_GENERATED_MEDIA.md#media-1cff31edd552fd46) and the 32 retained Godot source frames are included beside this manifest. All 90 sampled frames remain at `C:\Users\Administrator\AppData\Roaming\Godot\app_userdata\Jianghu\ac35_viewport_frames_fixed` on this workstation.
- The longer [Archived C01 Qinghe group-decisions walkthrough v3](../../ARCHIVED_GENERATED_MEDIA.md#media-7a27ffa651eee476) is a separate 200.5-second Godot viewport recording with Edge TTS narration and captions.
- This is synthetic isolated-lab evidence. The aligned row and selected offer are capture setup; the interrupt was kernel-driven. It is not ordinary-input or human-playtest evidence, a world encounter, a B01 build, saved-battle proof, or balance evidence.
