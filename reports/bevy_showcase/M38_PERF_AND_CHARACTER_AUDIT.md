# 行者江湖 (Jianghu) — M38 Continent Streaming, Historical Northern Song Characters, TLBB × Tale of Wuxia Controller HUD & Zen 5 Frontier Performance Audit

- **Date**: 2026-12-12
- **Hardware**: AMD Ryzen AI MAX+ 395 w/ Radeon 8060S (`16C/32T`, Zen 5 `AVX-512F + AVX-512BW + AVX-512VBMI + AVX-512VNNI + AVX2`, `95.6 GiB` RAM) · NVIDIA GeForce RTX 4090 (Vulkan, driver `621.40`)
- **Toolchains**: Rust `1.97.1` (edition `2024`, `--release`), Bevy `0.20.1`, Blender `5.3.0` (headless CC0 HM08 baker on `E:\Tools\blender`), MSVC `14.44.35207` on `H:`
- **Primary Historical Reference**: [SONG_HISTORICAL_CHARACTER_STUDY.md](../../docs/design/SONG_HISTORICAL_CHARACTER_STUDY.md) (*Song Shi · Yufu Zhi*, *Qingming Shanghe Tu*, Fuzhou Huang Sheng Tomb, Baisha Song Tomb Murals, *Ting Qin Tu* / *Wen Hui Tu*, *Wujing Zongyao* 1044 CE)

---

## 1. Ancient High-Performance Languages & Zen 5 Frontier Kernel Benchmarks (`BenchM38`)

Source: `tools/bevy_dev.ps1 -Action BenchM38` (bit-exact `assert_eq!` differential verification against scalar/Forth reference across every kernel):

| Subsystem / Kernel | Measured Frontier Result | Scalar / Baseline | Speedup | Memory / Correctness |
|---|---:|---:|---:|---|
| **`100,000`-Agent `SimWorld` Tiered Step** (`T0=169 / T1=3,251 / T2=96,580`) | **`0.211 ms` mean** (`0.225 ms` p50, `0.269 ms` p95) | `16.67 ms` @ 60 Hz | **`79×` headroom** | `7.06 MiB` (`74.0 B/agent`), Hashed Timing Wheel active |
| **AVX-512 VBMI `vpermb` 64-Entry LUT Remap (`102,400 B`)** | **`0.70 µs`** | `19.80 µs` scalar | **`28.29×`** | Bit-exact vs scalar (`_mm512_permutexvar_epi8`) |
| **AVX-512 VNNI `vpdpbusd` INT8 Micro-MLP (`64→64→32→8`, `6,400` params)** | **`90.4 ns/eval`** (`11.06M` MLPs/s/core) | `903.6 ns/eval` scalar | **`10.00×`** | Bit-exact vs scalar (inline `asm!` `vpdpbusd`) |
| **Homoiconic Lisp S-Expr DSL → Branchless AOT Rust vs Forth VM (`14` clauses)** | **`7.71 ns/tuple`** (`0.55 ns/clause`) | `95.14 ns/tuple` Forth VM | **`12.33×`** | `3` macros + `5` compile-time checked OOD axioms + bit-exact vs VM |
| **Hashed Timing Wheel (`4,096` slots) vs `BinaryHeap` (`1M` pending, `25K` ops)** | **`0.092 ms`** | `5.552 ms` `BinaryHeap` | **`60.35×`** | `O(1)` amortized insert/pop; replaced `BinaryHeap` in `agents.rs` |
| **Compact Song Empire SoA + CSR Spatial Index (`1,000,000` residents)** | **`0.021 ms/tick`** (`99.9%` 60 Hz headroom) | `16.67 ms` budget | — | **`30.5 MiB`** (`32 B/resident`, 23 historical Song circuits) |
| **Compact Song Empire SoA + CSR Spatial Index (`20,000,000` residents)** | **`0.083 ms/tick`** (`99.5%` 60 Hz headroom) | `16.67 ms` budget | — | **`610.4 MiB`** (`32 B/resident`, bit-exact CSR spatial query) |

---

## 2. Historical Northern Song HM08 Character Suite & GPU-VAT Crowd Audit

Baked headlessly via [bake_m38_song_characters_blender.py](../../tools/bake_m38_song_characters_blender.py) adapting CC0 MakeHuman HM08 (`27` joints, `10` live FACS targets `['Blink','Smile','TalkOpen','BrowRaise','BrowFurrow','MouthPucker','FrownSad','SneerAngry','SmirkAsym','WideAwe']`, `6` somatotypes, `C²` minimum-jerk foot-pinned NLA clips):

