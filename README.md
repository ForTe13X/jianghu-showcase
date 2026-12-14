<h1 align="center">行者江湖 · Jianghu</h1>

<p align="center">
  Deterministic Northern Song wuxia open-world action RPG &amp; living-world sandbox in <strong>Rust 1.97.1</strong> &amp; <strong>Bevy 0.20.1</strong>.
</p>

<p align="center">
  <a href="#showcase">Showcase</a> ·
  <a href="#telemetry">Telemetry</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#comparison">Comparison</a> ·
  <a href="#quick-start">Quick Start</a> ·
  <a href="#archive">Archive</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/kpi-strip-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/kpi-strip-light.svg">
    <img src="docs/charts/kpi-strip-light.svg" alt="Jianghu M89 key metrics: 12-Discipline Critic Grade S (94.60/100), 21/21 playable regions with AR7 70/70, 95.9/100 photorealism with 0/900 anomalies, 0.081 ms 20M-resident empire step" width="100%" />
  </picture>
</p>

<p align="center">
  <img src="docs/media/showcase-hero.gif" alt="Jianghu M81-M89 highlight reel: Stormveil Citadel Raid twin sculpted emerald dragons, Underground Tomb-City 3-mirror optical beam GI, Qinghe Winehouse Tyndall shafts, Lin'an West Lake lantern-boats, Companion Squad crimson bridge crossing, and Mount Tai sword-array ultimate" width="880" />
</p>

> **Repository model:** Active engine development lives in private `ForTe13X/Jianghu` and publishes here on `main` as clean squashed snapshots. Full-resolution contact sheet packs &amp; `1080p` reels live on [**GitHub Releases (`showcase-2026-12-14-m89`)**](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m89).

---

## Showcase

Direct `2.39:1` CinemaScope Vulkan captures from the playable Rust/Bevy client (`0` runtime/shader errors, `0 / 900` track anomalies, **`95.9 / 100`** photorealism, **`16 / 16 S/A`**, **`12 / 12` Production &amp; Combat Critic `94.60 / 100` Grade `S`**).

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-companions-raids.gif" alt="M83 and M89 Companion Squad co-op formation, Stormveil Citadel Raid twin dragons and light-sword array, frost shatter, and Mount Tai ultimate" width="100%" />
      <br />
      <strong><code>M83</code> / <code>M89</code> Companion Squads, Citadel Raid &amp; Bosses</strong><br />
      Fixed-point co-op companions (<em>Lin Wan</em>, <em>Su Shusheng</em>, <em>Zhan Butou</em>) with AEGIS pathing, 3 signature co-op combos, Stormveil Citadel Raid, and 6-tier Sekiro/Wukong ACT duels.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-gi-tombs-interiors.gif" alt="M87 and M88 AFTERLIGHT 5-bounce 6-lobe interior GI in Qinghe Winehouse, Jimenez IGN volumetric shafts, Underground Tomb-City 3-mirror optical relay puzzle, and Tomb Guardian boss" width="100%" />
      <br />
      <strong><code>M87–M88</code> AFTERLIGHT 6-Lobe GI &amp; Tomb Optical Puzzles</strong><br />
      5-bounce 6-lobe interior GI, Jimenez IGN volumetric incense &amp; skylight shafts, <code>2K</code> weathered Song PBR, and subterranean 3-mirror optical beam puzzles.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-festivals-anatomy-hud.gif" alt="M84 and M86 Lin'an West Lake interactive lantern-boat boarding, playable Chabaixi tea-art pavilion, and live F12 4-tab Song Resident Anatomy HUD with AEGIS crowd tracking" width="100%" />
      <br />
      <strong><code>M84</code> / <code>M86</code> Living Festivals &amp; Live <code>F12</code> Anatomy HUD</strong><br />
      Interactive West Lake lantern-boat boarding, playable <em>Chabaixi</em> tea-art &amp; wishing lanterns, paired with the live <code>F12</code> 4-tab Resident Anatomy HUD and AEGIS fixed-point CBF.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-continent-regions.gif" alt="21 of 21 playable Northern Song regions: Yangzhou Twenty-Four Bridge, Guangzhou Fanfang Maritime Spice Quarter, Yanyun Frontier Fortress, Lin'an West Lake Leifeng Pagoda, and Luoyang Longmen Buddha" width="100%" />
      <br />
      <strong><code>21 / 21</code> Playable Northern Song Continent</strong><br />
      Seamless <code>6.14 km</code> horizon &amp; <code>24 km</code> real-SRTM continent with dynamic <code>&lt;= 3</code> GPU macro-region LRU streaming, Botaniq 5-stratum flora, and <code>AR7 70/70</code> scale parity.
    </td>
  </tr>
