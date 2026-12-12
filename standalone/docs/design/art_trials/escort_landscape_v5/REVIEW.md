# Escort V5 whole-landscape native review

Date: 2026-10-04. **Verdict: reject V5 at native visual review; no Main-host gameplay or normal-map promotion.** The ImageGen edit retains the intended dense west/north forest, central clearing and east farm mass. At player scale, it enlarges soil clods behind the crop rows, sharpens some grass against the softer road, and leaves the courtyard's hard south edge and rear-wing band. The coherent palette/pixel-scale gate remains open.

The [inherited V5 scene](escort_region_whole_candidate_v5_landscape.tscn) replaces only the V1 roadless 2048×1152 backdrop with a nearest-scaled 1672×941 [trial image](escort_landscape_1672x941_v5.png). The protected courtyard source, V3 roof mask, V3 road quads, props, actors, action anchors and collision remain inherited. See [ImageGen provenance and exact prompt](PROVENANCE.md). Godot MCP Pro opened this scene and reported zero editor errors.

[The native capture script](capture_native_v5_landscape.ps1) ran the five V2-aligned 1280×720 cameras in Godot 4.6.2 Movie Maker. Each wrote eight AVI frames and exited 0; all stderr logs are empty. The protected high-roof, left-wing and right-wing interior screen boxes changed **zero pixels** against the V3 composite north frame. This is a bounded native check for those boxes, not whole-source approval.

| Camera | Native PNG, SHA-256 | Review |
| --- | --- | --- |
| Full | [PNG](escort_v5_landscape_full.png), `5DFAC18466E24ED5F4B6CC8CFB606A3B333A8ABAA4B5D8F52BFA9492531A2A7B` | Forest remains dense and east farm is joined, but the courtyard still reads as a separate island. |
| North | [PNG](escort_v5_landscape_north.png), `FA1AAF22E4F08B70A4B350934A6EADC4ADE77CD13EF4C02FE46369B952AA7CCE` | Protected roof interiors unchanged; brown rear band and abrupt side contacts remain. |
| Gate | [PNG](escort_v5_landscape_gate.png), `3BB6A98285EADB198DE7205F39E0497F665479F763A81C670956471B068AE47F` | Original hard source edge remains and enlarged grass clusters emphasize it. |
| West | [PNG](escort_v5_landscape_west.png), `0E97CBCFF2837EA17E772D4A967EA2A2F677BED3B0517942914080E2E0F3D28E` | Forest clearing remains legible; background foliage is larger than the separate tree/wagon art. |
| East | [PNG](escort_v5_landscape_east.png), `795F011BF83BCFE58418CF6AD8F63856C49B711CCE4136FD89368CFB7614208E` | Oversized cracked earth plates compete with the crisp crop sprites and make the worked zone more artificial. |

The V5 result rules out a whole-image style edit as a drop-in repair. The next art pass needs a shared, editable ground palette and source-edge treatment with controlled regions, followed by the same five-camera review. The route-proven V3 candidate stays separate and opt-in.
