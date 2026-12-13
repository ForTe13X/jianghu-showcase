# 行者江湖 (Jianghu) — M39 Deep Living Song Routine, Non-Puppet Animation Overhaul, 67M+ Compositional Equipment + Import/Export Supply Chain, God-Tier Gastronomy & Calligraphic Richness Audit

- **Date**: 2026-12-12
- **Machine**: Windows 11 · AMD Ryzen AI MAX+ 395 w/ Radeon 8060S (16C/32T, 95.6 GiB RAM) · **NVIDIA GeForce RTX 4090** (Vulkan `621.40`)
- **Verification Status**: **`47 / 47` unit tests PASS** (`jianghu_core` 8/8, `jianghu_sim` 30/30, `jianghu_world` 9/9) · **`0` `clippy --all-targets -- -D warnings` warnings** · **`0 / 1,080` track anomalies** · **`0` runtime/shader/GLB/PNG `ERROR` lines**

---

## 1. Six Root Causes of Stuttering / Puppet Movement — Diagnosed & Eliminated

| # | Root Cause (Pre-M39) | M39 Structural Fix | Verified Result |
|---|---|---|---|
| 1 | Rigid vertical `bob` (`12 cm`), `sway`, `stride_twist`, and `rig_tf.scale.y` stretch stacked ON TOP of foot-pinned 27-joint HM08 skeletons | Stripped all rigid pogo-bob / sway / scale-stretch whenever HM08 armature is active (`actors.rs`) | Feet planted smoothly on stone/bridge deck (`Max \|foot_gap\| = 0.000 m`) |
| 2 | Instantaneous 1-frame `sim_yaw_quat` snapping (`16 ms`) | Added `HeroMotionSmoother` & `NpcMotionSmoother` with critically-damped shortest-arc yaw (`13.5 s⁻¹` / `10.5 s⁻¹`) + natural inertial turn banking | Zero puppet snap turns; graceful curved banking |
| 3 | Hardcoded Walk/Run clip speeds + binary speed threshold chatter | Velocity-hysteresis locomotion tiers (`Idle ↔ Walk ↔ Run`) + exact stride-speed locking (`v_mps / 1.40` walk, `v_mps / 2.75` run) + silky `0.22–0.32 s` `AnimationTransitions` | Zero foot-skating and zero idle/walk flicker |
| 4 | Blender glTF `export_frame_step=2` + `export_optimize_animation_size=True` dropped 50% of skeletal keyframes | Re-baked all 6 HM08 GLBs at `export_frame_step=1`, `export_optimize_animation_size=False` with `40–48`-frame harmonic C² cycles (`bake_m38_song_characters_blender.py`) | Continuous full-rate smooth limb kinematics |
| 5 | Random `cycle * 11213` 2.5 s NPC direction hops + un-capped repulsion velocity spikes in `sim.rs` | Replaced with smooth capped `turn_towards_u16` angular steering, arrival deceleration & Hongqiao road-graph pathing (`life_sim.rs`, `sim.rs`) | Natural street promenading across `清河虹桥` (`m39_09`) |
| 6 | 16-frame/clip HM08 GPU-VAT with fixed cycle rates | Doubled VAT density to **`128` frames (`32` frames/clip, `1,267` verts, `2,332` tris)** + dynamic `frames_per_clip` & velocity-locked playback (`crowd_vat.rs`) | Fluid macro crowd motion in 3 instanced GPU batches |

---

## 2. Deep Real-Life Northern Song Character Simulation (`life_sim.rs`)

