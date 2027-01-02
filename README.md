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
    <img src="docs/charts/kpi-strip-light.svg" alt="Jianghu overview: 31 playable regions across 23 Song provinces with hidden dungeons and free-form climbing, 0.645 ms p50 simulation tick for 100K active residents and 72-hour NPC ecology, 64-sword Bagua Mandala boss pantheon with Houdini 22 3D VFX and 64k GPU PBD, and 1,754 Rust tests across 8 crates" width="100%" />
  </picture>
</p>

<p align="center">
  <img src="docs/media/showcase-hero.gif" alt="Jianghu live gameplay reel: Jiansheng 64-sword Bagua Mandala boss battle, free-form Qinggong rooftop leaping and Leifeng Pagoda climbing, Rainbow Bridge folding-fan sword-arc duel, and Qinghe two-floor winehouse cutaway" width="880" />
</p>

> **Public Mirror:** Active development syncs here from the primary repository. Full `1080p60` Boss Pantheon, Free-Form Qinggong Climbing, Houdini 22 Character Craft, Combat VFX, Biomechanical Locomotion, and Exploration reels, high-resolution stills, and proof sheet are published on [**Release `showcase-2027-01-02`**](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2027-01-02).

---

## Gallery

Real-time Vulkan captures from the native Rust &amp; Bevy client — 12-style boss choreography with 3D Houdini 22 VFX, free-form Qinggong rooftop &amp; pagoda climbing, sculpted Northern Song characters &amp; courser horses, walk-in two-floor interiors, hidden dungeons, and a 23-province Song Empire map.

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/demo-combat-vfx.gif" alt="Jiansheng 64-sword Bagua Mandala boss battle, Qinghe Winehouse interior 3D sword arcs, and Rainbow Bridge folding-fan martial clash" width="100%" />
      <br />
      <strong>Boss Pantheon, 64-Sword Bagua &amp; Houdini 22 VFX</strong><br />
      12-style martial boss choreography, 64-sword Bagua formations, Sparse Pyro flipbooks, Bullet RBD shatters, and folding-fan clashes.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/demo-qinggong-climb.gif" alt="Free-form Qinggong rooftop leaping with trailing wind ribbons, scaling Leifeng Pagoda above West Lake, and biomechanical running across Rainbow Bridge" width="100%" />
      <br />
      <strong>Free-Form Qinggong &amp; Biomechanical Motion</strong><br />
      Vertical wall and roof climbing across buildings, cliffs, and Leifeng Pagoda paired with biomechanical running and BVH footing.
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/media/demo-horse-skiff.gif" alt="Autumn highway gallop on a sculpted Song courser toward Wuchang Yellow Crane Pagoda followed by helming a lantern skiff across West Lake" width="100%" />
      <br />
      <strong>Song Coursers, Coaches &amp; River Skiffs</strong><br />
      Seamless mounted, carriage, and watercraft traversal across rolling Song highways, timber bridges, and lake crossings.
    </td>
    <td width="50%" valign="top">
      <img src="docs/media/demo-living-cities.gif" alt="Qinghe two-floor winehouse cutaway, Houdini 22 sculpted Song market citizens, outer-city guild hall, and the interactive 23-province Song Empire Atlas" width="100%" />
      <br />
      <strong>Living Cities, Cutaways &amp; Song Empire Atlas</strong><br />
      72-hour autonomous NPC craft ecology, segmented two-floor residences, underground dungeons, and the 31-region interactive map.
    </td>
  </tr>
</table>

<table>
  <tr>
    <td width="33.3%" align="center" valign="top">
      <img src="docs/media/still-bagua-boss.jpg" alt="Jiansheng boss unleashing a glowing jade 64-sword Bagua Mandala formation across a sunlit Northern Song courtyard" width="100%" />
      <br />
      <sub><em>Boss Pantheon · 64-Sword Bagua Mandala</em></sub>
    </td>
    <td width="33.3%" align="center" valign="top">
      <img src="docs/media/still-qinggong-pagoda.jpg" alt="Martial artist using free-form Qinggong to scale the octagonal brick Leifeng Pagoda overlooking West Lake" width="100%" />
      <br />
      <sub><em>Free-Form Qinggong · Leifeng Pagoda Climb</em></sub>
    </td>
    <td width="33.3%" align="center" valign="top">
      <img src="docs/media/still-bridge-duel.jpg" alt="Crimson damask martial artist clashing on Rainbow Bridge with golden Houdini parry sparks against an opposing scholar wielding a folding fan" width="100%" />
      <br />
      <sub><em>Rainbow Bridge · Parry Sparks &amp; Folding Fan</em></sub>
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