| Asset (`rust/assets/models/m38_chars/`) | Archetype & Region | Somatotype / Height | Authentic Northern Song Cut & Woven `512²` PBR Map | Size |
|---|---|---|---:|---:|
| `song_hero_xingzhe_27j.glb` | Central Plains Swordsman (`行者`) | `athletic_vtaper` · `179.0 cm` | `交领右衽` cinnabar `缘边` + `蹀躞带` bronze plaques + `青玉佩` + `行滕` + `束发玉簪` (`song_jin_indigo` damask + normal) | `~3.9 MB` |
| `song_heroine_linwan_27j.glb` | Jiangnan Gentlewoman (`林婉`) | `petite_compact` · `162.5 cm` | Open straight-front `褙子` + gold `缘边` + peach-ivory `抹胸` + `宫绦` + pleated `百迭裙` + `高髻玉簪簪花` (`ling_celadon_floral`) | `~3.8 MB` |
| `song_scholar_su_27j.glb` | Northern Song Literatus (`苏文士`) | `balanced_mesomorph` · `176.0 cm` | `襕衫/直裰` (`交领右衽` + wide ink `缘边` + `横襕` + `大带`) + `东坡巾` + `美须髯` (`ling_moonwhite_scholar`) | `~3.7 MB` |
| `song_merchant_zhang_27j.glb` | Bianjing Guild Shopkeeper (`张掌柜`) | `curvy_hourglass` · `171.5 cm` | *Qingming Shanghe Tu* `交领短褐` + flax `围裙` apron + coin pouch + `软脚幞头` + mustache (`ma_ochre_hemp`) | `~3.9 MB` |
| `song_constable_zhan_27j.glb` | Kaifeng Six Doors Constable (`展捕头`) | `lean_ectomorph` · `183.0 cm` | Imperial navy `公人交领窄袖袍` + `革带` + `行滕` + `展脚幞头` (`56 cm` lacquered wings) (`guan_twill_navy`) | `~3.9 MB` |
| `song_warlord_hu_27j.glb` | Hexi/Northwest Frontier Warlord (`镇山虎`) | `stocky_endomorph` · `191.0 cm` (Hexi admixture) | *Wujing Zongyao* 3D `山文甲` lamellar cuirass + `护心镜` bronze mirror + twin `兽面吞肩` pauldrons + `凤翅兜鍪` winged helmet + `顿项` + matte frontier beard (`shanwenjia_steel`) | `~4.4 MB` |
| `song_citizen_hm08_vat.bin` | `1,311` Live GPU-VAT Song Citizens | Decimated HM08 (`1,267` verts / `2,332` tris) | Authentic `交领` Song robe + `64` depsgraph-evaluated `C²` armature frames (`3` GPU batches, `<= 4,096` cap) | `695.5 KB` |

- **Zero Anachronisms**: Stripped all Qing frog buttons (`FrogToggles`), Western coat buttons, patch chest pockets, and prong buckles.
- **Eye & Brow Fidelity**: Stripped Cycles-only transparent outer cornea faces (eliminating opaque white-cornea glTF export artifact), synthesized natural East-Asian obsidian-espresso irises + warm capillary sclera (`song_eye_east_asian.png`), and mapped jet-black glTF materials to `LashesAndBrows`.

---

## 3. Unified `24 km × 24 km` Ring 0/1 Streamer & TLBB × Tale of Wuxia Controller HUD

1. **Unified Ring 0/1 Continent Streamer (`continent_pcg.rs`, `chunk_stream.rs`, `settlement.rs`, `distant_lod.rs`)**:
   - `13` deterministic Northern Song Hero Stamps (`stamp.cuiping_teashed`, `stamp.xinghuagang_village`, `stamp.xuanling_outer_tomb`, `stamp.bianhe_ferry`, `stamp.yanmen_watchpass`, `stamp.dunhuang_caravanserai`, etc.) welded C¹-smoothly across `±248 m` Qinghe perimeter into Ring 2/3 clipmaps (`24 km × 24 km`).
   - Live `9×9` (`216 m × 216 m`) Ring 0/1 streaming renders full multi-limb botanical trees (`foliage_arch.rs`, 8 species), curved *Yingzao Fashi* Song roofs (`build_curved_song_roof_mesh` + hip ridges), prairie understory tufts, sculpted stone *Paifang* / tea tables / tomb portals, and animated HM08 travelers.
