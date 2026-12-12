# 行者江湖 · Jianghu (Public Showcase)

Public showcase repository for **Jianghu (行者江湖)**—a deterministic, real-time **Northern Song wuxia open-world action RPG and living-world sandbox** built in **Rust (`1.97.1`, edition `2024`)**, **Bevy (`0.20.1`, Vulkan)**, and **x86_64 AVX2 / inline `asm!`**.

Explore **7 playable Northern Song regions** across a **2,822,400 km²** historical atlas, leap across curved Song eaves with trait-driven **`轻功` (Qinggong)** parkour, smash through 2nd- and 3rd-storey windows straight into cutaway interiors, unleash classic retro wuxia **Menpai (门派)** martial arts and action-shooter Qi skills alongside a Soul Sacrifice–inspired **`3×3` Offering Deck**, infiltrate a Stormveil-inspired vertical cliff citadel, investigate multi-clue cases, trade and forge across a 7-day cycle, and scale a deterministic simulation to **100,000 agents in 7.06 MiB of RAM**.

<p align="center">
  <img src="docs/media/showcase-hero.gif" alt="Jianghu in-engine highlight reel: Hongqiao Offering Deck combat, lantern-lit Gaibang Tianxia Wugou 3D Spirit Dragons, 16m Zhongchong Jian Qi railgun beam, and 1,600 visible sculpted-robe NPCs" width="820" />
</p>

<p align="center">
  <a href="#showcase">Showcase</a> ·
  <a href="#highlights">Highlights</a> ·
  <a href="#how-jianghu-differs-from-similar-projects">How It Differs</a> ·
  <a href="#verified-benchmarks">Benchmarks</a> ·
  <a href="#start-playing">Start Playing</a> ·
  <a href="#workspace--architecture">Workspace</a> ·
  <a href="#license">License</a>
</p>

> **Repository model:** Active day-to-day engine development lives in the private `ForTe13X/Jianghu` repository and is published here on `main` as clean, squashed showcase snapshots. Full-length `1280×720 @ 30 fps` H.264 + `48 kHz` stereo audio captures are hosted as assets on the [latest release](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-11) to keep `git clone` fast and lean.

---

## Showcase

