# Retro Wuxia MMORPG Design Distillation — *《天龙八部》* (*Demi-Gods and Semi-Devils*)

- **Primary Archive Studied**: `https://www.bilibili.com/video/BV18K4y1k7og/?p=21` (`《天龙八部》游戏背景音乐主题曲、精选BGM、场景音乐合集！`, 90-part multi-zone BGM archive, published `2020-04-30`, uploader `喵咪哦喵`)
- **Primary Frame Inspected**: Part 21 (`21P 明教`, `01:27 / 01:40`, `光明殿 (98, 55)`) — axial sect sanctuary under a ~42–45° oblique elevated camera.
- **Why It Fits *行者江湖***: *《天龙八部》* (TLBB) shares the exact **Northern Song Dynasty** cultural canvas (Dali, Suzhou, Luoyang, West Lake, Yanmen Pass, merchant towns, martial sects, rivers & frontier passes) and nearly the exact **oblique elevated camera angle** of our Bevy `0.20.1` client (`CAMERA_OFFSET = (36, 43, 40)`).

---

## 1. Seven Core Essences to Distill & Adapt

| # | TLBB Principle Observed | Why It Endures | Concrete Implementation in *行者江湖* (M5+) |
|---|---|---|---|
| 1 | **Zone- & Mood-Bound Pentatonic BGM Leitmotifs** | The archive spans 90 scene tracks (old Suzhou, West Lake vs. Night West Lake, Luoyang, Luoyang Bank, Ming Cult Hall, Shaolin, Wudang, Xiaoyao, Yanmen Pass). Players recall entire maps instantly from a 4-bar modal melody. | Replace the single ambient D-major loop in `audio_synth.rs` with 4 procedural Northern Song modal leitmotifs (`MarketDay` bright D-gong guzheng + flute harmonics, `SectCourtyard` grave A-yu temple bell + deep guqin + pulse drum, `GardenDusk` wistful night-lake pipa arpeggio, `CombatFrenzy` driving war-drum ostinato) that crossfade cleanly by player zone, time of day, and active threat in both offscreen WAV muxing and live `--play`. |
| 2 | **Dark Concentric Ceremonial Paving & Torch Contrast** | `光明殿` grounds the hero on deep charcoal-plum radial fan-stone medallions bordered by flickering standing flame braziers. Bright firelight, weapon glow, and overhead labels pop instantaneously with zero ground noise fatigue. | Add procedural `512×512` radial concentric carved stone medallion plazas (diffuse + tangent-space normal map) at focal gathering points (`清河长街` crossing, `幽篁古刹` forecourt, east martial yard) paired with live animated 3D flame plumes atop every `BronzeBrazier`. |
| 3 | **High-Readability Ground-Projected Elemental VFX** | Broad wuxia bursts telegraph lethal geometry straight on the floor plane (jagged glowing lava fissures spreading radially across paving stones for Ming Cult fire bursts) instead of featureless translucent spheres. | Replace flat cream-bright circular washes in `FireMeteorLotus` with a sharp obsidian-basalt and glowing magma radial fissure web (`decal_molten_crack`) layered beneath sculpted flame petals and sumi-ink smoke borders. |
| 4 | **Two-Line Color-Coded Overhead Titles & Legend Identity** | Standing inside `光明殿`, every NPC communicates hierarchy in under 0.5 s with zero dialog clicks: warm gold upper epithet (`明教教主`, `光明左使`, `明教护火使者`, `明教武功师`) above an ice-blue given name (`林世长`, `方腊`, `虎万春`), while the player carries a cyan nameplate under an earned gold crest epithet. | Project pooled, decluttered world-space two-line CJK titles above the hero (`❖ 清河游侠 ❖` / `行者·墨鸣`) and up to 10 nearby named NPCs, bosses (`黑风匪首` / `铁面阎罗`), constables (`六扇门捕头` / `沈青崖`), innkeepers (`酒楼掌柜` / `陆三娘`), and physicians (`坐堂名医` / `孙济世`), paired with crisp floating combat damage numbers (`-86`, `暴 -172`, `格挡`). Auto-hidden in dense `>300` crowd stress scenes so labels never overlap into clutter. |
| 5 | **Hero Centerpiece Readability (Weapon Aura & Foot Ring)** | Even across a richly textured hall crowded with banners and guards, the player's blazing active-element polearm and subtle hugging aura ring lock eye focus within a single glance. | Drive a glowing multi-ribbon elemental aura along the hero's Jianghu Dao matching the currently armed Offering page (jade gale / molten flame / thunder gold) plus a sleek rotating segmented *bagua* foot ring while charging `RT` or holding `蓄力诀`. |
| 6 | **Framed Corner Radar Minimap with Live Coordinates** | Top-right `光明殿 98 55` anchors an ornate bronze-trimmed circular minimap displaying exits, landmark layouts, and color-coded dots so players effortlessly orient during freeform exploration and combat. | Add a compact antique-bronze-trimmed live minimap panel (`124×124 px`) topped with live integer-meter coordinates (`清河长街 (X, Z)`), displaying the Qinghe canal, *Hongqiao* bridge, major cutaway halls, lotus pond, cruising grain barges, rotated player facing pip, friendly NPC pips, and pulsing crimson hostile/boss pips. |
| 7 | **Living-World Rumor Marquee & Color-Coded Channel Log** | Even during calm exploration, the top marquee (`[江湖宵小]来袭，请各位门下弟子速回门派肃清来敌`) and bottom-left channel feed (with coordinate clues like `(113, 219)`) convey a vast, bustling Song Dynasty world continuing beyond screen edges. | Bridge deterministic `T2` macro world events from our 100,000-agent 23-circuit / 320-county simulation into color-coded classic channel lines (`【江湖】` emerald, `【告急】` crimson-gold, `【市井】` amber, `【战报】` ivory) with coordinates inside the compact live feed — without bloating the viewport with a duplicate chat window. |

