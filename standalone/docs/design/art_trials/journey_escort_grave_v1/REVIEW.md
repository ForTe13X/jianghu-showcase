# Escort Yard ↔ Mass Grave Journey art

**Visual decision, 2026-10-04: accept the panel for the exact disclosed Escort Yard ↔ Mass Grave Journey pair.** The [608×208 ImageGen-derived panel](journey_escort_grave_608x208_v1.png) moves from broken escort masonry and a cart on the left through dense undergrowth into wet burial ground, reeds and gravestones on the right. The ochre road stays open across both horizontal edges. The [source and deterministic build](PROVENANCE.md) are retained; the existing 32×32 caravan is drawn separately.

The [opt-in overlay](journey_paint_overlay_v1.tscn) selects only `tile.qinghe.abandoned_escort` → `tile.qinghe.mass_grave` and its reverse when `target_redacted=false`. It mirrors the panel on return. Two cubic Bézier segments move the caravan along road centers near `(64,105)`, `(304,107)` and `(576,112)` in panel coordinates. This overlay changes presentation only; Main's travel offer, transaction, saved state and world RNG remain authoritative.

## Native preview gate

Godot 4.6.2 Movie Maker captured [seven static UI fixtures](record_previews_v1.ps1) at 1280×720, 60 FPS, eight frames each. All seven runs exited 0 with empty stderr. The following frames were inspected in the actual Journey camera:

| Gate | Native frame | Observation |
| --- | --- | --- |
| Current procedural fallback | [baseline midpoint](baseline_mid_v1.png) | Existing UI and terrain comparison. |
| Escort entry | [candidate start](candidate_start_v1.png) | Caravan stays on the open left road. |
| Transition | [candidate midpoint](candidate_mid_v1.png) | Caravan sits on the stony-to-wet road transition. |
| Grave approach | [candidate end](candidate_end_v1.png) | Caravan clears the right road shoulder and gravestones. |
| Mirrored return | [candidate reverse](candidate_reverse_v1.png) | Grave-side terrain faces left, with the cart on the return road. |
| Hidden destination | [redacted forward](redacted_v1.png), [redacted reverse](redacted_reverse_v1.png) | The candidate is absent; procedural fog fallback remains. These are synthetic fixture contexts. |

## Opt-in Main-host route

The [Main-host driver](capture_main_roundtrip_v1.gd) mounts the opt-in overlay on the real Journey screen and uses ordinary menu, Town gate, World map, observation and Continue input. [Movie Maker gameplay](main_roundtrip_v1.mp4) recorded **369 frames / 6.15 seconds**, 1280×720/60 H.264, exit 0 and empty stderr; FFmpeg decoded the whole MP4 with exit 0. MP4 SHA-256: `B145A354AA67E5EC30B7D6417DA6BD0F18EE63EFAADA891D87EC07D4E008AF25`. Native Godot viewport stills include [forward midpoint](main_forward_mid_v1.png), [reverse midpoint](main_reverse_mid_v1.png) and [saved Escort return](main_return_world_v1.png).

Seed 4 starts a fresh New Game, takes the Town west gate to saved Bamboo, then reaches saved Escort on day 4 with satiety 20. The isolated evidence save **stages only Escort satiety to 100 and persists it** so the ordinary out-and-back can be reviewed. Escort→Grave is disclosed and commits to saved Grave arrival on day 6 with satiety 60. Grave→Escort commits to saved Escort return on day 8 with satiety 20. No battle occurred for this seed. Each live Journey moved the caravan `(4,6)→(19,6)→(36,6)` through Right input, while Main's state hash, persisted save and world RNG cursor snapshots remained equal before and after observation. The capture checked valid state and persisted save after both travel commits.

This one deterministic route establishes the visual fit and state boundary for the opt-in layer. It does not show an unstaged supply loop, an encounter roll on another seed, or either visible reroute branch. The two redacted examples above are synthetic selector checks, not live hidden-target travel.

## Normal-scene admission

The reviewed panel was copied byte-for-byte to [production art](../../../../labs/skeleton_lab/assets/journey/qinghe_escort_grave_midpoint_608x208.png), SHA-256 `04FD02B0DC78CFA72D23C120373AB5FAC20C66218212D9C11E8E3DFA2BE08B9B`. The normal [Journey scene](../../../../labs/skeleton_lab/screens/journey_screen.tscn) instances [EscortGravePaint](../../../../labs/skeleton_lab/screens/journey/escort_grave_paint.tscn). Its parent selector uses only the exact disclosed pair and clamps observation to painted road rows 5–7; the child mirrors the panel and draws the caravan on the same two Bézier segments. Main travel, battle, save and RNG code were not changed.

Focused [Journey GUT](normal_journey_focused_gut.log) passed **14/14 tests and 104 assertions, exit 0**, including production PackedScene presence, exact forward/reverse selection, redaction, unrelated fallback and painted-road row clamp. Its existing invalid-context test intentionally emits one `[ExpectedError]` to [stderr](normal_journey_focused_gut.stderr.log); this is the only focused-test stderr. The later normal Main replay and screenshots verify the production instance through ordinary input, beyond the synthetic test fixture.

The [normal Main-host MP4](normal_roundtrip_v1.mp4) uses the production child directly, without mounting the trial overlay. Its [driver](capture_normal_roundtrip_v1.gd) verifies the production script path in both directions. **D and Right move the caravan with Continue still focused**, then both routes reach `(4,6)→(19,6)→(36,6)`. Main state hash, persisted save and world RNG snapshots remain unchanged during each Journey observation; normal Continue commits valid saved Grave and Escort arrivals. The same explicit Escort satiety-100 evidence fixture and day-4→6→8, battle-free seed-4 route described above apply. Godot Movie Maker recorded **369 frames / 6.15 seconds, 1280×720/60 H.264**, process exit 0 and empty stderr. FFmpeg decoded the entire MP4 with exit 0. MP4 SHA-256: `1B156D768EC4565E000426AEDEC476D57A05C8EB013A620174A1E02AC1C8FE9C`. Inspected native frames include [forward start](normal_forward_start_v1.png), [midpoint](normal_forward_mid_v1.png), [grave-side end](normal_forward_end_v1.png) and [mirrored return](normal_reverse_mid_v1.png); [replay script](record_normal_roundtrip_v1.ps1) and [stdout](normal_roundtrip_v1.stdout.log) retain the checks.

This is a bounded source-project run. The rebuilt Windows binary and full-project GUT baseline predate this normal Escort/Grave addition and require separate refresh. Encounter-bearing seeds, unstaged natural supply, and the displayed reroute branches are not covered by this seed-4 video. [Normal integration details](NORMAL_INTEGRATION_2026-10-04.md) retain the acceptance boundary.
