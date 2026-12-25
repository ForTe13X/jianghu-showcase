<h1 align="center">行者江湖 · Jianghu</h1>

<p align="center">
  Open-world Northern Song wuxia action RPG &amp; living-world sandbox in <strong>Rust</strong> &amp; <strong>Bevy</strong>.
</p>

<p align="center">
  <a href="#gallery">Gallery</a> ·
  <a href="#engineering">Engineering</a> ·
  <a href="#architecture">Architecture</a> ·
  <a href="#comparison">Comparison</a> ·
  <a href="#quick-start">Quick Start</a> ·
  <a href="#archive">Archive</a>
</p>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/kpi-strip-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/kpi-strip-light.svg">
    <img src="docs/charts/kpi-strip-light.svg" alt="Jianghu overview: 31 playable regions across 23 Song provinces, 0.073 ms tick for 100K active residents with 66 interactive SKUs, real-time ink-wash and photoreal art modes with 260 microsecond collision, and 933 Rust tests across 6 crates" width="100%" />
  </picture>
</p>

<p align="center">
  <img src="docs/media/showcase-hero.gif" alt="Jianghu live gameplay reel: Qinghe street and walk-in winehouse cutaway, overland horse highway and bridge, West Lake lantern skiff, Jingdezhen workshop cutaway, and Song Empire Atlas" width="880" />
</p>

> **Public Mirror:** Active development syncs here from the primary repository. Full `1080p` gameplay reel, high-resolution stills, and proof sheet are published on [**Release `showcase-2026-12-25`**](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-25).

---

## Gallery

Real-time Vulkan captures from the native Rust &amp; Bevy client — seamless walk-in interiors, overland and river travel, real-time style switching, and a full 23-province Song Empire map.

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/demo-town-cutaway.gif" alt="Walkthrough of Qinghe Long Street stepping into a glowing two-floor winehouse cutaway and crossing the crimson timber bridge" width="100%" />
      <br />
      <strong>Town Streets, Walk-In Cutaways &amp; Timber Bridges</strong><br />
      Seamless street-to-interior entry, canal boats, sculpted props, and a Song-style inked minimap.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/demo-horse-skiff.gif" alt="Overland horse and coach travel across an autumn creek bridge followed by helming a lantern skiff across West Lake" width="100%" />
      <br />
      <strong>Overland Riding, Coaches &amp; River Skiffs</strong><br />
      Unified mounted, carriage, and watercraft traversal across rolling highways, bridges, and lakes.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/demo-cities-atlas.gif" alt="Jingdezhen workshop cutaway interior, live perspective horizon view, and the full 23-province Song Empire Atlas" width="100%" />
      <br />
      <strong>Outer Cities, Perspective View &amp; Empire Atlas</strong><br />
      18 regional city cutaways, live camera perspective switch, and interactive 31-region map.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/demo-ink-photoreal.gif" alt="Live wipe between traditional ink-wash brushwork and photoreal PBR rendering, branching narrative choices over a darkened scene, and painted cutscene plates" width="100%" />
      <br />
      <strong>Ink-Wash ↔ Photoreal &amp; Branching Encounters</strong><br />
      Instant rendering style toggle without reloading, paired with branching stories and painted plates.
    </td>
  </tr>
</table>

<table>
  <tr>
    <td width="33.3%" align="center" valign="top">
      <img src="docs/media/still-qinghe-street.jpg" alt="Qinghe Long Street rendered in traditional ink-wash style with market stalls and river canal" width="100%" />
      <br />
      <sub><em>Qinghe Long Street · Ink-Wash Mode</em></sub>
    </td>
    <td width="33.3%" align="center" valign="top">
      <img src="docs/media/still-jingdezhen-cutaway.jpg" alt="Jingdezhen porcelain workshop interior rendered with cutaway walls and live workers" width="100%" />
      <br />
      <sub><em>Jingdezhen · Walk-In Workshop Cutaway</em></sub>
    </td>
    <td width="33.3%" align="center" valign="top">
      <img src="docs/media/still-story-scrim.jpg" alt="Branching narrative dialogue panel with character portrait and painted scene plate over a darkened town backdrop" width="100%" />
      <br />
      <sub><em>Branching Story · Painted Cutscene Plate</em></sub>
    </td>
  </tr>
</table>

---

## Engineering

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/benchmarks-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/benchmarks-light.svg">
    <img src="docs/charts/benchmarks-light.svg" alt="Jianghu world scale, simulation specs, CPU kernel speedups, and runtime telemetry" width="100%" />
  </picture>
</p>

