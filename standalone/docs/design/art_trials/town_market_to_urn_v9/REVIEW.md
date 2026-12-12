# Qinghe Town market-to-urn interaction V9

**Date:** 2026-10-03. **Decision:** accept as narrow normal Town interaction evidence. The normal Town scene and canonical behavior were not changed. This run closes the earlier staged-grain gap between the outdoor market goods prop and the Teahouse urn; it does not admit new art or settle the remaining Town acquisition and law scenarios.

## Main-host route and checks

The [driver](capture_town_market_to_urn_v9.gd) instantiates the normal Main scene, begins New Game at the actual west-gate spawn, and uses directional input along the Town street to the outdoor market. It presses E on the market goods, walks to the East Teahouse entrance, presses E, follows a furniture-clear interior route to the urn, presses E for tea, returns to the entrance and exits with E. The [source scene](capture_town_market_to_urn_v9.tscn) is separate from the normal game scene. Godot MCP Pro reported `valid: true` for the driver and opened its scene.

Only satiety was set to **73** in this run's isolated save before movement, so the tea action was available. The evidence Main uses the base run seed for reproducibility; no grain, coin, medicine, armor, player position, day, or world RNG cursor was staged. The fresh Town state had grain 0 and Town grain pool 50. The market's normal Main-owned scavenge committed grain **0→1** and pool **50→49**; the urn's normal Main-owned tea action committed grain **1→0** and satiety **73→93**. The market also awarded cloth and loot; the log's ordinary receipt reads “清河烧饼, 镇雷符, 货资 2 份.” The driver checked a valid canonical state and an exact matching save after the market and tea, then after the building exit. It checks that tea and exit do not advance the world RNG snapshot taken *after* scavenge. The market itself can advance the loot RNG and is not described as RNG-neutral.

The [native dry-run log](town_market_to_urn_v9_dryrun.log) and [Movie Maker log](town_market_to_urn_v9.log) both end in the complete route line and exit 0, with no `ERROR:` or `SCRIPT ERROR:` lines. The first focus shot placed the actor behind the goods. The evidence route alone was adjusted to stop south of the prop; the accepted dry run and Movie Maker recording use that clear contact point. Movie Maker recorded **545 frames**, **9.08 seconds**, at **1280×720/60 fps**. The transcoded [H.264 MP4](town_market_to_urn_v9.mp4) probes as 545 frames, 1280×720, 60 fps. Two [decoded](mp4_market_check_v9.png) [frames](mp4_urn_check_v9.png) were inspected and show continuous street and interior gameplay.

| Moment | Native in-game still | Visual finding |
| --- | --- | --- |
| Outdoor market focus | [goods and E prompt](market_goods_focus_v9.png) | Market goods, actor and the E action card are separately visible from the southern contact point. |
| After market E | [disabled repeat action](market_grain_receipt_v9.png) | The goods remain in view and the action is disabled for this day; the commodity receipt is logged, but the still does not display the grain count. |
| Teahouse entrance | [door focus](teahouse_door_focus_v9.png) | The entrance is reached from the street, with its E prompt and building frontage visible. |
| Urn focus | [available tea action](urn_market_grain_focus_v9.png) | Furnishings, urn focus, actor position and the enabled tea action are visible. |
| After urn E | [tea result](urn_tea_result_v9.png) | The HUD shows satiety 93 and the tea action is disabled for the day. |
| Exterior return | [exit](teahouse_exit_v9.png) | The actor returns outside and the 93 satiety HUD persists. |

The market's commodity receipt groups grain and cloth into “2 units”; the still after E does not visually label grain. Grain transfer is proven by the driver’s state/pool/save checks in the two logs, while the native stills prove the reachable prop and urn action contexts. The actor is visible beside the goods in the accepted focus shot. The left interaction sheet and top HUD remain legible throughout the reviewed stills. No desktop capture was used.

## Scope and remaining work

The [staged review plan](REVIEW_PLAN.md) inventories the six buildings, eight floors, furnishing counts and prior action clips. This V9 session joins two existing Town interactions in one Main-host run with ordinary movement and E, but still uses a disclosed satiety fixture. It does not demonstrate naturally reduced satiety, armor or medicine acquisition, paid rest funds, a changed-law Six Doors docket, cold Continue, a fresh Windows host, or human playtest approval. Preserve the accepted Town street/door layout while doing the broader macro-to-micro region work.

## Artifact integrity

- [MP4](town_market_to_urn_v9.mp4): SHA-256 `50FFF5F7F2035D496BF7B6EE65EBB369E318997E664E35028D5B688A9EC0E076` (9,981,359 bytes).
- [Movie Maker log](town_market_to_urn_v9.log): SHA-256 `171FD275711831766B502BBE4044FB5EF8B265EC53BAE044AF331BB8A2758819`.
- [Dry-run log](town_market_to_urn_v9_dryrun.log): SHA-256 `44981CE5DC6002D980C9B1F8E132CF9F7253B936BDCCDDF5A20812BEDAA78831`.
- [Driver](capture_town_market_to_urn_v9.gd): SHA-256 `037BE59D1E917295F37D02EF267C01377964092D3904D6B1C468CA5499D0E552`.
- [Scene](capture_town_market_to_urn_v9.tscn): SHA-256 `2304F0AFC56CA68753181CD23477F3B310DF1E00BEFEC5D9177A727AC70E9CA5`.