2. **Tianlong Babu (`天龙八部`) × Tale of Wuxia: The Pre-Sequel (`侠客风云传前传`) Controller-First HUD & Art Menu (`ui_icons.rs`, `character_ui.rs`, `hud.rs`, `main.rs`)**:
   - **Ink-Scroll Art Menu (`侠客行卷`)**: Warm ebony-lacquer scroll rollers, Xuan-paper ink galleries, cinnabar chop seals (`侠/功/囊/玉/珍/行`), `[LB]/[RB]` 6-tab switching (`人物·装备`, `武学·心法`, `行囊·百宝`, `灵玉·镶嵌`, `奇珍·博物`, `行旅·百业`), `GlobalZIndex(90)` clean top-left layering, and full D-Pad/RS/A/X/Y/B/Start controller control.
   - **Live Animated 3D Character Preview & *Tianlong Babu* Paperdoll (`m38_02`, `m38_14`)**: Dedicated `512×640` `RenderTarget::Image` studio camera (`CharacterPreviewCamera`, `order = -2`, active only while drawer is open, isolated from gameplay cameras via `With<IsDefaultUiCamera>`) rendering the **actual live animated rotating 27-joint HM08 Hero** in the center of the classic 8-slot *Tianlong Babu* paperdoll (`RS` manual rotation + `Martial_TaiChi_Flow` breathing), surrounded by `29` bespoke procedural `96×96` Song-ink & gilt-cloisonné artistic icons (`ui_icons.rs`: `8` Equipment, `9` Faceted Gems, `8` Menpai Skill Emblems, `4` Bag/Curio/Elixir/Forge) with pulsing rarity borders and `24` live colored circular `灵玉` gem sockets (`● ● ●`).
   - **Radiant Hover Exposition Card & Right-Side Status / Cultivation Management**: Dynamic `悬停 · 详览浮窗` showing a `60×60` glowing icon, provenance/affixes, 3-gem socket breakdown, Suite Set Synergy (`套装共鸣`), and Qinggong/combat traits; authentic *Tianlong Babu* right-side Status & Management column (HP/Qi/Combat Power, *Tale of Wuxia* Four Dimensions `臂力/根骨/悟性/身法`, 4-Element `冰·火·玄·毒`, 4 Menpai Heart-Methods, 6 Artisan Management buttons) that switches cleanly into the 8-row Radiant Artistic Icon Gallery on `武学·心法` (with floating glowing Dragon Skill Medallion overlay), `行囊·百宝`, `灵玉·镶嵌`, `奇珍·博物`, and `行旅·百业`.
   - **Live Combat Switching (*Soul Sacrifice Delta* + *Elden Ring*)**: Bottom-left **Elden Ring 4-Slot Diamond Cross-HUD (`十字御器槽`)** (`↑ 绝学` Menpai Ultimate, `← 经脉` Meridian Stance, `→ 兵刃` Primary Weapon, `↓ 丹食` Quick Elixir/Dish + `LT/Y + D-Pad` pouch instant-use); bottom-right **Soul Sacrifice Delta** `[LB]`/`[RB]` 3-Page Offering Switcher (`一 锋刃 / 二 五行 / 三 擒拿`, `Hold LB/RB + X/Y/B` direct off-page cast, `RT` charge-release, `LB+RB` Ultimate).

---

## 4. Iterative Visual Frame-Review QA Progression (`ShowcaseM38`, `1920×1080 @ 30 fps`)

| Pass | Photorealism | Detail | Naturalism | Lighting | Flat% | Track Anomalies | Key Root-Cause Fixes Applied |
|---|---:|---:|---:|---:|---:|---:|---|
| Pass 1 | `76.8 / 100` | `77.0` | `59.9` | `79.6` | `35.1%` | `0 / 1,080` | Exposed chunky `HairCards`, dark backlit portrait, lollipop chunk trees, box roofs, willow/maple occlusions |
| Pass 2 | `81.6 / 100` | `87.7` | `67.8` | `81.0` | `30.4%` | `0 / 1,080` | Replaced chunk trees with botanical sprays & *Yingzao Fashi* roofs; exposed white-cornea eye bug, Qing frog buttons, solid untextured cloth, `m38_11` pine canopy |
| Pass 3 | `85.5 / 100` | `94.4` | `71.9` | `82.7` | `27.1%` | `0 / 1,080` | Added historical Song garments + `512²` woven textiles + dark East-Asian eyes + TLBB×Wuxia Art Menu + Cross-HUD; exposed sleeve-inclusive belt/cuirass ring, mid-bow portrait, `m38_08` maple branch |
| Pass 5 | `89.8 / 100` | `97.0` | `78.2` | `89.2` | `22.1%` | `0 / 1,080` | Torso-masked snug belts & *Shanwenjia* cuirass, smooth front-chest `交领右衽` lapel, upright Hero portrait, unobstructed NW road `翠屏茶寮` (`m38_08 = 97.7`) |
| **Pass 6 (Final)** | **`89.9 / 100`** | **`98.2`** | **`76.5`** | **`90.0`** | **`23.3%`** | **`0 / 1,080`** | **Live `512×640` 3D animated rotating HM08 Hero preview (`CharacterPreviewCamera` + `With<IsDefaultUiCamera>` multi-camera isolation), `29` bespoke `96×96` Song-ink artistic icons (`ui_icons.rs`), Radiant Hover Exposition Card, authentic right-side *Tianlong Babu* Status & Management panel (`m38_02`), glowing Dragon Emblem Skill Book (`m38_14`), `GlobalZIndex(90)` header clearance (`m38_00 = 93.3`, `m38_01 = 96.2`, `m38_08 = 97.7`, `m38_11 = 95.9`, `86.94 MiB` MP4, `22.5` capture fps, `0` `ERROR` lines)** |

- **Verification Gates**: **`41 / 41`** workspace unit tests PASS (`jianghu_core` 6, `jianghu_sim` 26, `jianghu_world` 9) + `0` `clippy --all-targets -- -D warnings` warnings.