---

## 2. Retro MMORPG Anti-Patterns Explicitly Discarded

- **No cash-shop / daily-event icon bloat**: The top-right cluster of two rows of red-dotted circular event/store icons and overlapping 2-row buff micro-squares visible in modern classic TLBB (`final_step_28.png`) is rejected in favor of clean translucent jade-ink panels with refined antique-bronze (`#C8A45D`) hairline borders.
- **No numerical stat inflation or pay-to-win gem walls**: Keep compact, readable integer martial vitality and damage scales (`420 HP`, `20–180` hit damage) rather than multi-million HP pools (`2.4M HP` / `全四带五` gemming).
- **No static tab-target dice combat**: Preserve our responsive real-time joystick/mouse-aim action combat and Soul Sacrifice (PSV)-style 3-page × 3-slot Offering Deck (`LB`/`RB` + `X`/`Y`/`B` + `RT` charge/release), indoors and outdoors with full prop destruction.
- **No floating nameplate soup in huge crowds**: Cap simultaneous projected labels tightly by distance and automatically suppress ambient NPC labels whenever `tier0_count > 300`.
- **No low-poly 2007 full-bright texturing**: Pair TLBB's bold atmospheric warmth and value discipline with Bevy `0.20.1` physical `AgX` lighting, `Atmosphere::earth` sky IBL, GTAO SSAO, `ContactShadows`, tangent-mapped KTX2 PBR materials, concave tiled roofs, and alpha-cutout botanical foliage.

---

## 3. Future Multi-Zone Roadmap Alignment

