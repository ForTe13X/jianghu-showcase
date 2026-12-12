# Bamboo V55 full-region route attempt (2026-09-29)

Godot 4.6.2 / Godot MCP Pro 1.16 compiled the capture driver and ran it through the real `Main → World → Encounter` composition using an isolated save. The player followed the ordinary movement inputs. The driver reached `(978,608)`, then the straight northbound segment stalled at `(978,493.0037)` before target `(978,384)` because collision blocked movement. The tour stopped there; no gameplay MP4 or completion screenshot is claimed for V55.

This is a rejected waypoint sequence, not proof that the whole clearing is disconnected. The northbound x=978 leg was blocked. V56 continues from the clearing through x=1056, follows the previously tested loop sequence, then returns over the north-spine approach. See [V56 route evidence](../bamboo_v56_region_to_herbalist/EVIDENCE.md) and [V54 recording/screenshots](../bamboo_v54_north_district_approach/).

The V55 capture is a test-only runner. It does not change runtime map resources or canonical state. The route was incomplete, so no state/RNG preservation claim is made for the full tour.