- **Continent-Scale World &amp; Song Flora:** `31` playable regions across `23` historical provinces backed by real elevation data (`5,530 m`) and 1080 CE demographics (`15.89M` households), populated with habitat-derived 6-species Northern Song trees, GPU curved multi-blade grass &amp; wildflowers, hillside forests, granite planters, and `18` walk-in city cutaways.
- **Living Door-to-Door Society &amp; Per-Item FX:** `100,000` active residents (`20M` empire ledger) simulate in **`0.073 ms/tick`** with a unified protagonist/NPC kernel, `66` interactive SKUs (`28` commodities, `48` dishes, `16` carried props, `16` SFX, `14` VFX), home pantries, precipitation-gated umbrellas, and single-pass analytic SAT obstacle navigation.
- **Tactile Combat, GPU VFX &amp; Dual Art Modes:** Posture-based martial arts, `60 Hz` skinned collision (`260 µs` across 64 actors, zero interpenetration), GPU RBD-VAT shatterable props, POM ground-fissure decals &amp; WPO martial slash shaders, Horizon Chase camera (`9 km` sky dome), calibrated dielectric PBR, and instant **Ink-Wash ↔ Photoreal** switching.
- **Pure Rust &amp; Offline-First:** Deterministic integer simulation (`u64` math &amp; ordered maps), SIMD &amp; AOT-compiled rule kernels, multi-core `TaskPool` anti-flicker scheduling, WCAG 2.2 accessibility controls, and **`933`** automated Rust tests across `6` crates with zero cloud dependencies.

---

## Architecture

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/architecture-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/architecture-light.svg">
    <img src="docs/charts/architecture-light.svg" alt="Jianghu Rust and Bevy workspace pipeline: jianghu_core, jianghu_world, jianghu_sim, jianghu_client" width="100%" />
  </picture>
</p>

---

## Comparison

| Dimension | **Jianghu (行者江湖)** | Commercial Wuxia RPGs | Indie Wuxia | Action RPGs |
| :--- | :--- | :--- | :--- | :--- |
| **World Scale** | **31 seamless 3D regions across 23 provinces** + Song flora &amp; cutaways | Curated hubs | Node maps | Handcrafted zones |
| **Living Simulation** | **100K active residents in `0.073 ms/tick`** · unified Hero = NPC kernel | Scripted crowds | Static NPCs | Scripted patrols |
| **Visuals &amp; Physics** | **Ink-Wash ↔ Photoreal · RBD-VAT/POM VFX · `260 µs` collision** | Fixed pipeline | 2D sprites | Stamina melee |
| **Stack** | **Native Rust + Bevy (`933` tests, `6` crates)** · deterministic · offline | Proprietary engine | Mixed | Proprietary engine |

---

## Quick Start

Requires [Rust `1.97.1`](https://rustup.rs/) (`rust/rust-toolchain.toml`), VS C++ Build Tools, and a Vulkan GPU.

```powershell
# Launch the interactive Bevy client
./tools/bevy_dev.ps1 -Action Play -Release

# Run formatting, Clippy, and all 933 Rust tests
./tools/bevy_dev.ps1 -Action Verify -Release
```

**Controls:** `WASD` move · `LMB`/`RMB` strike &amp; deflect · `G` companions · `Ctrl+G` story · `O` options &amp; accessibility · `Ctrl+F8` Ink-Wash ↔ Photoreal · `F10` camera mode · `F11` `中/EN` · `F12` HUD · `M` Empire Atlas.

---

## Archive

<details>
<summary><strong>Gallery Proof Sheet, Releases &amp; Workspace Crates</strong></summary>

<br />

![Jianghu 6-panel proof sheet showing Qinghe Long Street, mounted Wuchang Yellow Crane Pagoda approach, West Lake skiff crossing, Jingdezhen workshop cutaway, Merchant Exchange Hall cutaway, and the 23-province Song Empire Atlas](docs/media/showcase-sheet.jpg)

- **Latest ([`showcase-2026-12-25`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-25)):** Synced to `933`-test Rust/Bevy build with 6-species Northern Song flora, GPU curved multi-blade grass, RBD-VAT shatter &amp; POM/WPO martial VFX shaders, `jianghu_capture`, `1080p` reel, stills, 6-panel proof sheet &amp; checksums
- **Previous Releases:**
  [`2026-12-24`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-24) ·
  [`2026-12-23`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-23) ·
  [`2026-12-22`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-22-m113) ·
  [`2026-12-18`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-18-m110) ·
  [`2026-12-14`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m93) ·
  [`2026-12-13`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-13-m71)
- **Workspace Crates:** `rust/crates/jianghu_core` · `rust/crates/jianghu_world` · `rust/crates/jianghu_sim` · `rust/crates/jianghu_client` · `rust/crates/jianghu_capture` · `rust/crates/jianghu_bench`
- **Direct Cargo Run:** `cd rust; cargo run --release -p jianghu_client -- --repo-root .. --seed 42 --population 100000`

</details>

---

## License

Copyright © ForTe13X. All Rights Reserved — see [`LICENSE`](LICENSE).
