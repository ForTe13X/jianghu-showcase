<h1 align="center">行者江湖 · Jianghu</h1>

<p align="center">
  Deterministic Northern Song wuxia action RPG &amp; living-world sandbox in <strong>Rust 1.97.1</strong> &amp; <strong>Bevy 0.20.1</strong>.
</p>

<p align="center">
  <a href="#gallery">Gallery</a> ·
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
    <img src="docs/charts/kpi-strip-light.svg" alt="Jianghu M112 key metrics: 31/31 regions across 23/23 circuits (100% Full 3D, AR7 86/86), 89.4% Report-70 honest completion, Grade S critics and Critic Advanced V3, 0.073 ms 20M empire step and 723 Rust tests" width="100%" />
  </picture>
</p>

<p align="center">
  <img src="docs/media/showcase-hero.gif" alt="Jianghu CinemaScope highlight reel: Stormveil Citadel Raid twin emerald dragons, Underground Tomb-City 3-mirror optical beam GI, Qinghe Winehouse Tyndall shafts, Lin'an West Lake lantern-boats, Companion Squad bridge crossing, and Mount Tai sword-array ultimate" width="880" />
</p>

> **Snapshot:** Active development runs in private `ForTe13X/Jianghu` and syncs here on `main`. Full-resolution `M112` stills, contact sheets &amp; `1080p` reels live on [**Release `showcase-2026-12-22-m112`**](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-22-m112).

---

## Gallery

Direct Vulkan captures from the native Rust/Bevy client (`0` shader/runtime errors, **`95.18 / 100` 12-Discipline Grade `S`**, **`94.0 / 100` Visual SOTA `S`**, **`89.4%` Report-70 Honest**).

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m112-guoman-craft.gif" alt="M112 Qinghe Long Street Guoman Huijuan to Song Photoreal split wipe, Pingjiang Tu ink-scroll minimap, Heluo ink-wash story scrim, and Yuelu and Jianmen cutscene plates" width="100%" />
      <br />
      <strong><code>M112</code> Guoman Huijuan ↔ Photoreal &amp; Story Scrim</strong><br />
      Zero-recompile <code>[Ctrl+F8]</code> ink-wash rendering, 31-region <em>Pingjiang Tu</em> minimap, and Heluo branching plates.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m97-empire100-dualview.gif" alt="100% Song Empire 23/23 circuits and 31/31 playable regions with ISO Cutaway to ArchViz F10 toggle, Zigong salt well, Dunhuang bazaar, and Su Causeway lantern boats" width="100%" />
      <br />
      <strong><code>100%</code> Empire (<code>31 / 31</code>) &amp; ISO ↔ ArchViz <code>[F10]</code></strong><br />
      All 23 circuits in Full 3D (<code>AR7 86/86</code>), <code>&lt;= 3</code> GPU LRU streaming, and live SRTM <code>[M]</code> Atlas.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-companions-raids.gif" alt="Companion Squad co-op formation, Stormveil Citadel Raid twin dragons and light-sword array, frost shatter, and Mount Tai ultimate" width="100%" />
      <br />
      <strong>Companion Squads, Citadel Raid &amp; <code>16</code> Bosses</strong><br />
      Fixed-point squad pathing, co-op combos, 6-tier posture ACT duels, and 10 outer-circuit bosses.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-gi-tombs-interiors.gif" alt="AFTERLIGHT 5-bounce 6-lobe interior GI in Qinghe Winehouse, Jimenez IGN volumetric shafts, Underground Tomb-City 3-mirror optical relay puzzle, and Tomb Guardian boss" width="100%" />
      <br />
      <strong>AFTERLIGHT 6-Lobe GI &amp; Tomb Optical Relays</strong><br />
      5-bounce interior GI, volumetric skylight shafts, weathered Song PBR, and subterranean mirror puzzles.
    </td>
  </tr>
</table>

