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
    <img src="docs/charts/kpi-strip-light.svg" alt="Jianghu overview: 31 playable regions across 23 Song provinces with two-floor cutaways, 0.645 ms p50 simulation tick for 100K active residents and 72-hour NPC ecology, 64k GPU PBD with Houdini 22 Pyro/RBD VFX and kinetic-whip combat, and 1,643 Rust tests across 8 crates" width="100%" />
  </picture>
</p>

<p align="center">
  <img src="docs/media/showcase-hero.gif" alt="Jianghu live gameplay reel: market Pyro melee clash, Qinghe street and walk-in winehouse cutaway, autumn horse ride toward Yellow Crane Pagoda, and Rainbow Bridge duel" width="880" />
</p>

> **Public Mirror:** Active development syncs here from the primary repository. Full `1080p` &amp; `1080p60` combat VFX, living-day, exploration, overland odyssey, and locomotion reels, high-resolution stills, and proof sheet are published on [**Release `showcase-2027-01-01`**](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2027-01-01).

---

## Gallery

Real-time Vulkan captures from the native Rust &amp; Bevy client — athletic spring-mass locomotion, kinetic-whip martial combat with Houdini 22 Pyro/RBD/Copernicus VFX, segmented two-floor Northern Song interiors, overland and river travel, and a 23-province Song Empire map.

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/demo-combat-vfx.gif" alt="Three-act martial combat reel: sunlit Song market Pyro burst, photoreal Qinghe Winehouse interior clash with steel blade sparks, and Rainbow Bridge duel" width="100%" />
      <br />
      <strong>Kinetic Martial Combat &amp; Houdini 22 VFX</strong><br />
      Socket-aligned blade ribbons, two-handed grips, Sparse Pyro 6-way flipbooks, Bullet RBD shatters, and tactile brocade cloth.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/demo-locomotion-town.gif" alt="Qinghe Long Street and two-floor winehouse cutaway followed by athletic spring-mass character locomotion past market stalls and bronze cauldrons" width="100%" />
      <br />
      <strong>Qinghe Cutaways &amp; Athletic Locomotion</strong><br />
      Walk-in two-floor winehouse and residence cutaways paired with spring-mass stride dynamics and BVH terrain footing.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/demo-horse-skiff.gif" alt="Autumn highway gallop on horseback toward Wuchang Yellow Crane Pagoda followed by helming a lantern skiff across West Lake" width="100%" />
      <br />
      <strong>Overland Riding, Coaches &amp; River Skiffs</strong><br />
      Seamless mounted, carriage, and watercraft traversal across rolling Song highways, timber bridges, and lake crossings.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/demo-living-cities.gif" alt="Northern Song ceramics stall, sunlit silk-loom weaving workshop, outer-city cutaway guild hall, and the interactive 23-province Song Empire Atlas" width="100%" />
      <br />
      <strong>Living Markets, Workshops &amp; Empire Atlas</strong><br />
      72-hour autonomous NPC craft ecology, multi-tier Song settlements, regional city cutaways, and the 31-region interactive map.
    </td>
  </tr>
</table>

<table>
  <tr>
    <td width="33.3%" align="center" valign="top">
      <img src="docs/media/still-bridge-duel.jpg" alt="Crimson damask martial artist clashing on Rainbow Bridge with golden Houdini parry sparks against an opposing scholar wielding a folding fan" width="100%" />
      <br />
      <sub><em>Rainbow Bridge · Parry Sparks &amp; Folding Fan</em></sub>
    </td>
    <td width="33.3%" align="center" valign="top">
      <img src="docs/media/still-winehouse-combat.jpg" alt="Photoreal interior sword clash inside Qinghe Winehouse first floor with glowing blade ribbon beside a brick hearth, crane rug, and calligraphy screen" width="100%" />
      <br />
      <sub><em>Qinghe Winehouse 1F · Blade Ribbon &amp; Interior Clash</em></sub>
    </td>
    <td width="33.3%" align="center" valign="top">
      <img src="docs/media/still-qinghe-cutaway.jpg" alt="Qinghe Long Street and two-floor winehouse cutaway with warm interior lighting, wooden stairs, busy market stalls, and Song canal bridge" width="100%" />
      <br />
      <sub><em>Qinghe Long Street · 2F Cutaway &amp; Living Town</em></sub>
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