All loops below are direct, offscreen Vulkan captures rendered from the playable Rust/Bevy client (`0` runtime/shader errors). **Full-length HD videos with synthesized `48 kHz` stereo SFX & dynamic Song modal BGM** are available on [`showcase-2026-12-11`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-11):
[Menpai Skills & Citadel `30s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-11/jianghu_menpai_citadel.mp4) ·
[Qinggong, Wudang & Bianjing `24s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-11/jianghu_qinggong_world.mp4) ·
[7-Day Multi-Region Song Odyssey `36s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-11/jianghu_week_life.mp4) ·
[Combat & Strongholds `30s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-11/jianghu_m1_showcase.mp4) ·
[100k World / 1,600 Crowd LOD `5s`](https://github.com/ForTe13X/jianghu-showcase/releases/download/showcase-2026-12-11/jianghu_m1_crowd_lod.mp4)

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-menpai-citadel.gif" alt="M21-M23 Menpai skills and Stormveil-inspired vertical citadel: Feilong Zaitian twin orbiting dragons, 2F keep window breach, 16m Zhongchong Jian Qi bazooka beam, and Big Dipper Celestial Guardian" width="100%" />
      <br />
      <strong>Menpai Arsenal &amp; Vertical Citadel (听风悬城 · 绝壁雄关)</strong><br />
      Dual-route Stormveil-inspired cliff citadel with one-way shortcut winch lever, <code>飞龙在天</code> twin 16-segment orbiting 3D dragon sentries, 2F keep window breach, <code>中冲剑 · 破军重炮</code> 16 m Qi railgun corridor, and <code>北斗神兽天象阵</code> Big Dipper astrology chart + Celestial Guardian + 14 falling sky swords.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-qinggong-world.gif" alt="M20 Qinggong rooftop parkour, 2F window breach into cutaway winehouse, Wudang Mountain cliffs and waterfalls, and Bianjing Fanlou imperial avenue" width="100%" />
      <br />
      <strong>轻功 Rooftop Parkour, 武当山 &amp; 汴京御街 · 樊楼</strong><br />
      Four trait-driven <code>轻功</code> styles with 60 Hz 3D cloud-jump physics across curved Song eaves, mid-air <code>轻功破窗</code> window breach with wood/paper splinters straight into cutaway 2F/3F interiors, Wudang stepped granite cliffs &amp; waterfalls (<code>0 → 10.8 m</code>), and Bianjing's 3-storey <code>樊楼</code> &amp; <code>4.2 m</code> sky-bridge.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-week-life.gif" alt="M15-M19 7-day Northern Song odyssey: South Fishery canal barges, 3-storey Qixia Academy case investigation, Heifeng Labyrinth lever/portcullis vault, and lantern-lit Hongqiao night market" width="100%" />
      <br />
      <strong>7-Day Living Song World &amp; Multi-Clue Investigations</strong><br />
      Continuous multi-region travel across <code>清河镇</code>, <code>西山药谷</code>, <code>南岸渔港</code> (canal barges &amp; wake ripples), and <code>北境关隘</code> (5-chamber lever/portcullis maze &amp; vault boss), with foraging, cooking, 2F inn lodging, regional arbitrage trade, <code>4★–6★</code> ore forging, solvable 3-clue cases, and lantern night markets.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-combat-crowd.gif" alt="Real-time Offering Deck combat on Hongqiao bridge, indoor cutaway brawl with prop destruction, celestial sword-rain, and 1,600 simultaneous visible sculpted-robe NPCs" width="100%" />
      <br />
      <strong>Offering Deck Combat &amp; 100k-Agent Crowd LOD</strong><br />
      Dual-stick + Soul Sacrifice <code>3×3</code> Offering Deck seamlessly indoors and outdoors with destructible props, elemental combos, skinned Blender 5.3 rigs, and <code>1,600</code> simultaneous visible sculpted-robe NPCs drawn from a <code>100,000</code>-agent deterministic SoA world.
    </td>
  </tr>
</table>

<details>
<summary><strong>Full-resolution keyframe contact sheets (5 sheets, M1–M23)</strong></summary>

<br />

![M21–M23 Menpai Martial Skills & Stormveil-Inspired Vertical Citadel — 16 keyframes](reports/bevy_showcase/citadel_contact_sheet.jpg)

![M20 Qinggong Rooftop Parkour, High-Rise Window Breach, Wudang Cliffs, Bianjing Fanlou & Tianxia Wugou Dragons — 12 keyframes](reports/bevy_showcase/qinggong_contact_sheet.jpg)

![M19 Cohesive 7-Day Multi-Region Song Odyssey — 16 keyframes](reports/bevy_showcase/week_life_contact_sheet.jpg)

![Main Real-Time Offering Deck Combat, Strongholds & 5-Tab Workbench — 16 keyframes](reports/bevy_showcase/showcase_contact_sheet.jpg)

![1,600 Simultaneous Visible Sculpted-Robe NPCs Multi-LOD Overview (100,000 Simulated)](reports/bevy_showcase/crowd_lod_contact_sheet.jpg)

</details>

---

## Highlights

- **6-skill classic retro wuxia MMORPG + action-shooter Menpai arsenal (`Key4–Key9`, `KeyP` faction switch):**
  - `Key4` **丐帮 · 天下无狗:** Three articulated 26-segment 3D translucent emerald-gold Spirit Dragons erupting through a fractured Bagua ground vortex.
  - `Key5` **丐帮 · 飞龙在天:** Twin 16-segment 3D golden-crimson Chinese dragon illusions orbiting the hero for `6.0 s` as autonomous melee/burn sentries while running or leaping.
  - `Key6` **大理天龙 · 六脉神剑 · 游龙剑气:** Continuous `4.5 s` move-and-fire shooter mode launching piercing cyan-white crescent energy waves while freely strafing.
  - `Key7` **大理天龙 · 中冲剑 · 破军重炮:** `16 m` piercing Qi bazooka railgun corridor with hollow recoil shock-rings, scorch craters, and corridor prop destruction.
  - `Key8` **大理天龙 · 少商剑 · 绝脉寒波:** Low-profile ground-hugging tactical control & debuff pulse (snare, chill, posture break, and `融爆` combos).
  - `Key9` **武当星宿 · 北斗神兽天象阵:** Authentic 7-star Big Dipper (`北斗七星`) astrology floor chart, towering translucent 3D Celestial Mythic Guardian, and 14 sky-falling starlight swords.
- **Trait-driven `轻功` verticality & cutaway interiors:** Four styles (`踏雪无痕`, `梯云纵` 3-step cloud ladder, `踏火凌波`, `飞鱼掠影`) with walkable curved rooftops, storey-aware collision (`1F → 2F → 3F`), and breakable carved lattice windows enabling mid-air **`轻功破窗`** breaches directly into cutaway rooms.
- **7 playable Northern Song regions & Stormveil-inspired vertical citadel:** Spans `清河镇`, `西山药谷`, `南岸渔港 · 碧波苇荡`, `北境关隘` (5-chamber lever/portcullis labyrinth + subterranean tomb), `武当山 · 紫霄仙观` (`0 → 10.8 m` cliffs & waterfalls), `汴京御街 · 樊楼坊市` (`4.2 m` sky-bridge + 3-storey `樊楼`), and **Region 7 `听风悬城 · 绝壁雄关`** (sealed barbican vs. cliff flank → battlements → sky-rampart one-way shortcut winch lever → 3-storey keep → `8.4 m` summit boss arena vs. `1,450 HP` `镇关铁帅 · 独孤啸天`).
- **Living 7-day Song world, zero-P2W progression & procedural audio:** Gatherable herbs/fish/ores, 4 Song dishes, 2F canopy-bed lodging, regional arbitrage trading, `4★–6★` ore forging, solvable 3-clue archival cases (`清河漕运奇案`, `昭陵秘钥考据`), 5-tab Song-ink workbench (`KeyC`), double-bezel bronze-mirror minimap, and 48 kHz procedural stereo SFX + 4-theme dynamic Song modal BGM.
- **Deterministic `100,000`-agent SIMD engine:** Integer/millimetre simulation kernel, 7 named deterministic RNG streams, `74.0 B/agent` dense SoA (`7.06 MiB` total for `100,000` agents), and bit-exact `x86_64 AVX2` + inline `asm!` integration (`prefetcht0`) and AoE sweep (`bsf`) kernels verified against scalar reference implementations.

---

## How Jianghu Differs from Similar Projects

| Dimension | **Jianghu (行者江湖)** | AAA Wuxia Action RPGs *(e.g. Where Winds Meet, Black Myth)* | Indie Wuxia Sandboxes *(e.g. Hero's Adventure, Taiwu Scroll, Tale of Immortal)* | Soulslike Vertical Action RPGs *(e.g. Elden Ring)* | Retro Wuxia MMORPGs *(e.g. TLBB 天龙八部, JX3 剑网3)* |
| --- | --- | --- | --- | --- | --- |
| **World Scale & Population** | **2,822,400 km²** Northern Song atlas + **`100,000` deterministic SoA agents (`7.06 MiB`)** with `1,600` simultaneous visible NPCs | Large curated 3D maps; low dynamic background population | Node-graph overworld maps with small instanced encounter scenes | Handcrafted interconnected world with static enemy spawns | Sharded server zones with fixed NPC spawn loops |
| **Combat Feel** | **Hybrid real-time Offering Deck (`3×3`) + 6-skill Menpai ARPG / move-and-fire Qi shooter** seamlessly indoors & outdoors | Third-person parry/combo action combat | Turn-based tactical grid or top-down 2D bullet/skill combat | Stamina-gated melee & spell casting | Tab-target hotbar cooldown rotations |
| **Verticality & Cutaways** | **Walkable multi-storey Song cutaways (`1F–3F`) + rooftop `轻功` + mid-air `轻功破窗` window breaches** into live rooms | Outdoor parkour; most interiors separated or static shells | Flat 2D tile interiors or menu-driven buildings | Multi-level castles & shortcuts, non-cutaway third-person interiors | Fixed camera / limited rooftop & interior interactivity |
| **Living World & Cases** | **24h NPC schedules, foraging, cooking, 2F inn lodging, regional arbitrage, forging, lever mazes & 3-clue cases** in one loop | Quest-scripted hubs and side activities | Strong faction/sect simulation & sect politics, abstract presentation | Combat & exploration focus; minimal civil life simulation | Daily-quest loops & auction house economy |
| **Determinism & Architecture** | **Pure Rust + Bevy ECS, integer/mm sim, 7 named RNG streams, bit-exact AVX2/inline `asm!`, offline CI frame-review QA** | Proprietary UE5/C++ pipelines; non-deterministic | Unity/C# or custom 2D engines; limited headless replay | Proprietary C++ engine; non-deterministic | Closed server/client MMOs with monetization/P2W systems |
| **Monetization & Runtime** | **100% local offline native binary, zero P2W, zero cloud dependencies, source-available showcase** | Commercial / live-service F2P cosmetics | Commercial single-player | Commercial single-player | Live-service F2P / subscription |

### What Makes the Architecture Distinct

1. **Retro wuxia spectacle meets responsive real-time ARPG & shooter controls.** Classic Menpai iconography (`天下无狗`, `飞龙在天`, `六脉神剑`, `破军重炮`, `北斗神兽天象阵`) is rendered as real articulated 3D geometry and physically grounded beams/projectiles rather than flat billboard sprites, paired with zero-P2W progression.
2. **Cutaway architectural verticality as a gameplay verb.** Rooftops, sky-bridges, battlements, cliff tiers, stairs, one-way shortcut winches, and breakable 2F/3F lattice windows all share a single storey-aware physics and cutaway system—so `轻功` parkour links streets directly to indoor rooms and citadel ramparts.
3. **100,000-agent scale inside an L3-cache-friendly footprint.** Keeping the dense simulation SoA at `74.0 B/agent` (`7.06 MiB` for `100,000` citizens) and accelerating integration and AoE sweeps with bit-exact AVX2 + inline `asm!` leaves >98% of the 60 Hz frame budget for rendering and gameplay.
4. **Everything verified by reproducible offscreen Vulkan QA.** Every major milestone ships with deterministic `100k` SIMD parity checks, Clippy warning-free release tests, and frame-reviewed offscreen Vulkan MP4s + contact sheets (see [QA_REPORT.md](reports/bevy_showcase/QA_REPORT.md)).

---

## Verified Benchmarks

Measured from `tools/bevy_dev.ps1 -Action Verify -Release` and `-Action Bench -Population 100000` (see full log in [reports/bevy_showcase/QA_REPORT.md](reports/bevy_showcase/QA_REPORT.md)):

| Metric | Verified Result |
| --- | --- |
| **Northern Song Atlas** | `1,680 km × 1,680 km = 2,822,400 km²` (23 circuits, 320 counties, 7 playable regions, 10 raid chests) |
| **`100,000`-Agent Spawn & Dense SoA RAM** | `2.89 ms` spawn · **`7.06 MiB` (`74.0 B/agent`)** |
| **Tiered 60 Hz Step (`T0=160 / T1=3,260 / T2=96,580`)** | **`0.170 ms`** mean (`0.158 ms` p50, `0.284 ms` p95 — `1.02%` of 16.67 ms budget) |
| **Full-`100,000` AVX2 + `prefetcht0` Integrate** | `0.014 ms` vs `0.034 ms` scalar (**`2.38×`**, bit-exact OK) |
| **Full-`100,000` AVX2 + `bsf` AoE Sweep** | `0.021 ms` vs `0.088 ms` scalar (**`4.27×`**, `414` hits, bit-exact OK) |
| **Workspace Gates (`fmt`, `test --release`, `clippy -D warnings`)** | **`23 / 23` unit tests PASS**, **`0` clippy warnings** |

---

## Start Playing

### Prerequisites (Windows)

- [Rust with rustup](https://rustup.rs/) (pinned by `rust/rust-toolchain.toml` to **`1.97.1`**)
- Visual Studio C++ Build Tools with a Windows SDK
- Vulkan-capable GPU (discrete or integrated)
- Optional: `ffmpeg` on `PATH` if recording new showcase MP4s & contact sheets

### Launch & Benchmark Commands

```powershell
# Build and launch the interactive Bevy 0.20 3D client (release mode)
./tools/bevy_dev.ps1 -Action Play -Release

# Run the deterministic 100,000-agent SoA + AVX2/asm benchmark
./tools/bevy_dev.ps1 -Action Bench -Population 100000

# Run full workspace verification (fmt + release tests + clippy -D warnings)
./tools/bevy_dev.ps1 -Action Verify -Release

# Or invoke Cargo directly from rust/
cd rust
cargo run --release -p jianghu_client -- --repo-root .. --seed 42 --population 100000
```

### Controls

| Action | Key / Input |
| --- | --- |
| Move / Strafe | **W A S D** |
| Light Attack / Heavy Slash / Offering Deck (`3×3`) | **Left Click / J** · **Right Click / K** · **1 / 2 / 3** |
| **6 Menpai Signature Skills** (`天下无狗` / `飞龙在天` / `六脉神剑` / `破军重炮` / `绝脉寒波` / `北斗天象阵`) | **4** · **5** · **6** · **7** · **8** · **9** |
| Cycle Active Menpai (`丐帮` / `大理天龙` / `武当派` / `逍遥派`) | **P** |
| **`轻功` Cloud Leap / Rooftop Parkour / Mid-Air `轻功破窗`** | **Space** (multi-jump in air) |
| Context Interact (Gather, Cook, Inn Lodging, Clue Inspect, Levers, Chests, Post-Station) | **V** / **E** |
| Open 5-Tab Song Workbench (`行囊 · 心法 · 行旅市井`) | **C** |
| Quick Post-Station Region Travel | **N** |
| Save / Load Multi-Slot JSON Build | **F5** / **F9** |

---

## Workspace & Architecture

```text
rust/
├── Cargo.toml                 # 5-crate Rust 2024 workspace (Rust 1.97.1, Bevy 0.20.1)
├── crates/
│   ├── jianghu_core/          # Deterministic mm/integer primitives, 7 named RNG streams, skills & cultivation
│   ├── jianghu_world/         # 2,822,400 km² Northern Song atlas, 7 regions, multi-storey cutaways & citadel
│   ├── jianghu_sim/           # 100k-agent SoA (74 B/agent), AVX2/asm kernels, combat, economy, cases & saves
│   ├── jianghu_client/        # Bevy 0.20.1 Vulkan renderer, PBR/AgX, Menpai VFX, HUD, procedural SFX/BGM & recorder
│   └── jianghu_bench/         # Headless 100k-agent throughput & AVX2/scalar bit-exactness benchmark CLI
├── assets/                    # Skinned Blender 5.3 character rigs, fonts & shaders
└── data/                      # Canonical skills, tiles & item definitions
tools/bevy_dev.ps1             # Portable build, verify, benchmark, play & offscreen showcase runner
reports/bevy_showcase/         # M1–M23 QA_REPORT.md and full-resolution contact sheets
lore/                          # Northern Song worldbuilding, character & faction reference data
godot/ & standalone/           # Earlier Godot 4.6.2 prototype & standalone snapshot preserved for reference
```

Further documentation: [QA & Benchmark Report (M1–M23)](reports/bevy_showcase/QA_REPORT.md) · [Project Charter](PROJECT_CHARTER.md) · [Roadmap](ROADMAP.md) · [Testing Guide](RUN_TESTS.md) · [Engine ADR (`Bevy + Rust + ASM`)](docs/adr/0013-engine-bevy-rust-asm.md)

---

## Development & Verification

```powershell
# Format check, release unit tests, and warning-denying Clippy
./tools/bevy_dev.ps1 -Action Verify -Release

# Re-record any offscreen Vulkan showcase capture (requires ffmpeg on PATH)
./tools/bevy_dev.ps1 -Action ShowcaseCitadel
./tools/bevy_dev.ps1 -Action ShowcaseQinggong
./tools/bevy_dev.ps1 -Action ShowcaseLife
./tools/bevy_dev.ps1 -Action Showcase
./tools/bevy_dev.ps1 -Action ShowcaseCrowd
```

---

## License

Copyright © 2026 Yang Peng (ForTe13X) — **All rights reserved** (source-available public showcase for personal evaluation and study). See [LICENSE](LICENSE) for full terms and third-party crate/asset exceptions.