- **12-Style Boss Pantheon, Fluid 9-Weapon Combat &amp; Qinggong Climbing:** Bespoke martial bosses (`12` combat styles including Jiansheng's 64-sword Bagua Mandala, 9-Break sword forms, and armored Nantianmen Warlord duels), full-body ROM with 9-weapon locomotion and blue-celadon dodge echoes, free-form vertical Qinggong climbing across curved roofs, cliffs, Leifeng Pagoda, and Wudang summit terraces, systemic zero-clipping arena and interior physics, Houdini 22 modular NPC &amp; boss kit, `65,536`-grain compute PBD (`0.26 ms` GPU), 3D Houdini fluid boss/dungeon VFX, 4-element Sparse Pyro 6-way flipbooks, and `11` Bullet RBD VAT 3.0 shatterables + `192`-body AVBD furniture (`<= 22.9 MiB` live VFX VRAM).
- **Segmented Song Architecture, Hidden Dungeons &amp; Tactile PBR:** `31` playable regions across `23` historical provinces backed by real elevation data (`5,530 m`) and 1080 CE demographics (`15.89M` households), featuring segmented two-floor Northern Song residences (`8` Qinghe residences, `43` beds), hidden secret dungeons, multi-tier settlement clusters, unified anti-rubber tactile PBR (`0/240` dielectric lock, `52.5×` KTX2 texture cache), 6-species Northern Song trees, Snell/Fresnel water, and Deferred SSR wet stone.
- **72-Hour Living Society &amp; 3D Acoustics:** `100,000` active residents (`20M` empire ledger) with closed-loop 72-hour craft, dining, and sleep ecology simulate alongside combat AI in **`0.645 ms` p50** (`77.2 µs` physics audit), backed by `16`-shard `BLAKE3` Merkle saves (`102.4k` citizens in `3.14 ms` / `0.49 ms` verify), `6`-room 3D OBVHS raytraced audio with Hadamard FDN reverb, `66` interactive SKUs, and analytic SAT obstacle navigation.
- **Pure Rust &amp; Offline-First:** Deterministic integer simulation (`u64` math &amp; ordered maps), live **Ink-Wash ↔ Photoreal** switching, `3`-slot ping-pong Vulkan capture, SIMD &amp; AOT-compiled rule kernels, WCAG 2.2 accessibility controls, and **`1,754`** automated Rust tests across `8` crates with zero cloud dependencies.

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
| **World &amp; Traversal** | **31 seamless 3D regions · hidden dungeons · free-form Qinggong climbing** | Curated hubs | Node maps | Handcrafted zones |
| **Living Simulation** | **100K active · 72h NPC ecology in `0.645 ms` p50** · Merkle saves | Scripted crowds | Static NPCs | Scripted patrols |
| **Bosses &amp; GPU VFX** | **12-style bosses · 64-sword Bagua · `64k` PBD · Houdini 22 · Ink ↔ Photoreal** | Fixed pipeline | 2D sprites | Stamina melee |
| **Stack** | **Native Rust + Bevy (`1,754` tests, `8` crates)** · deterministic · offline | Proprietary engine | Mixed | Proprietary engine |

---

## Quick Start

Requires [Rust `1.97.1`](https://rustup.rs/) (`rust/rust-toolchain.toml`), VS C++ Build Tools, and a Vulkan GPU.

```powershell
# Launch the interactive Bevy client
./tools/bevy_dev.ps1 -Action Play -Release

# Run formatting, Clippy, and all 1,754 Rust tests
./tools/bevy_dev.ps1 -Action Verify -Release
```

**Controls:** `WASD` move · `Space` Qinggong vault &amp; climb · `LMB`/`RMB` strike &amp; deflect · `G` companions · `Ctrl+G` story · `O` options &amp; accessibility · `Ctrl+F8` Ink-Wash ↔ Photoreal · `F10` camera mode · `F11` `中/EN` · `F12` HUD · `M` Empire Atlas.

---

## Archive

<details>
<summary><strong>Gallery Proof Sheet, Releases &amp; Workspace Crates</strong></summary>

<br />

![Jianghu 6-panel proof sheet showing Qinghe Long Street two-floor cutaway, Jiansheng 64-sword Bagua Mandala boss formation, Nantianmen Gate armored Warlord shockwave duel, free-form Qinggong climb on Leifeng Pagoda, Houdini 22 emerald-brocade Song character craft, and the 23-province Song Empire Atlas](docs/media/showcase-sheet.jpg)

- **Latest ([`showcase-2027-01-02`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2027-01-02)):** Synced to `1,754`-test / `8`-crate build with systemic anti-clipping polish, fluid Wuxia VFX, 9-weapon full-body locomotion, blue-celadon dodge echoes, Houdini 22 modular NPC/boss pipeline, 12-style Boss Pantheon (64-sword Bagua Mandala &amp; Nantianmen Warlord), free-form Qinggong climbing, full `1080p60` reels, stills, refreshed 6-panel proof sheet &amp; checksums
- **Previous Releases:**
  [`2027-01-01`](https://github.com/ForTe13X/jianghu-showcase/releases/tag/showcase-2027-01-01) ·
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
