# RT-18 Causeway: opt-in visual demo checkpoint

This branch adds a standalone Godot 4.6.2 Causeway front door at [`rt18_causeway_demo_v2_front_door.tscn`](../../../../godot/labs/combat_rt_lab/demo/rt18_causeway_demo_v2_front_door.tscn). The project's `run/main_scene` remains the existing Jianghu game. The demo uses the authored `rt18_causeway_demo_v2` data bundle and the existing reducer, state, and RNG authorities. Its title, draft, combat HUD, and art selectors own presentation only.

Open the scene directly in Godot, or run it from the repository root:

```powershell
& 'C:\Path\To\Godot_v4.6.2-stable_win64_console.exe' --path godot res://labs/combat_rt_lab/demo/rt18_causeway_demo_v2_front_door.tscn
```

The title offers Start, Controls, and Exit. The opening draft offers five techniques; choose up to three, adjust their order, and confirm. The cyan battle card identifies the **next** queued technique (`待出`); the bridge-side badge names the technique currently being performed. The first route can be replayed from its terminal card.

## Clean-branch visual evidence

[Archived Watch the full route](../../../ARCHIVED_GENERATED_MEDIA.md#media-c5808290ab2d87c4) or inspect the original-size [Archived title](../../../ARCHIVED_GENERATED_MEDIA.md#media-b58472206cc0b88e), [Archived Controls](../../../ARCHIVED_GENERATED_MEDIA.md#media-b929a52039af0685), [Archived action](../../../ARCHIVED_GENERATED_MEDIA.md#media-34cbe87a991ffad1), [Archived result](../../../ARCHIVED_GENERATED_MEDIA.md#media-4b55ffa0f94db9d8), and [Archived Replay](../../../ARCHIVED_GENERATED_MEDIA.md#media-73d8b0121c3530fc) frames. These files were captured from this branch's source in a clean worktree, then the AVI was encoded to H.264/AAC. The native recording is 1280×720, 30 FPS, 926 frames / 30.866667 seconds. The [capture log](full_route_16x9_30fps.log) records synthetic joypad input selecting and ordering `causeway_03`, `causeway_04`, `causeway_02`; their three card actions begin, the battle reaches `player_win` at tick 1381 (hero 64/120, guard 0/85), and Replay opens a new tick-0 draft. The route ends at physics frame 1850.

[Archived image: Causeway battle action](../../../ARCHIVED_GENERATED_MEDIA.md#media-34cbe87a991ffad1)

The clean-worktree Godot editor import exited 0 and its second pass had no engine diagnostics. The recording completed with no script or gameplay error. Movie Maker emitted one environment warning because the worktree's C: volume had about 9.2 GiB free; the AVI was written to D: and completed. The five listed stills are byte-identical to their corresponding local Windows-export presentation stills. No automated test suite was run for this checkpoint.

## Scope and review boundary

This PR carries the front door's exact dependency closure, the reducer's narrow dictionary-insert helper, and the real-time audio cue extension. It includes a synthetic capture scene so the route can be recorded again. It leaves the project's normal launch scene, production encounter routing, saves, and unrelated world work alone. The experimental east-facing guard V6 thrust remains outside this branch: its normal-size reach and readability need refinement before demo admission.

The recording is synthetic input, not a human playthrough or physical-controller check. Encoded audio proves that a track was captured, not that its subjective balance is accepted. The [PixelLab provenance register](../art_style_proof/PROVENANCE.md), retained action stages, and [rights gate](../ART_RIGHTS_GATE.md) document the selected source history and remaining clearance. Official Steam demo approval remains open. Human review is deferred while presentation work continues.
