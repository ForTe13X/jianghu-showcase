# world_tile_lab --worldsim 报告

- world_seed: 1
- days: 30
- tiles: tile.qinghe.abandoned_escort, tile.qinghe.bamboo_road, tile.qinghe.blackwind_foothill, tile.qinghe.ruined_temple, tile.qinghe.town
- engine: 4.6.2-stable (official)
- 生成时间: 2026-07-19T16:04:16
- 耗时: 28 ms（含二次确定性复跑）

## 确定性
- 二次独立跑（同 world_seed）final_hash/route_logs/step_hashes 逐位一致：是
- initial_hash: `449c4aec38e5d27876c6ee4b46d648e1d1b81be2faf1973b2b5229f11200e966`
- final_hash: `994e771881b88b87d8d9629192e9d91341414051b585691486a5c9d359aca2b5`

## 出行路线（--routes）
| from | to | days_elapsed | path | events |
|---|---|---|---|---|
| tile.qinghe.town | tile.qinghe.blackwind_foothill | 7 | tile.qinghe.town → tile.qinghe.bamboo_road → tile.qinghe.ruined_temple → tile.qinghe.blackwind_foothill | enc.qinghe.bamboo_ambush@tile.qinghe.bamboo_road, enc.qinghe.blackwind_patrol@tile.qinghe.blackwind_foothill |
| tile.qinghe.town | tile.qinghe.abandoned_escort | 4 | tile.qinghe.town → tile.qinghe.bamboo_road → tile.qinghe.abandoned_escort | （无） |

## 每日演化（day_tick × 30）
- current_day：0 → 30

| tile | law_heat 初值→终值 | resource_pools 初值→终值 |
|---|---|---|
| tile.qinghe.abandoned_escort | 1000 → 0 | old_ledger:3→3, scrap_iron:20→20 |
| tile.qinghe.bamboo_road | 1500 → 0 | bamboo_shoot:25→45, snake_gall:10→30 |
| tile.qinghe.blackwind_foothill | 0 → 0 | iron_ore:10→10, stolen_goods:15→15 |
| tile.qinghe.ruined_temple | 500 → 0 | incense:5→5, old_coin:8→8 |
| tile.qinghe.town | 4000 → 0 | cloth:30→60, grain:50→80 |
