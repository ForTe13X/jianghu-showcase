# ADR-0016: Revoke Legacy Pixel-Era Resolution, Font & Texture Constraints (High-Fidelity Bevy Track)

- **Status**: Accepted (Supersedes & formally revokes legacy constraints in ADR-0001, ADR-0006, and early M1–M27 `1280×720` / `256px` caps for the active Bevy `0.20.1` mainline)
- **Date**: 2026-12-11
- **Context**: Early project contracts inherited from the Godot 4.6.2 pixel prototype (`ADR-0001`: `640×360` viewport, nearest-neighbor sampling, `gl_compatibility`; `ADR-0006`: `12px` monospaced pixel font `fusion-pixel-12px-monospaced-zh_hans.ttf`) and initial Bevy bring-up caps (`1280×720` fixed capture target, `256×256` placeholder KTX2s like `linen-fabric`/`leather`/`bare-steel`/`brass`/`aged-wood`, `128–256px` procedural textures, `8×` anisotropy, default shadow atlas) artificially bottlenecked texture sharpness, architectural readability, foliage crispness, and typographic polish on modern desktop GPUs (RTX 4090 class).
- **Decision**:
  1. **Revoke Resolution & Capture Ceilings**:
     - Default Bevy window and offscreen capture resolution unlocked from `1280×720` to **Full HD `1920×1080` (`1080p`)**, with CLI overrides `--width <W>` and `--height <H>` supporting arbitrary resolutions up to **`3840×2160` (4K UHD)** (clamped to `640..=3840` × `360..=2160`, even dimensions for H.264 YUV420p).
     - `tools/bevy_dev.ps1` exposes `-Width` and `-Height` parameters (defaulting to `1920 × 1080` on high-fidelity showcases).
  2. **Revoke 12px Pixel-Font Contract (`ADR-0006`) on Bevy Mainline**:
     - Replace `fusion-pixel-12px-monospaced-zh_hans.ttf` across the HUD, Character Drawer, World Nameplates, and Song Cartographic Worldview Map with **`rust/assets/fonts/noto_serif_sc_song.ttf`** — an OFL-1.1 static Medium-SemiBold (`wght=560`) vector classical *Songti* (`宋体`) TrueType font instantiated from Google Noto Serif SC, delivering razor-sharp anti-aliased CJK typography at arbitrary DPI and window scales.
  3. **Unlock PBR Texture, Mipmap, Shadow & Lighting Fidelity**:
     - Eliminate all `256×256` low-detail placeholder PBR maps (such as the flat `697 B` `linen-fabric-Diffuse.ktx2`, `bare-steel`, `brass`, `aged-wood`, `leather`, `porcelain`) by replacing them with genuine `512×512`–`2048×2048` Zstd-compressed full-mipmap KTX2 PBR triples (`Diffuse` + tangent `nor_gl` + `ARM`).
     - Unlock sampler anisotropy from `8×` to **`16×`** globally, `DirectionalShadowMap` resolution to **`4096×4096`** with tight 4-cascade bounds, `ScreenSpaceAmbientOcclusionQualityLevel::Ultra`, `ContactShadows` `24` steps, and `AtmosphereEnvironmentMapLight` `256×256`.
     - Upgrade in-engine procedural specialty textures (`celadon_tile`, `lattice_window`, `ink_screen`, `plaza_medallion`, `vfx_bagua_array`, combat decals) to `512×512`–`1024×1024` and Song Worldview silk scrolls to **`1024×1024`**.
     - Establish headless **Blender 5.3 GLB Asset Bakery** (`tools/bake_song_assets_blender.py`) and **`toktx` KTX2 PBR Synthesizer** (`tools/upgrade_pbr_textures.py`) as sanctioned reproducible asset pipelines on drive `E:`.
  4. **Preserve Deterministic Core & 100k SoA Invariants**:
     - Zero changes to `AGENTS.md` core simulation determinism (fixed-point `i32`/`mm`/`bps`, named `RngService` streams, `74.0 B/agent` dense SoA layout). Visual fidelity scales freely in `jianghu_client` without adding a single byte to the 100,000-agent store.
- **Consequences**:
  - Immediate leap in micro-texture clarity, shadow crispness, UI legibility, and photorealistic architectural presentation at `1920×1080` and 4K.
  - Legacy `godot/` files remain untouched read-only archive history; all active visual contracts are now governed by ADR-0013 through ADR-0016.
