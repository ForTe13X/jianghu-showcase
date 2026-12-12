# Escort V19 macro composition trial

Date: 2026-10-03. Scope: opt-in Escort PackedScene in the standalone project. The established 2048×1152 region and seven action anchors are the layout authority. The V12 scene is the comparison baseline.

| Region | World-space ownership | Route relationship |
| --- | --- | --- |
| Yard | Approved 688×384 painting at `(680,384)` with a narrow soil shoulder | South opening remains centered near x1024 |
| West forest | Contiguous grass floor beneath V12 shelterbelt | West search corridor stays open toward `(480,850)` |
| Eastern fields | Two irregular worked-soil masses around the existing crop rows | East corridor stays open toward `(1530,258)` |
| South approach | Grass cover outside the main road | The existing Bézier road reaches y1152 |

V19 changes the material mask beneath the yard and fields, not the action graph. It reuses the native 32px Wang transition atlas, preserves the V12 curved routes, tree instances, crop art and blockers, and applies the tested V13 side/top feather to the separate yard backdrop. The main visual questions are whether the yard loses its rectangular brown halo, whether broad grass cover reads as one landscape, and whether the field and road contacts still show hard cuts at gameplay scale. Only native Godot captures can answer those questions; this brief is a test contract, not approval.
