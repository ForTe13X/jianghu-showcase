# Temple V20 woodland-floor trial

Status: rejected at native camera scale, 2026-10-01. The normal Temple map and accepted V19 forest candidate were not changed.

PixelLab Pro job `f082899f-a6f6-4c90-bc82-2f60482b89b1`, asset `0bd95df1-46e7-552d-ba0c-c4f35eb88e82`, generated an opaque 512×512 top-down material with seed 2752. The existing fine woodland source from job `8b5d3a15-8404-4604-a546-dd979757908c` supplied palette, outline, detail and shading style. The downloaded `temple_woodland_ground_trial_512.png` has SHA-256 `AF86D42DB72E87063E9EBF7FA50CDC0A65D13DF4023B4BAB2671D426CF808507`.

The opt-in `temple_site_instances_v20_ground_trial.tscn` and `temple_runtime_candidate_v20_ground_trial.tscn` change only the woodland TextureRect under the existing V19 composition. `temple_ground_native_v19_comparison.png` and `temple_ground_native_v20_trial.png` use the same camera center `(760,820)` at 1280×720 output. The V20 screenshot shows brighter, larger golden leaf motifs and a stronger straight material boundary at the V18 understory mesh. A simple opposite-edge mean RGB difference of about 3.95 horizontally and 3.49 vertically does not establish visual seamlessness. Godot 4.6.2 successfully imported and rendered the asset after import; the final capture log has no parse error.

The 512px source is **not** promoted into the V19 or normal map, and no gameplay claim is made for this trial. The next terrain pass should resolve shared ground/understory material roles and irregular contacts before another texture generation. The small V16 floor and this larger V20 floor both retain conspicuous repeated motifs in the gameplay camera.
