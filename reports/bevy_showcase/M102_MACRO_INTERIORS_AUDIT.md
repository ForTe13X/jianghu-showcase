# Xingzhe Jianghu — M102 Outer Macro-City Cutaway Interiors (`18/18` Regions `R14–R31`) & Macro-Pad Pebble Suppression Audit (`外域18城可入剖面室内与台基碎石清理审计报告`)

- **Audit Verdict (综合结论)**: **`PASS`** | **Determinism Replay (复现校验)**: **`BIT-EXACT 2/2 PASS`** | **Canonical `StateHash`**: `844a7eba90fa8b9f`
- **Report-70 Anchor (对标基准)**: Closes High Gap #2 (`WORLD_ATLAS_BREADTH`): delivers walkable multi-room Northern Song cutaway flagship interiors across all **18 outer continent macro cities (`R14–R31`, Waves 1–5B)** and eliminates residual continent-PCG pebble/boulder intrusion across all **18 macro architectural pads**.
- **Engine Boundary (架构约束)**: Pure deterministic integer/millimeter Rust (`jianghu_world::macro_interiors` hooked directly into `jianghu_world::continent_pcg`), zero SceneTree dependency, zero global `rand`/`thread_rng`.
- **Aggregate Coverage (汇总统计)**: **`18/18`** outer macro cities passed | **`44`** cutaway rooms (**`44/44`** exterior-reachable via BFS) | **`52`** doorways | **`199`** grounded solid props (**`243`** total incl. lanterns) | **`2249`** continent-PCG pad pebbles suppressed (`2249 -> 0` intrusions across `2278` live `24 m` chunks).

## 1. Global Millimeter Architectural Gate Summary (`全域毫米级室内净空与零穿模门禁`)

| Architectural Gate (门禁项) | Measured Across 18 Cities (18城实测值) | Threshold (标准) | Status |
|---|---:|---:|:---:|
| Outer Macro City Cutaway Coverage (`外域宏城覆盖`) | `18/18` cities (`44 rooms`) | `18/18` (`>= 2 rooms/city`) | **PASS** |
| BFS Exterior-to-Room Reachability (`室外至全室连通`) | `44/44` rooms | `100%` | **PASS** |
| Minimum Room Ceiling Height (`最小层高`) | `3450` mm | `>= 3200` mm | **PASS** |
| Minimum Room Clear Span (`最小房间净宽`) | `4800` mm | `>= 3600` mm | **PASS** |
| Minimum Doorway Clear Width (`最小门洞净宽`) | `1800` mm (`0 blocked`) | `>= 1600` mm (`0 blocked`) | **PASS** |
| Minimum Prop-to-Prop Clearance (`家具最小净距`) | `690` mm (`0 overlaps`) | `>= 350` mm (`0 overlaps`) | **PASS** |
| Minimum Interior Wall Clearance (`家具距墙净空`) | `310` mm (`0 wall clips`) | `>= 120` mm (`0 clips`) | **PASS** |

## 2. All 18 Outer Macro Cities (`R14–R31`) Cutaway Interior Matrix (`外域18城剖面建筑逐城审计`)

