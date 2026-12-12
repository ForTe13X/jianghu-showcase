# Bridge guard west thrust V3 — opt-in presentation preview

These eight 48×48 PNGs are lossless native crops of the source-only PixelLab drawing `76deba0b-4f7e-4d1b-a495-81a57254cd27`. Accepted character: `721c66de-a39c-4571-a51f-431ae9c82e77`, west idle SHA-256 `c1e129e8eed0c4463dabad30c5d538c55fb7d8674a9e820a8e77421c2a599952`. Source recipe, review sheet, GIF, extraction script and individual frame manifest are under `reports/demo/combat_rt18/art_style_proof/guard_attack_trial/v3_connected_thrust/`. Runtime frames were copied unchanged from that folder's `native_48` exports. Frames `00` and `07` are byte-identical to `guard_directions/west.png`.

| Frame | Source duration | SHA-256 |
| --- | ---: | --- |
| `frame_00.png` | 120 ms | `c1e129e8eed0c4463dabad30c5d538c55fb7d8674a9e820a8e77421c2a599952` |
| `frame_01.png` | 100 ms | `792152bf2c08b57bc40f14a06e94e1dc5309a475e335524531d552ca22a94bdd` |
| `frame_02.png` | 100 ms | `b9d6e21bfc8dae54947ca897f755654b449a6c4c037b4f9ca277e98f1f6fcdf1` |
| `frame_03.png` | 60 ms | `0463874144055cfd0bd47c229aab6cbc8c1f9973a50e45834332329bec592ad8` |
| `frame_04.png` | 90 ms | `0463874144055cfd0bd47c229aab6cbc8c1f9973a50e45834332329bec592ad8` |
| `frame_05.png` | 100 ms | `e2a9d0fb2e178dca03772b80856972d3e38af69e075cfc158184d564f9db1613` |
| `frame_06.png` | 100 ms | `2aa3d4869f9cb8987d699a2d217909f07617fcfc925c8f55d670e82d4c53c557` |
| `frame_07.png` | 120 ms | `c1e129e8eed0c4463dabad30c5d538c55fb7d8674a9e820a8e77421c2a599952` |

`board_canvas.gd` selects the action frames only when `causeway_guard_west_thrust_preview` is true and the non-downed `bridge_guard` has a locked west-facing single-adjacent action in windup, active or recovery. The flag defaults false in `battle_session.gd` and is true only in `rt18_causeway_demo_v2_front_door_playable.tscn`. Rendering uses the same 48×48 actor rectangle and native foot pivot `(24,44)` as the accepted idle. Idle uses the accepted idle sprite. No action fact, hitbox, event, combat state or RNG is changed; warning and attack arcs remain phase-gated.

The presentation samples the source frame durations within each canonical phase: frames 00–02 across windup, 03–04 across active, and 05–07 across recovery. In the recorded playable guard exchange, the AI uses the **basic attack's 10 windup, 3 active and 15 recovery ticks** from `action_rules.gd`; the guard card's 10/1/0 profile is not the timing of that exchange. The authored 320 ms windup is sampled over 10 ticks, the two contact frames have identical pixels during the 3 active ticks, and the 320 ms source recovery is sampled over 15 recovery ticks. The native 1280×720, 60 FPS first-exchange capture shows the extended spear at 4.05 s, a lowered shaft through 4.10–4.20 s, and the accepted idle by 4.25 s. The recovery is subtle under overlapping contact marks, but its authored poses render. No sprite-only tail is applied after recovery. This preview still awaits human art and rights approval.
