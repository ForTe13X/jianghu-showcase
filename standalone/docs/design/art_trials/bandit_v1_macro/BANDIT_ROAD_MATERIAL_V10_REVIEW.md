# Blackwind V10: narrower, darker atlas road trial

Date: 2026-10-03. This is an opt-in PackedScene and shader trial. The normal Blackwind scene, V8 and V9 candidates, forest, camp painting, watch shed, action anchors, collision, Main state, saves and RNG remain unchanged.

V9 made the three Bézier roads readable, but its bright 64px crack motif dominated the camp and exposed a broad T junction. V10 keeps the same three Curve2D centerlines and V6 layered meshes, narrows the road cores from 45/31/32 to 31/24/25 world pixels, and shades the same unmodified 64px all-road Wang cell toward the camp's quieter soil palette. A deterministic reflected cell interior varies the cracks; the original tile orientation stays at each edge so new tile seams do not appear. The existing approved foothill floor remains the V9 floor. No new PixelLab credit or generated image was used.

Native Godot 4.6.2 Movie Maker captured the V8 junction, V10 junction and V10 whole region at 1280×720/60 FPS, eight frames each, exit 0 and no `ERROR:` or `SCRIPT ERROR` in the capture logs. The V10 whole-region camera exactly matches V9 at zoom 0.3. The two views have zero changed pixels in the top 160 screen rows; changes are bounded to `(240,160)..(991,719)`, where the road mesh appears. Source atlas SHA-256 remains `E7086401755C3F6BA1AABC910D24225B195EBDF5C162F6D0987DF49780EDEB43`.

| View | Inspected evidence | Finding |
| --- | --- | --- |
| V8 junction | [flat baseline](bandit_candidate_v8_junction.png) | The same-camera crossing is a broad, featureless brown strip. |
| V9 junction | [first atlas pass](bandit_candidate_v9_junction.png) | Cracks are legible, but a light, repeated motif pulls attention from the camp gate. |
| V10 junction | [narrower material](bandit_candidate_v10_junction.png), SHA-256 `F40A0F86FE15A7E574C7BA899CEDD05DE75D0620C7E2BCC55F032A689BF51B15` | Width and value better match the camp, while regular vertical crack repeats remain visible. |
| V10 whole region | [macro frame](bandit_candidate_v10_full.png), SHA-256 `D7AA147597F7E78667010EDA9BBAA0E7A13FD9D5F4E8386F201B10DFAE434A69` | The three route branches read more quietly through dense forest; the gate-to-T-junction change of scale still needs a landscape contact pass. |

**Verdict:** retain V10 as the preferred road-art experiment, still opt-in. It has no Main-host movement, action, save/Continue or natural entry evidence. The repeated 64px crack structure and camp-gate junction remain macro art gates. V8 remains the broader gameplay-proven candidate; no normal-region promotion is claimed.