| Region | Wave | Flagship Cutaway Building (EN / 中文) | Rooms (BFS) | Doors | Props | Min Ceil | Min Span | Min Door | Min Prop Clr | Min Wall Clr | Clips/Ovl/Blk | Status |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|:---:|:---:|
| `R14` Lin'an West Lake | W1 | West Lake Longjing Tea-Pavilion Hall (`西湖龙井品茗正堂`) | 3/3 | 4 | 13 | 3800 mm | 4800 mm | 1800 mm | 830 mm | 350 mm | `0/0/0` | **PASS** |
| `R15` Chengdu Brocade | W1 | Yizhou Jiaozi Currency & Brocade Guild Hall (`益州交子蜀锦公所`) | 3/3 | 4 | 13 | 4000 mm | 4800 mm | 1800 mm | 770 mm | 310 mm | `0/0/0` | **PASS** |
| `R16` Dunhuang Mogao | W1 | Dunhuang Mogao Caravan Inn (`敦煌莫高胡商驿馆`) | 2/2 | 2 | 10 | 3600 mm | 4920 mm | 1800 mm | 950 mm | 840 mm | `0/0/0` | **PASS** |
| `R17` Luoyang Longmen | W2 | Luoyang Longmen Sutra Library (`洛阳龙门藏经诗阁`) | 3/3 | 4 | 13 | 4200 mm | 4800 mm | 1800 mm | 690 mm | 350 mm | `0/0/0` | **PASS** |
| `R18` Yangzhou Canal | W2 | Lianghuai Grand Canal Salt-Commission Hall (`两淮运河盐运司堂`) | 2/2 | 2 | 9 | 3850 mm | 6660 mm | 2000 mm | 1500 mm | 580 mm | `0/0/0` | **PASS** |
| `R19` Yanyun Pass | W2 | Juyong Pass Frontier Garrison Command Hall (`居庸雄关镇边军署`) | 2/2 | 2 | 10 | 3600 mm | 4920 mm | 1800 mm | 873 mm | 880 mm | `0/0/0` | **PASS** |
| `R20` Guangzhou Fanfang | W3 | Guangzhou Fanfang Maritime Spice Exchange (`广州番坊市舶香料堂`) | 3/3 | 4 | 13 | 4000 mm | 4800 mm | 1800 mm | 890 mm | 350 mm | `0/0/0` | **PASS** |
| `R21` Mount Tai | W3 | Mount Tai Southern-Gate Imperial Ritual Hall (`东岳泰山封禅云殿`) | 2/2 | 2 | 10 | 4400 mm | 4920 mm | 1800 mm | 1011 mm | 900 mm | `0/0/0` | **PASS** |
| `R22` Yuelu Academy | W4 | Mount Heng Yuelu Academy Lecture Hall (`南岳岳麓书院明伦堂`) | 3/3 | 4 | 13 | 4000 mm | 4800 mm | 1800 mm | 910 mm | 350 mm | `0/0/0` | **PASS** |
| `R23` Jianmen Pass | W4 | Jianmen Pass Shu-Road Garrison Armory (`剑门雄关金牛军械署`) | 2/2 | 2 | 9 | 3450 mm | 6660 mm | 2000 mm | 1560 mm | 620 mm | `0/0/0` | **PASS** |
| `R24` Baidi Three Gorges | W4 | Baidi Citadel Qutang River-Watch Shrine Hall (`白帝孤城托孤观澜堂`) | 2/2 | 2 | 10 | 3800 mm | 4920 mm | 1800 mm | 1044 mm | 900 mm | `0/0/0` | **PASS** |
| `R25` Jingdezhen Kilns | W5 | Jingdezhen Porcelain Guild Hall (`景德镇御窑青白瓷行`) | 3/3 | 4 | 13 | 4000 mm | 4800 mm | 1800 mm | 910 mm | 310 mm | `0/0/0` | **PASS** |
| `R26` Yellow Crane Tower | W5 | Wuchang Yellow Crane Tea Pavilion Hall (`武昌黄鹤江汉茶诗楼`) | 2/2 | 2 | 9 | 4250 mm | 6660 mm | 2000 mm | 1520 mm | 620 mm | `0/0/0` | **PASS** |
| `R27` Lushan White Deer | W5 | Lushan White Deer Lecture Hall (`庐山白鹿洞礼圣讲堂`) | 3/3 | 4 | 13 | 4000 mm | 4800 mm | 1800 mm | 750 mm | 310 mm | `0/0/0` | **PASS** |
| `R28` Bianhe Canal Lock | W5 | Bianhe Grand Canal Lock-Master Tally Hall (`汴河复闸发运司署`) | 2/2 | 2 | 9 | 3650 mm | 6660 mm | 2000 mm | 1500 mm | 620 mm | `0/0/0` | **PASS** |
| `R29` Cangzhou Salt Granary | W5 | Cangzhou Salt Customs Counting-House (`沧州御河盐税算署`) | 2/2 | 2 | 10 | 3600 mm | 4920 mm | 1800 mm | 892 mm | 860 mm | `0/0/0` | **PASS** |
| `R30` Luzhou Tea Post | W5 | Luzhou Tea-Horse Post Hall (`庐州茶马官驿正堂`) | 2/2 | 2 | 9 | 3650 mm | 6660 mm | 2000 mm | 1420 mm | 620 mm | `0/0/0` | **PASS** |
| `R31` Zigong Salt Well | W5 | Zigong Brine-Master Courtyard Hall (`自贡卓筒盐井工坊堂`) | 3/3 | 4 | 13 | 3800 mm | 4800 mm | 1800 mm | 830 mm | 410 mm | `0/0/0` | **PASS** |

## 3. Macro Architectural Pad Exclusion Zones & Live `continent_pcg` Pebble Suppression (`宏城台基碎石清理`)

Scanned **`2278`** live `24 m × 24 m` Ring 0/1 continent chunks (`seed=42`) overlapping all **`18`** `MacroPadExclusionZone`s (circular plateau radius + `2.0 m` rim guard + cutaway building footprint + `3.0 m` stone apron):

| Suppression Metric (清理指标) | Before Suppression (`过滤前`) | After Suppression (`过滤后`) | Live `generate_song_continent_chunk` (`实机区块`) |
|---|---:|---:|---:|
| Raw Continent-PCG Pebble Candidates Scanned (`扫描候选碎石`) | `5440` | `3191` retained (`2249` suppressed) | `0` pad rocks spawned |
| Macro-Pad & Cutaway-Footprint Pebble Intrusions (`台基侵入碎石`) | **`2249` intrusions** | **`0` intrusions** | **`0` intrusions** |
| Macro-Pad Rim Straddling Trees (`边缘侵入树木`) | guarded | guarded | **`0` intrusions** |