- **32 Bound Live Tier-0 Residents** across **8 Kinship Households** (`郑氏厨家`, `陆氏茶室`, `苏氏糖坊`, `武氏食铺`, `赵氏农户`, `林氏书香`, `孙氏医馆`, `欧氏铁铺`) with shared household savings, mutual-aid stipends (`< 60文`), and wage savings deposits.
- **8-Axis Physiology & Weather Reactivity**: continuous hunger, thirst, fatigue, warmth, hygiene, social need, health, and stress drift under dynamic Northern Song `AmbientWeather` (`晴朗和风`, `盛夏酷暑`, `微雨润街`, `秋风寒凉`) triggering rain sheltering under eaves, summer ice-drink craving (`冰雪冷元子`), and winter hot-pot craving (`拨霞供`).
- **Closed-Loop Real-World Mechanisms**:
  - `回春堂` clinic illness triage (`health_bps < 7,400`), fee payment & recovery;
  - Pairwise `叉手礼` face-to-face neighbor greetings & live town rumor propagation (`57+` rumors spread in showcase);
  - Apprentice craft mastery progression (`craft_skill_bps`) raising real workshop wages;
  - Northern Song `2%` `商税` commercial tax remitted from culinary sales to Yamen treasury funding watchman/constable stipends (bit-exact copper conservation unit-tested!);
  - Multi-hop `清河虹桥` road-graph pathing + animated **`朱漆三层食盒`** takeout runners physically carrying swinging lacquer food-boxes from `清河酒楼` across the bridge (`m39_09`, `m39_12`);
  - Authentic Song night-market schedule (no evening curfew — citizens bustle through `酉–戌时` at `州桥夜市`, retiring after midnight `子–丑时`) + personal life diaries in `行旅·百业`.

---

## 3. `67,108,864+` Compositional Wuxia Equipment Engine & 4-Corridor Import/Export Supply Chain

- **Design Study**: [WUXIA_EQUIPMENT_ITEM_1M_PIPELINE_STUDY.md](../../docs/design/WUXIA_EQUIPMENT_ITEM_1M_PIPELINE_STUDY.md)
- **Deterministic 64-Bit `ItemDna` Engine** (`jianghu_core::equipment_catalog`):
  - `32` archetypes × `8` templates = `256` base forms × `16` lineages × `8` domain-locked materials × `8` tempers × `16` prefixes × `16` suffixes = **`67,108,864`** coherent non-slop semantic types (**`1,073,741,824`** with *Tianlong Babu* `16` `雕纹` engravings).
  - Strictly enforces **material-domain coherence** (`MetalBlade / Hardwood / SilkTextile / JadeRelic / BambooPaper`) and **two-strata tier gating** (`1★–3★` authentic historical Northern Song → `4★–6★` Wuxia mythic).
- **4-Corridor Import/Export Supply Chain** (`jianghu_sim::trade_supply`):
  - `明州市舶司` (Maritime Silk Road: exports Song celadon/brocade → imports Damascus wootz steel, spices, tortoise shell, pearls)
  - `河西走廊·茶马丝路` (Tea-Horse Caravan: exports Jianxi tribute tea → imports Western Xia cold iron, Hotan jade, Tianshan ice-silk)
  - `江南大运河漕运` (Grand Canal Tribute: silk, celadon, white rice, tea)
  - `燕云北境矿林道` (Northern Ore & Timber: charcoal, iron ore, pine, pelts)
  - Dynamic scarcity price elasticity (`0.65×–2.10×`), Balance of Trade ledger (`出口 16,770文 · 进口 15,140文 · 顺差 +1,630文 · 商税 1,434文` in `m39_12`), and per-item `ItemSupplyChainTrace` displayed live on the TLBB Hover Exposition Card (`m39_04`).

---

## 4. God-Tier Northern Song Gastronomy & Indoor/Outdoor Calligraphic Richness

