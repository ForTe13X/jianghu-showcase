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
    <img src="docs/charts/kpi-strip-light.svg" alt="Jianghu M93 key metrics: 12-Discipline Critic Grade S (95.39/100), 24/24 playable regions with AR7 77/77, 96.4/100 photorealism and 93.6 SOTA Grade S, 0.081 ms 20M-resident empire step" width="100%" />
  </picture>
</p>

<p align="center">
  <img src="docs/media/showcase-hero.gif" alt="Jianghu M81-M89 highlight reel: Stormveil Citadel Raid twin sculpted emerald dragons, Underground Tomb-City 3-mirror optical beam GI, Qinghe Winehouse Tyndall shafts, Lin'an West Lake lantern-boats, Companion Squad crimson bridge crossing, and Mount Tai sword-array ultimate" width="880" />
</p>

> **Repository model:** Active engine development lives in private `ForTe13X/Jianghu` and publishes here on `main` as clean squashed snapshots. Full-resolution contact sheet packs &amp; `1080p` reels live on [**GitHub Releases (`showcase-2026-12-14-m93`)**](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m93).

---

## Showcase

Direct `2.39:1` CinemaScope Vulkan captures from the playable Rust/Bevy client (`0` runtime/shader errors, `0 / 900` track anomalies, **`96.4 / 100`** photorealism, **`93.6 / 100` SOTA Grade `S` (`16 / 16 S/A`)**, **`12 / 12` Production &amp; Combat Critic `95.39 / 100` Grade `S`**).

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
      <strong><code>24 / 24</code> Playable Continent &amp; Interactive <code>[M]</code> Atlas (<code>M91</code> / <code>M93</code>)</strong><br />
      Seamless <code>6.14 km</code> horizon &amp; <code>24 km</code> real-SRTM continent with interactive coverage-tier filter pills, <code>12</code> live quest pins, direct 24-region fast-travel, <code>&lt;= 3</code> GPU LRU streaming, and <code>AR7 77/77</code> parity.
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

- **Interactive `[M]` Worldview Atlas, Banquets &amp; Companion AI (`M89–M93`):** Coverage-tier filter pills (`All 23` / `Handcrafted3D 16` / `StreamedCorridor 7`), `12` clickable quest/activity pins &amp; direct 24-region fast-travel (`M93`), 3-course Song Banquet Tournament (`M92`), 4-stage wok/tea mastery (`M90`), and fixed-point AEGIS companion squads (`M89`, **`12 / 12 PASS` `95.39` Grade `S`**).
- **Wave 4 Continent, AFTERLIGHT GI &amp; Sculpted Packs (`M85–M91`):** **`24 / 24` playable regions** (`89.3%` Empire Atlas, `M91` `96.8/100` photoreal / `93.8 S`), `15 / 15` Blender `5.3.0` sculpted packs (**`AR7 77 / 77`**), `0.00%`-slip 3-rocker HM08 biomechanics, and `5`-bounce `6`-lobe interior/tomb GI with Jimenez IGN volumetric shafts.
- **Empirical Song World &amp; Dual-Critic QA (`9 / 9 PASS`, `98.13%`):** Real SRTM/ETOPO terrain (`max 5,530 m`), 1080 CE `15.89M`-household census, *Yingzao Fashi* DSM truss FEM (`min_FoS = 9.24`) + `SceneBvh`, 6-pillar anthro/ethic forensics, and zero-bullwhip 6-layer DAG.
- **Deterministic Zen 5 Frontier Scale:** `20M`-resident Song Empire CSR in **`0.081 ms/tick`** (`99.5%` 60 Hz headroom), `100K` `SimWorld` in **`0.286 ms/tick`**, **`55–67M rd/s`** bit-exact parallel living, **`138 / 138`** Rust unit tests (`0` clippy warnings), and `144K`-tick 9-persona playtester (`0` defects).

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
| **World Scale** | **`24/24` playable regions (`<=3` GPU LRU)** + 6 Boss Lairs + 5 PCG tombs | Curated hubs | Node overworlds | Handcrafted map | Sharded zones |
| **Combat & Physics** | **Posture-first ACT + Companion AEGIS squads + AFTERLIGHT GI + 24 XPBD banners** | UE5 melee; static hubs | Turn-based / 2D | Stamina melee | Tab-target hotbars |
| **Determinism & Perf** | **Pure Rust/Bevy (`138/138` tests), `0.081 ms` 20M CSR, `55–67M rd/s`, `AVX-512`** | Closed UE5/C++ | Unity/C# | Closed C++ | Closed server MMO |
| **Runtime & Model** | **100% local offline native binary, `$0` cloud / zero P2W** | Commercial / F2P | Commercial | Commercial | F2P / subscription |

---

## Quick Start