| Region | Pad Center `(x, z)` | Guarded Pad Radius | Cutaway Building Guard AABB `(x; z)` | Live PCG Pebbles Suppressed |
|---|---:|---:|---|---:|
| `R14` Lin'an West Lake | `(1850 m, 2200 m)` | `98.0 m` | `[1857.5..1878.5 m; 2207.9..2224.5 m]` | **`110`** |
| `R15` Chengdu Brocade | `(-3200 m, 1650 m)` | `98.0 m` | `[-3226.5..-3205.5 m; 1627.9..1644.5 m]` | **`105`** |
| `R16` Dunhuang Mogao | `(-4800 m, -2100 m)` | `102.0 m` | `[-4827.3..-4808.7 m; -2094.1..-2077.1 m]` | **`220`** |
| `R17` Luoyang Longmen | `(-1450 m, -1600 m)` | `96.0 m` | `[-1474.5..-1453.5 m; -1588.1..-1571.5 m]` | **`199`** |
| `R18` Yangzhou Canal | `(2100 m, 650 m)` | `96.0 m` | `[2109.9..2130.1 m; 657.1..670.9 m]` | **`102`** |
| `R19` Yanyun Pass | `(-650 m, -3900 m)` | `98.0 m` | `[-643.3..-624.7 m; -3892.1..-3875.1 m]` | **`211`** |
| `R20` Guangzhou Fanfang | `(1600 m, 4600 m)` | `98.0 m` | `[1605.5..1626.5 m; 4573.9..4590.5 m]` | **`109`** |
| `R21` Mount Tai | `(3400 m, -1500 m)` | `102.0 m` | `[3374.7..3393.3 m; -1492.1..-1475.1 m]` | **`118`** |
| `R22` Yuelu Academy | `(-400 m, 3500 m)` | `98.0 m` | `[-394.5..-373.5 m; 3475.9..3492.5 m]` | **`102`** |
| `R23` Jianmen Pass | `(-3600 m, -200 m)` | `98.0 m` | `[-3626.1..-3605.9 m; -190.9..-177.1 m]` | **`101`** |
| `R24` Baidi Three Gorges | `(-1850 m, 2650 m)` | `98.0 m` | `[-1843.3..-1824.7 m; 2625.9..2642.9 m]` | **`98`** |
| `R25` Jingdezhen Kilns | `(3600 m, 2400 m)` | `98.0 m` | `[3607.5..3628.5 m; 2377.9..2394.5 m]` | **`106`** |
| `R26` Yellow Crane Tower | `(-400 m, 1750 m)` | `98.0 m` | `[-426.1..-405.9 m; 1729.1..1742.9 m]` | **`108`** |
| `R27` Lushan White Deer | `(3400 m, 4200 m)` | `98.0 m` | `[3373.5..3394.5 m; 4177.9..4194.5 m]` | **`102`** |
| `R28` Bianhe Canal Lock | `(1450 m, -1600 m)` | `98.0 m` | `[1423.9..1444.1 m; -1592.9..-1579.1 m]` | **`104`** |
| `R29` Cangzhou Salt Granary | `(1550 m, -3750 m)` | `98.0 m` | `[1556.7..1575.3 m; -3744.1..-3727.1 m]` | **`104`** |
| `R30` Luzhou Tea Post | `(4100 m, 500 m)` | `98.0 m` | `[4073.9..4094.1 m; 479.1..492.9 m]` | **`148`** |
| `R31` Zigong Salt Well | `(-3400 m, 3600 m)` | `98.0 m` | `[-3394.5..-3373.5 m; 3577.9..3594.5 m]` | **`102`** |

## 4. Anti-Tautology Negative Controls (`防自证反例校验`)

| Negative Control Probe (反例探针) | Injected Defect (注入缺陷) | Observed Auditor Behavior (实测拦截行为) | Verdict |
|---|---|---|:---:|
| Control (a1): Narrow Doorway (`窄门洞反例`) | Jingdezhen interior archway narrowed to `900 mm` (`< 1,600 mm`) | `audit_macro_city_interior` REJECTED (`narrow_doorways = 1`) | **PASS** |
| Control (a2): Wall-Clipping Prop (`道具穿墙反例`) | Dunhuang Room 0 solid prop shifted into West wall (`x = min_x + 100 mm`) | `audit_macro_city_interior` REJECTED (`wall_clips = 1`) | **PASS** |
| Control (b): Injected Pad Pebbles (`台基注入碎石反例`) | `36` injected pad pebbles (`2/city`) + `18` wilderness pebbles (`54` total) | Detected `36` pre-intrusions -> suppressed `36` -> **`0`** post-intrusions (`18` wild retained) | **PASS** |

---
*Generated deterministically by `jianghu_bench --m102-macro-interiors-audit` | Canonical `StateHash`: `844a7eba90fa8b9f668dc7cd26817122802f62621f63f42fa891488375a9116a`.*