- **Kinetic-Whip Combat, Sculpted Song Cast &amp; Houdini 22 VFX:** Sculpted Northern Song faces, garments, hairpins, courser horses, and guqin props paired with socket-aligned blade ribbons, two-handed grips, 4-way post-evade guard, armed running, spring-mass locomotion, Dead Blending, BVH footing, and wet OGC cloth — plus `65,536`-grain compute PBD (`0.26 ms` GPU), 4-element 3D Sparse Pyro 6-way flipbooks, Copernicus parry-spark/water-slash/shockwave maps, `11` Bullet RBD VAT 3.0 shatterables + `192`-body AVBD furniture (`<= 22.9 MiB` live VFX VRAM), and `6` Song weapons × `11` martial schools with symmetrical AI.
- **Segmented Song Architecture, Tactile PBR &amp; Flora:** `31` playable regions across `23` historical provinces backed by real elevation data (`5,530 m`) and 1080 CE demographics (`15.89M` households), featuring segmented two-floor Northern Song residences (`8` Qinghe residences, `43` beds), looped market streets, multi-tier settlement clusters, unified anti-rubber tactile PBR (`0/240` dielectric lock, `52.5×` KTX2 texture cache), 6-species Northern Song trees, Snell/Fresnel water, and Deferred SSR wet stone.
- **72-Hour Living Society &amp; 3D Acoustics:** `100,000` active residents (`20M` empire ledger) with closed-loop 72-hour craft, dining, and sleep ecology simulate alongside combat AI in **`0.645 ms` p50** (`77.2 µs` physics audit), backed by `16`-shard `BLAKE3` Merkle saves (`102.4k` citizens in `3.14 ms` / `0.49 ms` verify), `6`-room 3D OBVHS raytraced audio with Hadamard FDN reverb, `66` interactive SKUs, and analytic SAT obstacle navigation.
- **Pure Rust &amp; Offline-First:** Deterministic integer simulation (`u64` math &amp; ordered maps), live **Ink-Wash ↔ Photoreal** switching, `3`-slot ping-pong Vulkan capture, SIMD &amp; AOT-compiled rule kernels, WCAG 2.2 accessibility controls, and **`1,643`** automated Rust tests across `8` crates with zero cloud dependencies.

---

## Architecture

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/charts/architecture-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/charts/architecture-light.svg">
    <img src="docs/charts/architecture-light.svg" alt="Jianghu Rust and Bevy workspace pipeline: jianghu_core, jianghu_world, jianghu_sim, jianghu_client, and jianghu_vfx" width="100%" />
  </picture>
</p>

---

## Comparison

| Dimension | **Jianghu (行者江湖)** | Commercial Wuxia RPGs | Indie Wuxia | Action RPGs |
| :--- | :--- | :--- | :--- | :--- |
| **World Scale** | **31 seamless 3D regions across 23 provinces** + segmented 2F cutaways | Curated hubs | Node maps | Handcrafted zones |
| **Living Simulation** | **100K active · 72h NPC ecology in `0.645 ms` p50** · Merkle saves | Scripted crowds | Static NPCs | Scripted patrols |
| **Combat &amp; GPU VFX** | **Kinetic-whip AI · `64k` GPU PBD · Houdini 22 Pyro/RBD · Ink ↔ Photoreal** | Fixed pipeline | 2D sprites | Stamina melee |
| **Stack** | **Native Rust + Bevy (`1,643` tests, `8` crates)** · deterministic · offline | Proprietary engine | Mixed | Proprietary engine |

---

## Quick Start

Requires [Rust `1.97.1`](https://rustup.rs/) (`rust/rust-toolchain.toml`), VS C++ Build Tools, and a Vulkan GPU.

```powershell
# Launch the interactive Bevy client
./tools/bevy_dev.ps1 -Action Play -Release

# Run formatting, Clippy, and all 1,643 Rust tests
./tools/bevy_dev.ps1 -Action Verify -Release
```

**Controls:** `WASD` move · `LMB`/`RMB` strike &amp; deflect · `G` companions · `Ctrl+G` story · `O` options &amp; accessibility · `Ctrl+F8` Ink-Wash ↔ Photoreal · `F10` camera mode · `F11` `中/EN` · `F12` HUD · `M` Empire Atlas.

---

## Archive

<details>
<summary><strong>Gallery Proof Sheet, Releases &amp; Workspace Crates</strong></summary>

<br />

![Jianghu 6-panel proof sheet showing Qinghe Long Street two-floor cutaway, mounted Song courser approaching Wuchang Yellow Crane Pagoda, West Lake lantern skiff crossing, Qinghe Winehouse interior blade-ribbon clash, Rainbow Bridge parry-spark duel against a folding fan, and the 23-province Song Empire Atlas](docs/media/showcase-sheet.jpg)

- **Latest ([`showcase-2027-01-01`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2027-01-01)):** Synced to `1,643`-test / `8`-crate build (`jianghu_vfx` added) with sculpted Northern Song cast &amp; courser horses, Houdini 22 Copernicus combat VFX overhaul, 4-way post-evade guard, armed running, segmented 2F Song floor plans &amp; 72h NPC ecology, tactile PBR (`52.5×` KTX2 cache), full `1080p`/`1080p60` reels, stills, refreshed 6-panel proof sheet &amp; checksums
- **Previous Releases:**
  [`2026-12-28`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-28) ·
  [`2026-12-27`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-27) ·
  [`2026-12-26`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-26) ·
  [`2026-12-25`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-25) ·
  [`2026-12-24`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-24) ·
  [`2026-12-23`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-23) ·
  [`2026-12-22`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-22-m113) ·
  [`2026-12-18`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-18-m110) ·
  [`2026-12-14`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2026-12-14-m93)
- **Workspace Crates:** `rust/crates/jianghu_core` · `rust/crates/jianghu_world` · `rust/crates/jianghu_sim` · `rust/crates/jianghu_client` · `rust/crates/jianghu_vfx` · `rust/crates/jianghu_capture` · `rust/crates/jianghu_poc` · `rust/crates/jianghu_bench`
- **Direct Cargo Run:** `cd rust; cargo run --release -p jianghu_client -- --repo-root .. --seed 42 --population 100000`

</details>

---

## License

Copyright © ForTe13X. All Rights Reserved — see [`LICENSE`](LICENSE).