<table>
  <tr>
    <td width="33.3%" align="center" valign="top">
      <img src="docs/media/m112-qinghe-guoman.jpg" alt="M112 Qinghe Long Street in Guoman Huijuan mode with Pingjiang Tu minimap, arched bridge, canal boats, sculpted casks, and flying egrets" width="100%" />
      <br />
      <sub><em>Qinghe Long Street · Guoman &amp; Pingjiang Tu</em></sub>
    </td>
    <td width="33.3%" align="center" valign="top">
      <img src="docs/media/m112-guoman-story.jpg" alt="M112 Heluo branching encounter over darkened Qinghe scrim with ink-wash cutscene plate and Lin Wan portrait" width="100%" />
      <br />
      <sub><em>Heluo Branching Story · Ink-Wash Scrim</em></sub>
    </td>
    <td width="33.3%" align="center" valign="top">
      <img src="docs/media/m112-yuelu-plate.jpg" alt="M112 Yuelu Academy Stele Duel hand-painted Guoman ink-wash cutscene plate" width="100%" />
      <br />
      <sub><em>Yuelu Stele Duel · Guoman Cutscene Plate</em></sub>
    </td>
  </tr>
</table>

---

## Telemetry

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/critics-benchmarks-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/critics-benchmarks-light.svg">
    <img src="docs/charts/critics-benchmarks-light.svg" alt="Jianghu M112 12-Discipline Critic scores, Critic Advanced V3, Zen 5 kernel speedups, and 60 Hz runtime telemetry" width="100%" />
  </picture>
</p>

- **Stage-2 Unification (`M112`, `8 / 8` wired):** `M105` 8-chapter campaign, `M106` outer bosses &amp; cutaway crypts, `M49` imperial exams, `WorldSaveSnapshot v2`, pure-integer `u64::isqrt` &amp; `BTreeMap` determinism, and clean-clone procedural PBR (`unavailable = 0`).
- **Craft, Feel &amp; Accessibility (`ADV-01..07`):** 31-region *Pingjiang Tu* minimap, 72j rig + `APose45`, 70-icon `WuxiaIconAtlas`, sculpted street props &amp; roof-clearing egrets, 6-tick input buffer/coyote time, 12% LOD/chunk hysteresis, ±9% SFX jitter, smooth BGM ducking, and `[O]` WCAG 2.2 controls.
- **ZeroClip &amp; Empirical World (`9 / 9` Domain `98.1%`):** Live `60 Hz` skinned `TriangleBvh` + `FurnAffordanceSDF` (`64` actors `97.55 → 0.000 mm` in **`260 µs`**), SRTM DEM (`5,530 m`), 1080 CE `15.89M` census, and *Yingzao Fashi* DSM FEM (`min_FoS = 9.24`).
- **Deterministic Scale &amp; Verification:** `20M` Empire / `100K` SoA in **`0.073 ms/tick`** (`99.6%` 60 Hz headroom), **`723`** Rust tests (`0` warnings) + **`604`** Python tests, **`21 / 21`** monotonic ratchet, and **`29`-rule Critic Advanced V3**.

<details>
<summary><strong>Report-70 Honest Completion Ledger (<code>M112</code> · <code>89.4%</code> Net · Hash <code>52bf21ab222f8b9b</code>)</strong></summary>

<br />

`Breadth 98.1%` · `Depth 87.7%` · `Worst-3 Tail 85.0%` · `0 Critical · 0 High · 7 Moderate · 1 Low`

| Pillar | Breadth | Depth | Effective | Open Gap |
| :--- | :---: | :---: | :---: | :--- |
| **Dual View &amp; Tooling** | `99.5%` | `94.0%` | **`95.4%`** | Dual-GPU `4090+8060S` split; migrate legacy beats to JSON specs |
| **Assets &amp; PBR Fidelity** | `99.0%` | `89.5%` | **`91.9%`** | Wave 1–4 bulk KTX2 cook &amp; regional biome clutter variety |
| **CharGen &amp; Biomechanics** | `98.0%` | `88.5%` | **`90.9%`** | Sculpted skin pore maps; swap all 132 crowd onto 72j rigs |
| **Combat, Bosses &amp; Crypts** | `97.0%` | `88.0%` | **`90.3%`** | Bespoke outer-boss rigs &amp; multi-floor subterranean crypt variants |
| **World Atlas &amp; Interiors** | `100.0%` | `85.5%` | **`89.1%`** | Hand-authored landmark variety across 18 outer macro cities |
| **ZeroClip Physics &amp; SDF** | `95.5%` | `86.5%` | **`88.8%`** | GPU skin readback for 100K Tier-2; outer-interior live settling |
| **Society &amp; Economy** | `97.0%` | `86.0%` | **`88.8%`** | Live Bevy quest-journal HUD &amp; optional local GPU SLM weights |
| **Dual-Truth QA &amp; Playtest** | `99.0%` | `83.5%` | **`87.4%`** | External independent human blind playtest sessions (recorder ready) |