</table>

---

## Telemetry

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/critics-benchmarks-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/critics-benchmarks-light.svg">
    <img src="docs/charts/critics-benchmarks-light.svg" alt="Jianghu M89 12-Discipline Critic scores, 9/9 Domain Reality Check, Zen 5 kernel speedups, and 60 Hz runtime telemetry" width="100%" />
  </picture>
</p>

- **Companion Co-op AI &amp; Posture-First ACT (`M80–M83`, `M89`):** Fixed-point `companion_squad.rs` (`0` floats, AEGIS 4-pass CBF, 3 co-op combos), 6-tier Wuxia Boss Legends (`Novice 1/6` vs `Skilled ACT 6/6`), 4 tactical squad archetypes, and `24` destructible Song cover props (**`12 / 12 PASS`**, `94.60` Grade `S`, peak `95.90`).
- **AFTERLIGHT GI, Sculpted Packs &amp; Biomechanics (`M85–M88`):** `12 / 12` Blender `5.3.0` sculpted packs (**`AR7 70 / 70`**), `0.00%`-slip 3-rocker HM08 biomechanics, `5`-bounce `6`-lobe interior/tomb GI with Jimenez IGN volumetric shafts, and `M3 Interior Grain = 100.0`.
- **Empirical Song World &amp; Dual-Critic QA (`9 / 9 PASS`, `98.13%`):** Real SRTM/ETOPO terrain (`max 5,530 m`), 1080 CE `15.89M`-household census, *Yingzao Fashi* DSM truss FEM (`min_FoS = 9.24`) + `SceneBvh`, 6-pillar anthro/ethic forensics, and zero-bullwhip 6-layer DAG.
- **Deterministic Zen 5 Frontier Scale:** `20M`-resident Song Empire CSR in **`0.081 ms/tick`** (`99.5%` 60 Hz headroom), `100K` `SimWorld` in **`0.286 ms/tick`**, **`55–67M rd/s`** bit-exact parallel living, **`126 / 126`** Rust unit tests (`0` clippy warnings), and `144K`-tick 9-persona playtester (`21/21` regions, `0` defects).

---

## Architecture

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/architecture-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/architecture-light.svg">
    <img src="docs/charts/architecture-light.svg" alt="Jianghu 4-stage Rust and Bevy workspace pipeline: jianghu_core, jianghu_world, jianghu_sim, jianghu_client" width="100%" />
  </picture>
</p>

---

## Comparison

| Dimension | **Jianghu (行者江湖)** | AAA Wuxia RPGs | Indie Wuxia Sandboxes | Soulslike RPGs | Retro Wuxia MMOs |
| --- | --- | --- | --- | --- | --- |
| **Critics & History** | **12-Disc (`Grade S`) + `9/9` Domain (`98.1%`)**: DSM FEM, SRTM DEM, 1080 CE census | Stylized historical | Fictionalized stats | Dark fantasy | Stylized MMO zones |
| **World Scale** | **`21/21` playable regions (`<=3` GPU LRU)** + 6 Boss Lairs + 5 PCG tombs | Curated hubs | Node overworlds | Handcrafted map | Sharded zones |
| **Combat & Physics** | **Posture-first ACT + Companion AEGIS squads + AFTERLIGHT GI + 24 XPBD banners** | UE5 melee; static hubs | Turn-based / 2D | Stamina melee | Tab-target hotbars |
| **Determinism & Perf** | **Pure Rust/Bevy (`126/126` tests), `0.081 ms` 20M CSR, `55–67M rd/s`, `AVX-512`** | Closed UE5/C++ | Unity/C# | Closed C++ | Closed server MMO |
| **Runtime & Model** | **100% local offline native binary, `$0` cloud / zero P2W** | Commercial / F2P | Commercial | Commercial | F2P / subscription |

---

## Quick Start