Requires [Rust `1.97.1`](https://rustup.rs/) (`rust/rust-toolchain.toml`), VS C++ Build Tools / Windows SDK, and a Vulkan GPU.

```powershell
# Build and launch the interactive Bevy 0.20 3D client (release mode)
./tools/bevy_dev.ps1 -Action Play -Release

# Run full workspace verification (fmt + 138/138 release tests + clippy -D warnings)
./tools/bevy_dev.ps1 -Action Verify -Release

# Run 9-Discipline Domain Reality, Combat Critic & 144K-Tick 9-Persona Playtester
./tools/bevy_dev.ps1 -Action DomainAuditM53
./tools/bevy_dev.ps1 -Action CombatCriticM80
./tools/bevy_dev.ps1 -Action PlaytestM50
```

**Controls:** `WASD` move · `LMB`/`RMB` strike & deflect · `G` / `Alt+1..3` companion squad & combos · `B` Song Banquet Tournament · `F4` 4-season weather · `F5` festivals · `F8` Tracker Sense · `F9` `2.39:1` CinemaScope · `F11` live `中 / 中·EN / EN` · `F12` 4-tab Resident Anatomy HUD · `M` Worldview Map.

---

## Archive

<details>
<summary><strong><code>M93</code> Contact Sheet, Flagship Plates (<code>M92</code> / <code>M91</code> / <code>M90</code> / <code>M89</code>) &amp; Release Archive</strong></summary>

<br />

![M93 Interactive Worldview Map Coverage-Tier Filters, 12 Live Quest Pins and Direct 24-Region Fast-Travel — 16 CinemaScope 2.39:1 keyframes (96.4/100 Photorealism, 93.6 SOTA Grade S, 16/16 S/A, 12/12 Critic 95.39 Grade S)](reports/bevy_showcase/m93_contact_sheet.jpg)

![M92 Seasonal Song Banquet Tournament, Companion Synergy and Heirloom Spice Chest — 16 CinemaScope 2.39:1 keyframes (96.0/100 Photorealism, 16/16 S/A, 12/12 Critic 94.62 Grade S, AR7 77/77)](reports/bevy_showcase/m92_contact_sheet.jpg)

![M91 Wave 4 Frontier Expansion: Hengshan Yuelu Academy, Jianmen Pass and Baidi Three Gorges — 24/24 Playable Regions (96.8/100 Photorealism, 93.8 SOTA Grade S, 16/16 S/A)](reports/bevy_showcase/m91_contact_sheet.jpg)

![M90 Song Culinary Mastery 4-Stage Wok-Cooking and Tea-Whisking Loop (96.3/100 Photorealism, 93.6 SOTA Grade S, 16/16 S/A)](reports/bevy_showcase/m90_contact_sheet.jpg)

![M89 Expanded Wuxia Menpai and Companion Squad Co-op AI with AEGIS Formation and 3 Combos](reports/bevy_showcase/m89_contact_sheet.jpg)

- **Latest Sheet Pack (`M93`, [`showcase-2026-12-14-m93`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m93)):** Clean &amp; annotated `1080p` CinemaScope `M93` sheets (Interactive `[M]` Worldview Map Filters, 12 Quest Pins &amp; Direct 24-Region Fast-Travel) + updated `world_map_coverage.png` + `SHA256SUMS.txt`
- **Archived Releases:**
  [`showcase-2026-12-14-m92`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m92) (`M90–M92` sheets) ·
  [`showcase-2026-12-14-m89`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m89) (`M82–M89` sheets) ·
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

- **QA Reports:** [`M93_WORLD_MAP_QUESTS_QA.md`](reports/bevy_showcase/M93_WORLD_MAP_QUESTS_QA.md) · [`M93_TWELVE_DISCIPLINE_CRITIC.md`](reports/bevy_showcase/M93_TWELVE_DISCIPLINE_CRITIC.md) · [`M92_BANQUET_TOURNAMENT_QA.md`](reports/bevy_showcase/M92_BANQUET_TOURNAMENT_QA.md) · [`M91_WAVE4_FRONTIERS_QA.md`](reports/bevy_showcase/M91_WAVE4_FRONTIERS_QA.md) · [`M90_CULINARY_MASTERY_QA.md`](reports/bevy_showcase/M90_CULINARY_MASTERY_QA.md) · [`M89_COMPANION_SQUAD_QA.md`](reports/bevy_showcase/M89_COMPANION_SQUAD_QA.md)
- **Workspace Crates:** `rust/crates/jianghu_core` · `rust/crates/jianghu_world` · `rust/crates/jianghu_sim` · `rust/crates/jianghu_client` · `rust/crates/jianghu_bench`
- **Direct Cargo Launch:** `cd rust; cargo run --release -p jianghu_client -- --repo-root .. --seed 42 --population 100000`

</details>

---

## License

Copyright © ForTe13X. All Rights Reserved — see [`LICENSE`](LICENSE).
