# Blackwind V11 road/contact native review

2026-10-03. Opt-in trial only. The normal Blackwind map, V8/V9/V10 trials, main gameplay authority, action anchors, blockers, save schema and RNG were not changed. [Blueprint and asset provenance](BANDIT_FOOTHILL_V11_BLUEPRINT.md).

## Evidence and comparison

Godot 4.6.2 Compatibility Movie Maker rendered three 1280×720, eight-frame views per V11 revision. Each run exited 0, printed the correct V11 map path, and had no `ERROR:` or `SCRIPT ERROR` in its capture log. PNGs were extracted from the engine AVI files with FFmpeg and visually inspected at native resolution. The R2 gate capture uses the same camera center (1024,754) and zoom 1.0 as the newly captured V10 gate baseline. The full and junction cameras exactly match the prior V10 views.

| View | Native frame and SHA-256 | Finding |
| --- | --- | --- |
| [V10 whole region](bandit_candidate_v10_full.png) | Prior baseline | Repeated bright 64 px crack marks across a broad T. |
| [V11 R1 whole region](bandit_candidate_v11_r1_full.png) | Initial V11 | Crack bands disappear, but road texture is too flat at world scale. |
| [V11 R2 whole region](bandit_candidate_v11_r2_full.png) · `09C82F7493DECBBABCDB914EB34F97C6D20A7E2BB4520789D11819ACCF7DD2A6` | Final candidate | More grain with the approved atlas; three branches still form a conspicuous brown cross below camp. |
| [V10 junction](bandit_candidate_v10_junction.png) | Prior baseline | Repeating vertical motif dominates the crossing. |
| [V11 R1 junction](bandit_candidate_v11_r1_junction.png) | Initial V11 | Material quiets, but a uniform broad T remains. |
| [V11 R2 junction](bandit_candidate_v11_r2_junction.png) · `E334A72C19A7F4E59CAE26ACB9BEB37DB3975989CE60C121BE0D463AABB88BF3` | Final candidate | Warped source marks no longer line up in obvious 64 px columns. The horizontal east/west band still meets the south trunk too squarely and the local ground contact is broad. |
| [V10 gate](bandit_candidate_v10_gate.png) · `7A76FDDD7088A1BF971584FD820B4F4C0E674629AE5C19ACBFD7A36049A494CB` | Same-camera baseline | Painted narrow gate spur fades before a differently colored atlas road. |
| [V11 R2 gate](bandit_candidate_v11_r2_gate.png) · `C5AD83EB70AC404AADA150848455CD96415B6024632E9D0BC4BA0211908F0401` | Final candidate | The painted spur reaches the crossing, but makes an irregular central blob and still changes value/texture abruptly at the route. |

R2 changed only the visual source mix from 30% to 61% approved Wang-cell contribution, reduced the radial junction overlay opacity, and used a separate V11 shader to feather the center of the existing painted gate extension through local y=252. No route width, centerline, actor, blocker or action ownership changed during R2. The optional [ImageGen dirt-sheet probe](bandit_road_imagegen_material_unapproved_v11.png) was inspected offline and is not referenced by the scene; its warm value and edge tiling remain unverified.

The `--headless --import` pass exited 0 and imported the new resources. Its editor-layout phase logged repeated window dialog parenting errors while reopening unrelated editor scenes; all four native Movie Maker runs used for the final comparison exited cleanly without those errors. No Main-host movement or action test was run for V11 because the visual gate failed.

**Verdict:** reject V11 for normal promotion. It is a useful material experiment, but the joined road still needs a designed T-to-gate landscape contact rather than another narrow shader adjustment. Preserve V8 as the broader gameplay-proven candidate and V10 as the earlier atlas reference. A next pass should establish the three-road silhouette and camp-to-soil color bridge at macro scale before adding gravel, props or grass details.
