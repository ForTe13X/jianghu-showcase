# Bamboo south approach V2

**Result: collision and interaction approach passed in the recorded Main host.** V2 shifts east around `southern_understory`, enters the district on the existing south-edge trail, reaches the central approach, returns along the same corridor, and walks the west loop before returning to the herbalist. The runner reached all 38 targets with ordinary directional input and collision. The normal E event displayed the expected catalog narrative; canonical state hash and live world RNG cursors matched before and after.

![West loop and approach](west_loop.png)

![District south route](south_district_route.png)

![Herbalist E receipt](herbalist_e_receipt.png)

[Watch the 29.87-second H.264 route capture](south_approach_v2.mp4).

This is automated route evidence, not a human playtest. Bamboo tile access is staged in an isolated save, and all movement/actions inside the scene use the normal Main→World→Encounter player path. V1's collision failure is preserved separately in [`V1 trial evidence`](../bamboo_south_approach_v1/EVIDENCE.md). V2 validates the current collision path; it does not add or paint a new road, alter a prop or footprint, or settle full-region material ownership and camera composition. Those remain macro visual gates before micro-art work.

## Capture details

- Godot 4.6.2 Compatibility renderer, Main scene, 1280×720, 30fps.
- 896 frames / 29.866667 seconds; H.264 MP4.
- Isolated staged tile: `tile.qinghe.bamboo_road` in `user://bamboo_south_approach_v2_saves`.
- 38 ordinary-input waypoint targets, including outbound/return district clearance and the west loop.
- Herbalist E receipt matched the catalog; canonical state hash and world RNG cursors unchanged.
- No runtime scene, art, collision, or anchor changed.

SHA-256:

| File | SHA-256 |
| --- | --- |
| `capture_bamboo_south_approach_v2.gd` | `790AFB792C642F49E95F0897B59457864E3C4E9A4F778449FF5DA28780800661` |
| `capture_bamboo_south_approach_v2.tscn` | `2F3F44660386E51F861B9CF38810FF45765C335D58B73D6FCE7956C40E5C6569` |
| `capture.log` | `3578A3CE9143073C38D88E633D6C71DE918340FE57A57C42F61C69F279E2DFD6` |
| `south_approach_v2.mp4` | `33ED9993141DEB5B117C7212691ECBF285CB20FC88F6B869AA0FB6AA3827BCC1` |
| `west_loop.png` | `6D9FC325FBFACF1D320E58ABEC7DD119E44B8E3444A22B1F2789D84572DB8AB4` |
| `south_district_route.png` | `413D12B87F54C80ACC1E45517717DFD438BB3068E940A8BB5C23F060F3490107` |
| `herbalist_e_receipt.png` | `03B1F50F86EE3A0DCEF34567EB94C43458AADE6006EE85923062FEA86A951D75` |
| `QINGHE_BAMBOO_SOUTH_APPROACH_PROPOSAL_V2.png` | `296AB5A95C15989B72B33F6B6C2A75E40BE76BF6B4F7BDE699CB81C51C50EB65` |
