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
    <img src="docs/charts/kpi-strip-light.svg" alt="Jianghu M113 key metrics: 31/31 regions across 23/23 circuits (100% Full 3D, 18-city cutaways), 89.4% Report-70 honest completion, Grade S critics and 60s 1080p tour, 0.073 ms 20M empire step and 752 Rust tests" width="100%" />
  </picture>
</p>

<p align="center">
  <img src="docs/media/showcase-hero.gif" alt="Jianghu M113 live 1080p Guoman exploration highlight reel: Qinghe Long Street and Winehouse cutaway, Qingzhou overland horse highway and Creek-Bridge, West Lake lantern skiff and Fuchuan, Jingdezhen M102 outer-city cutaway, and 100% Song Empire Atlas" width="880" />
</p>

> **Snapshot:** Active development runs in private `ForTe13X/Jianghu` and syncs here on `main`. Full `1080p` `60s` `M113` exploration reel, stills &amp; proof sheet live on [**Release `showcase-2026-12-22-m113`**](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-22-m113).

---

## Gallery

Live `M113` Vulkan captures from the native Rust/Bevy client (**`31 / 31` regions**, **`95.18 / 100` 12-Discipline Grade `S`**, **`89.4%` Report-70 Honest**). Retired legacy `M81–M112` media remain archived on GitHub Releases.

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m113-qinghe-cutaway.gif" alt="M113 live walkthrough of Qinghe Long Street into the glowing two-floor Winehouse cutaway interior and across Hongqiao crimson bridge" width="100%" />
      <br />
      <strong>Qinghe Long Street, Winehouse Cutaway &amp; Hongqiao</strong><br />
      Seamless street-to-interior walk, bridge ground-snap, canal boats, sculpted casks, and <em>Pingjiang Tu</em> minimap.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m113-highway-skiff.gif" alt="M113 mounted horse and coach highway across Creek-Bridge and autumn maples followed by West Lake Su Causeway skiff crossing past Fuchuan" width="100%" />
      <br />
      <strong>Overland Horse Highway &amp; West Lake Skiff</strong><br />
      Unified mounted/coach traversal across Creek-Bridge into live skiff helming across Su Causeway.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m113-outer-cities.gif" alt="M113 Jingdezhen Imperial Kilns, flora-cleared M102 outer-city cutaway interior, F10 ArchViz perspective horizon, and 100% Song Empire Atlas" width="100%" />
      <br />
      <strong>Outer-City Cutaways, <code>[F10]</code> ArchViz &amp; <code>[M]</code> Atlas</strong><br />
      18/18 outer-city flora-cleared cutaways, live <code>[F10]</code> perspective toggle, and zero-overlap 23-circuit Atlas.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/showcase-m113-guoman-story.gif" alt="M113 Guoman Huijuan to Song Photoreal split wipe, Heluo ink-wash branching story scrim, and Yuelu and Jianmen cutscene plates" width="100%" />
      <br />
      <strong>Guoman ↔ Photoreal <code>[Ctrl+F8]</code> &amp; Story Scrim</strong><br />
      Zero-recompile ink-wash rendering, Heluo branching choices over live scrim, and hand-painted plates.
    </td>
  </tr>
</table>

<table>
  <tr>
    <td width="33.3%" align="center" valign="top">
      <img src="docs/media/m113-qinghe-street.jpg" alt="M113 Qinghe Long Street live Guoman Huijuan capture with Pingjiang Tu minimap and market stalls" width="100%" />
      <br />
      <sub><em>Qinghe Long Street · Guoman Huijuan</em></sub>
    </td>
    <td width="33.3%" align="center" valign="top">
      <img src="docs/media/m113-jingdezhen-cutaway.jpg" alt="M113 Jingdezhen M102 outer-city cutaway interior with kiln and flora clearance" width="100%" />
      <br />
      <sub><em>Jingdezhen · M102 Outer-City Cutaway</em></sub>
    </td>
    <td width="33.3%" align="center" valign="top">
      <img src="docs/media/m113-guoman-story.jpg" alt="M113 Heluo branching encounter over darkened Qinghe scrim with ink-wash cutscene plate and Lin Wan portrait" width="100%" />
      <br />
      <sub><em>Heluo Branching Story · Ink-Wash Scrim</em></sub>
    </td>
  </tr>
</table>

---