- **Distinct City & Sect Biomes** (modeled on TLBB's spatial variety across our 23 historical circuits): Jiangnan white-wall canal ward (Suzhou / Qinghe), imperial lantern avenue & market (Kaifeng / Luoyang), bright sandstone flame-sect courtyard (`明教` homage), misty pine terrace (`武当` homage), lakeside night pavilion (West Lake), and wind-scoured northern frontier pass (Yanmen Pass) — each carrying its own modal leitmotif, palette grade, and `T2` macro rumor pool.
- **Dynamic Emergent County Events**: Promote rumor broadcasts (`黑风宵小来袭`, `漕运大帮入港`, `栖霞诗会`) into playable timed open-world encounters pinned directly onto the bronze radar minimap with waypoint bearing indicators.

---

## 4. Classic *《天龙八部》* Skill, Equipment & Cultivation Architecture (Zero-P2W Reimagining)

TLBB's progression triad endured for nearly two decades because every system reinforced **sect identity, build craft, and long-horizon martial flavor**—its fatal flaw was gating progression behind exponential cash-shop gem tiers (`全四带五` → `重楼`) and destructive upgrade gambling. We preserve the structural craft inside `jianghu_core`'s deterministic integer reducer with **strictly bounded, fair, non-monetized curves**:

### 4.1 Four-Element Mastery (`冰 / 火 / 玄 / 毒`) & `心法` Heart-Method Manuals
- **Four Elemental Affinities** mapped cleanly onto fixed-point basis points (`bps`):
  - **烈火 (Fire)** — explosive radial lava fissures, escalating melee ramp (`怒火连斩` style stacking damage per consecutive hit in window), burn DoT.
  - **玄冰 (Ice)** — wide crystal cones, chill slow, brief freeze lockdown, shatter bonus on chilled targets.
  - **玄雷 (Xuan / Thunder)** — high-burst sky strikes, posture shred (`破势`), lightning bounce chains.
  - **幽毒 / 罡风 (Poison / Gale)** — agile throwing fans, armor-corroding venom ticks, deflect counter pressure.
- **Balanced `Attack / Resist / Shred (减抗)` Math**: Keep resistances and shred clamped inside tight tactical bounds (`0..=4_500 bps`) so element specialization creates exciting rock-paper-scissors matchups without ever rendering a character immune (`0` damage) or one-shotting purely from stat disparity.
- **Heart-Method Manuals (`心法` Scrolls)**: Each school grants 6–7 learnable martial manuals (basic stance, core signature strikes, defensive/mobility utility, passive breath cultivation, and peak ultimate) unlocked through sect mentorship, sparring, exploration manuals, and martial insight earned in real combat—never paywalled.

### 4.2 Crafted Star Equipment (`手工装备`) & Deterministic Qi-Jade Inlay (`灵玉 / 铭文`)
- **8 Song Equipment Slots**: `兵刃` (Weapon), `锦袍` (Robe/Uniform), `冠笠` (Headgear/Douli), `护腕` (Bracers), `腰带` (Sash Belt), `履靴` (Boots), `玉佩` (Jade *Bi* Pendant), `典籍` (Treatise).
- **Artisan Crafting Joy Without Whale Gambling**: Gathering regional Song timber, mineral ores, silk, and herbs across the 23 circuits feeds smithing, tailoring, and jade-carving benches (`百工坊巷`) to forge `1★–6★` named pieces displaying their maker's mark and rolling 2–4 build-defining integer affixes (`体力` vitality, `身法` agility/crit, `会心` crit rate, `冰/火/玄/毒攻`, `减抗`, `聚气/减冷却`).
- **Deterministic Slotting & Grindable Tiered Gems (`灵玉 I–VI`)**: Keep zero real-money purchase paths and **zero breakage gambling**, while fully honoring the genre's joy of farming, hoarding, and inventory optimization! Gems drop in grades **`I`–`VI`** (`1阶–6阶`, scaling `1.00×` → `3.25×` with `ELEM_STAT_CAP_BPS = 6_500` in PvE raids and normalized `4_500 bps` fairness in PvP brackets), swap **100% losslessly** across 3 sockets per piece, and upgrade deterministically via **`三合一` (3-into-1) synthesis (`KeyH`)** using farmed surplus gems.

### 4.3 Five-Tier Loot Rarity, Hoarding Pleasure & Raid Content Matrix (Zero-P2W Grinding Core)
Grinding and inventory curation are core pillars of ARPG/wuxia longevity—every tier of wealth must come strictly from **conquering complex locations, defeating bosses, exploring hidden vaults, and artisan forging** (`RngStreamId::Loot`):

| Rarity Tier | Label | Star Span | Color Cue | Primary Sources |
|---|---|---|---|---|
| Tier 0 | `凡品` Common | `1★–2★` | Warm Stone | Street thugs, wildlings, starter salvage |
| Tier 1 | `良品` Fine | `3★` | Jade Green | Roadside outposts (`哨所`), field minibosses, craft floor |
| Tier 2 | `珍品` Rare | `4★` | Cobalt Azure | Mountain strongholds (`山寨`), multi-room ruins, open-socket bases |
| Tier 3 | `绝品` Epic | `5★` | Royal Amethyst | Walled fortresses/castles (`孤堡`), underground dungeons (`地牢`), named captains |
| Tier 4 | `传世` Mythic | `6★` | Imperial Gold | Multi-wing underground palaces (`地宫`), hidden sanctum bosses, masterwork crits |

- **Hoarding & Inventory Management Loop**:
  - **Spare Equipment Vault (`stash_gear`)**: Collect high-star base rolls, open-socket drops, and maker/raid provenance marks (`欧冶诚`, `昭陵地宫`, `伏牛山寨`, `青州废堡`, `汴渠暗城`, `断碑古刹`) for build swapping, smelting, and comparison.
  - **Graded `灵玉` Gem Pouch (`spare_jades`)**: Stack `I–VI` `寒泉 / 朱砂 / 紫电 / 青霜 / 破障 / 玄琥 / 流风 / 明镜` gems dropped in raids and click/press `H` for crisp `三合一` deterministic synthesis bursts.
  - **Song Treasures & Collectible Curios (`treasures`)**: Named historical relics (`秘色青瓷莲盏`, `前朝海兽铜镜`, `雁门玄铁残令`, `敦煌飞天残卷`, `南海夜明鲛珠`, `西夏鎏金残印`, `黑风寨密账`) carrying rarity tiers, site provenance, and copper coin (`文`) appraisal value—driving collector sets, display shelves, and estate funding in future milestones.
- **Escalating Raidable Destinations (Provenance seeded in M6 → Playable Multi-Wing Architecture in M7)**:
  1. `黑风外哨` (**哨所** Outpost) — timber watchtower, palisade chokepoint, alarm gong, loot chest.
  2. `伏牛山寨` (**山寨** Stronghold) — terraced hillside gatehouse, barracks, powder depot, chief hall.
  3. `断碑古刹` (**秘窟** Hidden Ruins) — overgrown cliffside temple courtyard hiding sunken stone vault doors.
  4. `青州废堡` (**孤堡** Fortress / Castle) — stone ramparts, murder-hole inner bailey, armory wing, garrison captain.
  5. `汴渠暗城` (**地牢** Dungeon) — torch-lit brick drainage sluices beneath the canal, locked cells, smuggler cache.
  6. `昭陵地宫` (**地宫** Underground Palace) — subterranean spirit-way colonnade, trap-plate atrium, guardian terracotta/bronze sentinel, Imperial burial treasury (`传世` + `III–V` `灵玉` chase).

- **Meridians (`经脉`) & Companion Beasts (`珍兽`)**: Branching acupoint charts unlocked through meditation landmarks and boss trials (respec-free node swaps between agile, fortress, and elemental setups). Wild companion beasts (spotted sika deer, ridge hound, canal crane/falcon) act as diegetic world companions with subtle field utilities (foraging ping, sprint regen, distraction bark) instead of randomized breeding sinks.

---

## 5. *Marvel Future Fight* (MFF) — Isometric Skill Choreography, VFX & Art Production Study

*Marvel Future Fight* remains an industry benchmark for **elevated oblique-isometric action RPG skill feel, readable spectacle, and high-throughput hero art production**:

| Pillar | MFF Production Technique | Adaptation for *行者江湖* (M6+) |
|---|---|---|
| **Delay-Cancelable (`c` / `dc`) Combo Architecture** | Signature skills separate into 3 authored beats: **snap startup → lingering independent entity/field → finisher**. Players optimize rotations like `3c → 5dc → 4(proc)` where lingering beams, meteors, or clones keep hitting while the player flows seamlessly into the next attack! | Extend `OfferingSkill` with explicit `cancel_tick` and persistent world-space `SimSkillField` entities (lingering spinning blade vortexes, drifting burning flame pillars, multi-wave falling sword rain, pulsing thunder seals) so cancelling Page II `烈火拳` (`dc`) straight into Page I `横扫千军` triggers true simultaneous multi-element combos and elemental reactions (`冰 + 火 = 融爆`, `水/冰 + 雷 = 感电`). |
| **Signature `T3` / Awakened Rage Ultimate (`怒气绝学`)** | Casting regular skills charges a prominent glowing circular Rage gauge (`0–100%`). Unleashing the peak skill delivers a brief dramatic pose/micro-zoom pulse, temporary i-frame protection, towering layered elemental geometry, and sweeping arena impact. | Add a deterministic `rage_bps` (`0..=10_000`) circular medallion beside the `RT` charge box filled by skill hits, `dc` cancels, and Qi Guard deflects (`LT`). Triggering `LB + RB` / `KeyF` at `100%` unleashes the armed page's peak **绝学** (`万剑归宗` raining sword curtain, `九阳焚天阵` expanding magma caldera, `九霄引雷劫` sweeping storm pillars) with a crisp non-nauseating zoom pulse and full i-frame startup. |
| **Combat Window Synergy (`增伤/Proc` & `i-Frame`)** | Clear icon-glow timing rewards landing a heavy multi-hit skill *inside* a timed damage-proc window (`+140%–200%` for 1 skill), while brief vanish i-frames, guard-break immunity (`霸体` golden outline), and interruptible boss danger cones turn rotations into thrilling rhythmic reads. | Evolve `蓄力诀` into a visible glowing border proc indicator (`怒火/蓄劲`) lasting 1 full channeled/canceled burst (including `dc` lingering ticks!), add brief golden armor tint during Stage-2 charged releases (`霸体`), and keep crisp escalating hit-ramp (`怒火连斩` stacking counter). |
| **5-Layer Isometric VFX Readability Stack** | Every MFF burst composes cleanly without collapsing into a milky white disc: **(1)** sharp ground footprint/fissure decal, **(2)** dark silhouette rim / mask (`sumi-ink` for wuxia!), **(3)** sculpted opaque/semi-opaque animated core ribbon or projectile mesh, **(4)** selective HDR Fresnel rim/ember sparks (kept localized so AgX preserves rich chroma), and **(5)** fast dissipation ash, petals, or vapor drift. | Audit and rebuild remaining flat additive orbs/rings (especially `WhirlwindVortex` and `BladeArcWave`) onto this strict 5-layer recipe with capped per-layer AgX luminance, adding rising bamboo leaves, crimson lotus petals, sword silhouettes, and dark swirling sumi-ink drag trails. |
| **Shared-Rig Uniform Art Pipeline** | MFF scales to 250+ heroes and hundreds of uniforms by pairing **standardized base humanoid skeletal rigs** with swappable modular uniform meshes, silhouette-first reading (bold cape/collar/weapon proportions tuned for ~42° isometric viewing), muted base textile contrast beneath vibrant accent trims, and **uniform-driven skill visual variants** (1–2 signature skills swap geometry/element when equipping a new sect garment). | Author one canonical Blender armature (`rig_humanoid_song`) + quadruped rigs (`rig_deer`, `rig_wolf`) driving clean glTF skeletal clips (`idle`, `walk`, `run`, `charge`, `slash_a`, `slash_b`, `whirl`, `cast_ultimate`, `dash`, `hit`, `death`) shared across hero uniforms (`行者布衣`, `明火法袍`, `六扇门飞鱼服`, `栖霞青衫`) and NPC roles—letting equipped `锦袍` uniforms change both silhouette and signature Offering VFX tint/motif! |
| **Crisp Deterministic Stat Reducer + Zero-Clutter Character Drawer** | Everything compiles into clean inspectable stats with color-coded elemental badges (no spreadsheet fog during active play). | Add an optional toggleable `KeyC` antique-bronze **江湖行囊 / 心法谱** drawer displaying active `心法` rank, 4-element `冰/火/玄/毒` Attack/Resist/Shred bars, 8 equipped `手工装备` slots with deterministic `灵玉` inlays, and uniform preview—keeping active combat HUD uncluttered. |

---

## 6. M6 Implementation Priority Queue (Synthesizing M4 + TLBB + MFF)

1. **M6a — Delay-Cancelable (`c`/`dc`) Lingering Skill Fields + Elemental Reactions + `怒气绝学` Rage Ultimate** (`jianghu_sim` + `vfx.rs` + `hud.rs`): multi-wave persistent `SimSkillField` formations (`万剑归宗` falling sword rain, `九阳焚天阵` fissure caldera, `玄冰阵` icicle storm), `冰+火` melt burst & `冰+雷` superconduct arcs, `rage_bps` (`0..=10_000`) bronze gauge, `dc` cancel window indicator, and true 5-layer chromatic AgX VFX polish (eliminating residual white-cream overlap on `WhirlwindVortex`).
2. **M6b — Deterministic Non-P2W Cultivation & Gear Core (`心法` + `冰/火/玄/毒` + 8-Slot Crafted `手工装备` + `灵玉` Inlays + Toggleable `KeyC` Character Drawer)** (`jianghu_core` + `jianghu_sim` + `hud.rs` / `wuxia_overlay.rs`).
3. **M6c — Shared Blender Skeletal Animation Rigs & Uniform Variants** (`tools/art/` + `actors.rs`): canonical `rig_humanoid_song` glTF armature + core walk/run/slash/cast clips + swappable hero sect uniforms that visually re-theme silhouette and trail accents; also cull indoor NPC overhead nameplates when the player is outside their un-cutaway building (`active_building != npc_building`).
