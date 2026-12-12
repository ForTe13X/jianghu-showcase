# Escort V4 world-ground contact trials

Date: 2026-10-04. **Verdict: reject both V4 contact layers at native visual review.** These experiments inherit the V3 roof/road composite and place candidate art in the world ground below the approved courtyard painting. They do not use V3's south-alpha fade, so the lower rows of the approved source render without that shortcut. Neither trial achieved a natural gate transition. Normal Escort and the route-proven V3 trial remain unchanged.

## Source-row extrusion: rejected

The [deterministic builder](build_source_ground_contact_v4.py) copies only the final row of the approved 688×384 source into a separate 688×24 RGBA world-ground strip. Its first row is an exact per-column RGB match at `(680,768)`; alpha dissolves southward. The source SHA-256 remains `FDAD80670254CC301A31C37805BCA741BEB08B69A6E6BE4044F6DCDD7F857782`, and the [asset receipt](source_ground_contact_v4_receipt.json) records the generated strip SHA-256 `1EEC23F72C360C0A575791C530951743E02D2F4A027C3BD6F653081728F2506E`. The [opt-in inherited scene](escort_region_whole_candidate_v4_ground_contact.tscn) adds only a `z=-11` noncolliding sprite below the source.

Godot MCP Pro opened the scene with zero current editor errors. [The native capture script](capture_native_v4_ground_contact.ps1) exited 0 at aligned gate and whole-map cameras, with empty stderr logs. [The gate frame](escort_v4_ground_contact_gate.png), SHA-256 `C3A4ED401FB7B37E0FC4D904FDDBB16E74ECFEBC59346745ECED0FF576E76BEB`, shows vertical color streaks below trees and crates. [The full frame](escort_v4_ground_contact_full.png), SHA-256 `62B662CD425CF8AB0627D7476F17B062A2F70E63C65AE15A2442DDD45F10FB61`, shows the same repeated contact. The approach is rejected; exact row matching alone does not provide coherent terrain.

## ImageGen roadless strip: rejected

Built-in ImageGen generated a wide transparent ground strip from the native gate and source-row references, then edited it to remove painted roads. The selected unmodified output was copied into this project as [the roadless raw asset](escort_ground_contact_imagegen_roadless_v1.png), 2172×724 RGBA, SHA-256 `A4775E94CA4742B8833C60F44469A8981A4E5A9E345D45796639E12FC24EFCD6`. See [provenance and prompts](PROVENANCE.md). The [opt-in scene](escort_region_whole_candidate_v4_imagegen_ground.tscn) scales it uniformly to 688 world pixels wide under the approved painting; a side-edge shader avoids hard vertical rectangle edges. It adds no collision or action.

Godot MCP Pro opened that scene with zero current editor errors. Two aligned Movie Maker captures exited 0 with empty stderr. [The gate frame](escort_v4_imagegen_ground_gate.png), SHA-256 `1F48A80016ED114EF3C1FAD4D98E2688D075123268BDBE4A4BDDE754BC8961D2`, shows a level grass band and the still-obvious horizontal courtyard edge. [The full frame](escort_v4_imagegen_ground_full.png), SHA-256 `AAC775E457BFD95631D5FDE094C8313AF9C68D8EA9E2F1DDF5AD20B5E5C9B21A`, shows the band surrounding the gate rather than joining the region. This approach is also rejected. No V4 gameplay was run because both contact layers failed the native art gate.

## Next composition choice

The transition needs a coordinated world-ground palette and shape across the entire yard/road/field clearing, with the approved lower source intact. A thin sampled strip or isolated ImageGen band cannot supply that composition. The separate [V5 whole-landscape study](../escort_landscape_v5/REVIEW.md) tests that larger scope.