</details>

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

| Dimension | **Jianghu (行者江湖)** | AAA Wuxia RPGs | Indie Wuxia | Soulslikes |
| :--- | :--- | :--- | :--- | :--- |
| **World** | **`23/23` circuits (`100%` 3D) · `31/31` regions** + 16 Bosses | Curated hubs | Node maps | Handcrafted zones |
| **Physics &amp; Art** | **Posture ACT + `260 µs` ZeroClip BVH + Guoman ↔ Photoreal** | UE5 melee | 2D / turn-based | Stamina melee |
| **Verification** | **`9/9` Domain (`98.1%`) · `12/12` S · `29` Critic V3 · `89.4%` R70** | Manual QA | Manual QA | Manual QA |
| **Runtime** | **Pure Rust/Bevy (`723` tests), `0.073 ms` SoA, `$0` offline** | Commercial | Commercial | Commercial |

---

## Quick Start

Requires [Rust `1.97.1`](https://rustup.rs/) (`rust/rust-toolchain.toml`), VS C++ Build Tools, and a Vulkan GPU.

```powershell
# Launch interactive Bevy 0.20 client (ZH-default ISO + Guoman Huijuan)
./tools/bevy_dev.ps1 -Action Play -Release

# Verify formatting, 723 release tests, clippy -D warnings, and governance gates
./tools/bevy_dev.ps1 -Action Verify -Release
python tools/check_progress_sync.py --verify-wiring
```

**Controls:** `WASD` move · `LMB`/`RMB` strike &amp; deflect · `G` squad (`Alt+1..3` combos) · `Ctrl+G` story · `O` options &amp; WCAG · `Ctrl+F8` Guoman ↔ Photoreal · `F10` ISO ↔ ArchViz · `F11` `中/EN` · `F12` HUD · `M` Atlas.

---

## Archive

<details>
<summary><strong><code>M112</code> Proof Sheet, Live Festival Demo &amp; Release Archive</strong></summary>

<br />

![M112 6-panel proof sheet: Qinghe Guoman and Photoreal, Heluo story scrim, Yuelu and Jianmen cutscene plates, and zero-overlap 100% Northern Song Empire Atlas](docs/media/showcase-m112-sheet.jpg)

![Living Festivals and Live F12 Resident Anatomy HUD](docs/media/showcase-festivals-anatomy-hud.gif)

- **Latest (`M112`, [`showcase-2026-12-22-m112`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-22-m112)):** Full-res `1080p` `M112` Guoman/Photoreal/Story stills, 6-panel proof sheet, `UNIFIED_PROGRESS_SNAPSHOT.json` &amp; `SHA256SUMS.txt`
- **Previous:**
  [`m110`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-18-m110) ·
  [`m93`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m93) ·
  [`m92`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m92) ·
  [`m89`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m89) ·
  [`m81`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m81) ·
  [`m71`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-13-m71) ·
  [`m68`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-13-m68) ·
  [`m44`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-13) ·
  [`m40`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-12-m40) ·
  [`m38`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-12) ·
  [`m23`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-11)

</details>

<details>
<summary><strong>Crates, Audits &amp; Direct Cargo Launch</strong></summary>

<br />

- **Crates:** `rust/crates/jianghu_core` · `rust/crates/jianghu_world` · `rust/crates/jianghu_sim` · `rust/crates/jianghu_client` · `rust/crates/jianghu_bench`
- **Audits:** [`UNIFIED_PROJECT_PROGRESS.md`](reports/bevy_showcase/UNIFIED_PROJECT_PROGRESS.md) · [`M97_GAP_COMPLETION_LEDGER.md`](reports/bevy_showcase/M97_GAP_COMPLETION_LEDGER.md) · [`M107_ASSET_PBR_UPGRADE_AUDIT.md`](reports/bevy_showcase/M107_ASSET_PBR_UPGRADE_AUDIT.md) · [`M99_ZEROCLIP_SDF_AUDIT.md`](reports/bevy_showcase/M99_ZEROCLIP_SDF_AUDIT.md)
- **Direct Launch:** `cd rust; cargo run --release -p jianghu_client -- --repo-root .. --seed 42 --population 100000`

</details>

---

## License

Copyright © ForTe13X. All Rights Reserved — see [`LICENSE`](LICENSE).