- **Historical Study**: [SONG_GASTRONOMY_CULINARY_STUDY.md](../../docs/design/SONG_GASTRONOMY_CULINARY_STUDY.md) (synthesizing *Dongjing Menghua Lu*, *Shanjia Qinggong*, *Wushi Zhongkuilu*, *Beishan Jiujing*, and *Daguan Chalun*).
- **Simulation (`jianghu_sim::gastronomy`)**: **`36` authentic Song creations** across 6 categories (`珍馐名菜`, `汤饼面食`, `市井小食`, `茶果细点`, `北山名酒`, `点茶熟水`), `24` ingredients with terroir/freshness/preservation, winter `冰窖` ice reserves (5× freshness slowdown), 5-stage deterministic thermal chemistry pipeline (`选材→刀工→腌酿→火候→盛器` scored on `色·香·味·形·器` + Five Flavors `酸苦甘辛咸`), and 6 shichen societal culinary events.
- **Blender 5.3 3D Hero Culinary Assets** (`rust/assets/models/m39_gastronomy/`):
  - `song_banquet_feast_set.glb` (`172.9 KB`): Ru Ware `蟹酿橙`, Longquan `东坡焖肉`, Ding Ware `宋嫂鱼羹`, Qingbai wine ewer & cups;
  - `song_diancha_tea_set.glb`: Hare's-Fur `建盏` with snowy foam, bamboo `茶筅`, silver `汤瓶`, 3 blooming pink `荷花酥`, `桂花糖蒸酥酪`;
  - `song_night_market_stall.glb` (`236.3 KB`): timber stall, indigo awning, glowing charcoal hearth, cast-iron wok, 3-tier bamboo steamers with `炊饼/馒头`, hanging `五香卤鹅`, wine jars, and `铜箍冰鉴` ice tub;
  - `song_lacquer_foodbox.glb` (`58.9 KB`): 3-tier cinnabar-and-gold `朱漆三层食盒` carried live by takeout runners!
- **Indoor & Outdoor Calligraphic Signage (`rust/assets/textures/m39_signage/`, `14` PNGs via `noto_serif_sc_song.ttf`)**:
  - **Outdoors**: `清河酒楼` plaque + twin crimson couplets (`蟹酿金橙香满座` / `酒浮流霞醉清河`) + `樊楼流霞` wine flag, `晓市炊饼摊` (`武大炊饼`) banner, twin-post Song archways for `建盏茶坊` (+ `七汤点茶` banner) & `州桥夜市` (+ ice-drink/snack banners), plus `回春堂药坊`, `玄铁打铁铺`, and `栖霞书院` plaques.
  - **Indoors (`清河酒楼 1F/2F`, `回春堂`, `玄铁打铁铺`, `栖霞书院`)**: `樊楼正店 · 时令水牌` full Song price board, silk-mounted Su Dongpo hanging scrolls (`大江东去浪淘尽 / 慢著火少著水 · 元丰五年苏轼书`), and indoor gilt plaques (`m39_02`, `m39_03`).

---

## 5. Showcase Capture & 100K Performance Benchmarks

| Metric | Verified Value |
|---|---|
| Video Artifact | [jianghu_m39_living_gastronomy.mp4](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-12-m40/jianghu_m39_living_gastronomy.mp4) (`1,080` frames, `36.0 s @ 30 fps`, `1920×1080`, `56.56 MiB`, `15.0 capture fps`, `50` spatial SFX cues) |
| Track & Runtime Stability | **`0 / 1,080` track anomalies**, `Max \|foot_gap\| = 0.000 m`, **`0` runtime/shader/GLB/PNG `ERROR` lines** |
| Photorealism QA (`M39_LIVING_GASTRONOMY_QA.md`) | Composite **`84.6 / 100`** (Detail **`93.6`**, Lighting **`86.9`**, Neon `0.17%`; peak 3D world shots: `m39_09 = 95.5`, `m39_10 = 92.3`, `m39_14 = 91.4`, `m39_15 = 90.7`, `m39_11 = 88.3`, `m39_08 = 85.9` — all 6 PASS; UI menu frames `m39_04–07, 12–13` reflect dark matte scroll background) |
| 100K `SimWorld` Tick (with M39 life/gastronomy/trade active) | **Mean `0.272 ms/tick`** (`p50 = 0.238 ms`, `p95 = 0.425 ms`, `98.4%` 60 Hz headroom; SoA RAM `7.06 MiB`, `74.0 B/agent`) |
| Zen 5 SIMD/ASM & 20M Empire Frontier | `AVX-512 VBMI` **`18.00×`**, `AVX-512 VNNI` **`10.37×`**, `LISP_AOT` **`11.76×`**, `TIMING_WHEEL` **`57.28×`**, `20M` Empire `610.4 MiB` @ **`0.074 ms/tick`** (`99.6%` headroom) |