Requires [Rust `1.97.1`](https://rustup.rs/) (`rust/rust-toolchain.toml`), VS C++ Build Tools / Windows SDK, and a Vulkan GPU.

```powershell
# Build and launch the interactive Bevy 0.20 3D client (release mode)
./tools/bevy_dev.ps1 -Action Play -Release

# Run full workspace verification (fmt + 126/126 release tests + clippy -D warnings)
./tools/bevy_dev.ps1 -Action Verify -Release

# Run 9-Discipline Domain Reality, Combat Critic & 144K-Tick 9-Persona Playtester
./tools/bevy_dev.ps1 -Action DomainAuditM53
./tools/bevy_dev.ps1 -Action CombatCriticM80
./tools/bevy_dev.ps1 -Action PlaytestM50
```

**Controls:** `WASD` move · `LMB`/`RMB` strike & deflect · `G` / `Alt+1..3` companion squad & combos · `F4` 4-season weather · `F5` festivals · `F8` Tracker Sense · `F9` `2.39:1` CinemaScope · `F11` live `中 / 中·EN / EN` · `F12` 4-tab Resident Anatomy HUD · `M` Worldview Map.

---

## Archive

<details>
<summary><strong><code>M89</code> Contact Sheet, Flagship Plates (<code>M88</code> / <code>M87</code> / <code>M84</code> / <code>M81</code>) &amp; Release Archive</strong></summary>

<br />

![M89 Expanded Wuxia Menpai and Companion Squad Co-op AI with AEGIS Formation and 3 Combos — 16 CinemaScope 2.39:1 keyframes (95.9/100 Photorealism, 16/16 S/A, 12/12 Critic 94.60 Grade S, AR7 70/70)](reports/bevy_showcase/m89_contact_sheet.jpg)

![M88 Underground Tomb-City AFTERLIGHT 6-Lobe GI, Jimenez IGN Skylight Shafts and 3-Mirror Optical Puzzle](reports/bevy_showcase/m88_contact_sheet.jpg)

![M87 AFTERLIGHT 5-Bounce 6-Lobe Interior GI, Jimenez IGN Volumetric Shafts and 2K Weathered PBR](reports/bevy_showcase/m87_contact_sheet.jpg)

![M84 Interactive Lantern-Boat Boarding, Playable Chabaixi Tea-Art and Custom Wishing Lanterns (96.7/100 Photorealism, 16/16 S/A)](reports/bevy_showcase/m84_contact_sheet.jpg)

![M81 Tiered Enemy Squads, 6 Seamless Open-World Wuxia Boss Lairs and 24 Destructible Cover Props (96.8/100 Photorealism, 93.5 SOTA Grade S, 12/12 Critic 95.90 Grade S)](reports/bevy_showcase/m81_contact_sheet.jpg)

- **Latest Sheet Pack (`M82–M89`, [`showcase-2026-12-14-m89`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m89)):** Clean &amp; annotated `1080p` CinemaScope sheets (`M82–M89`, 16 sheets) + `world_map_coverage.png` + `SHA256SUMS.txt`
- **Archived Releases:**
  [`showcase-2026-12-14-m81`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m81) (`M72–M81` sheets) ·
  [`showcase-2026-12-13-m71`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-13-m71) (`M69–M71` 21/21 Continent) ·
  [`showcase-2026-12-13-m68`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-13-m68) (`M58–M68`) ·
  [`showcase-2026-12-13`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-13) (`M41–M44` 1080p reels) ·
  [`showcase-2026-12-12-m40`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-12-m40) (`M39–M40` 1080p) ·
  [`showcase-2026-12-12`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-12) (`M24–M38` 1080p, 9 reels) ·
  [`showcase-2026-12-11`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-11) (`M1–M23` 720p, 5 reels)

</details>

<details>
<summary><strong>Latest QA Reports, Workspace Crates &amp; Direct Cargo Launch</strong></summary>

<br />

- **QA Reports:** [`M89_COMPANION_SQUAD_QA.md`](reports/bevy_showcase/M89_COMPANION_SQUAD_QA.md) · [`M89_TWELVE_DISCIPLINE_CRITIC.md`](reports/bevy_showcase/M89_TWELVE_DISCIPLINE_CRITIC.md) · [`M88_TOMB_GI_PUZZLE_QA.md`](reports/bevy_showcase/M88_TOMB_GI_PUZZLE_QA.md) · [`M87_INTERIOR_GI_SHAFTS_QA.md`](reports/bevy_showcase/M87_INTERIOR_GI_SHAFTS_QA.md) · [`M86_ANATOMY_AEGIS_HUD_QA.md`](reports/bevy_showcase/M86_ANATOMY_AEGIS_HUD_QA.md) · [`M84_INTERACTIVE_FESTIVALS_QA.md`](reports/bevy_showcase/M84_INTERACTIVE_FESTIVALS_QA.md)
- **Workspace Crates:** `rust/crates/jianghu_core` · `rust/crates/jianghu_world` · `rust/crates/jianghu_sim` · `rust/crates/jianghu_client` · `rust/crates/jianghu_bench`
- **Direct Cargo Launch:** `cd rust; cargo run --release -p jianghu_client -- --repo-root .. --seed 42 --population 100000`

</details>

---

## License

Copyright © ForTe13X. All Rights Reserved — see [`LICENSE`](LICENSE).