## Telemetry

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/critics-benchmarks-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/critics-benchmarks-light.svg">
    <img src="docs/charts/critics-benchmarks-light.svg" alt="Jianghu M113 12-Discipline Critic scores, Critic Advanced V3, Zen 5 kernel speedups, and 60 Hz runtime telemetry" width="100%" />
  </picture>
</p>

- **Traversal, Cutaways &amp; Asset Craft (`M113`):** 18/18 outer-city `M102` cutaway interiors (`3.2 m` flora clearance), unified `M106`/`M88` subterranean crypts, Hongqiao &amp; Creek-Bridge grounding, unified horse/coach/skiff traversal, grounded relic trestles, and `256 px` PoT PBR across 13 Song GLBs.
- **Stage-2 Unification &amp; Accessibility (`M112`):** `8/8` wired campaign, outer bosses, imperial exams &amp; `WorldSaveSnapshot v2`, pure-integer `u64::isqrt`/`BTreeMap` determinism, 31-region *Pingjiang Tu* minimap, clean-clone PBR fallbacks (`unavailable = 0`), ±9% SFX jitter, smooth BGM ducking, and `[O]` WCAG 2.2 options.
- **ZeroClip &amp; Empirical World (`9 / 9` Domain `98.1%`):** Live `60 Hz` skinned `TriangleBvh` + `FurnAffordanceSDF` (`64` actors `97.55 → 0.000 mm` in **`260 µs`**), SRTM DEM (`5,530 m`), 1080 CE `15.89M` census, and *Yingzao Fashi* DSM FEM (`min_FoS = 9.24`).
- **Deterministic Scale &amp; Verification:** `20M` Empire / `100K` SoA in **`0.073 ms/tick`** (`99.6%` 60 Hz headroom), **`752`** Rust tests (`0` warnings) + **`615`** Python tests, **`21 / 21`** monotonic ratchet, and **`29`-rule Critic Advanced V3**.

<details>
<summary><strong>Report-70 Honest Completion Ledger (<code>89.4%</code> Net · Hash <code>52bf21ab222f8b9b</code>)</strong></summary>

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
| **World** | **`23/23` circuits (`100%` 3D) · `31/31` regions** + 18-city cutaways | Curated hubs | Node maps | Handcrafted zones |
| **Physics &amp; Art** | **Posture ACT + `260 µs` ZeroClip BVH + Guoman ↔ Photoreal** | UE5 melee | 2D / turn-based | Stamina melee |
| **Verification** | **`9/9` Domain (`98.1%`) · `12/12` S · `29` Critic V3 · `89.4%` R70** | Manual QA | Manual QA | Manual QA |
| **Runtime** | **Pure Rust/Bevy (`752` tests), `0.073 ms` SoA, `$0` offline** | Commercial | Commercial | Commercial |

---

## Quick Start

Requires [Rust `1.97.1`](https://rustup.rs/) (`rust/rust-toolchain.toml`), VS C++ Build Tools, and a Vulkan GPU.

```powershell
# Launch interactive Bevy 0.20 client (ZH-default ISO + Guoman Huijuan)
./tools/bevy_dev.ps1 -Action Play -Release

# Verify formatting, 752 release tests, clippy -D warnings, and governance gates
./tools/bevy_dev.ps1 -Action Verify -Release
python tools/check_progress_sync.py --verify-wiring
```

**Controls:** `WASD` move · `LMB`/`RMB` strike &amp; deflect · `G` squad (`Alt+1..3` combos) · `Ctrl+G` story · `O` options &amp; WCAG · `Ctrl+F8` Guoman ↔ Photoreal · `F10` ISO ↔ ArchViz · `F11` `中/EN` · `F12` HUD · `M` Atlas.

---

## Archive

<details>
<summary><strong><code>M113</code> Proof Sheet &amp; Release Archive</strong></summary>

<br />

![M113 6-panel proof sheet: Qinghe Long Street Guoman, Southern Canal and Willow Boats, Market Emporium Archway, Jingdezhen M102 Cutaway Interior, Imperial Porcelain Kilns, and Zero-Overlap 100% Northern Song Empire Atlas](docs/media/showcase-m113-sheet.jpg)

- **Latest (`M113`, [`showcase-2026-12-22-m113`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-22-m113)):** Uncut `60s` `1080p` `M113` Long Exploration Odyssey MP4, 6-panel proof sheet, `1080p` stills, `UNIFIED_PROGRESS_SNAPSHOT.json` &amp; `SHA256SUMS.txt`
- **Previous:**
  [`m112`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-22-m112) ·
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
