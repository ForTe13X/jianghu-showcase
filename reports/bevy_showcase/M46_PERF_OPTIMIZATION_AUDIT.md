# M46 Continuous Performance Optimization Pass Audit

- **Date**: 2026-12-13
- **Machine**: AMD Ryzen AI MAX+ 395 (16C/32T, 95.6 GiB RAM) · NVIDIA GeForce RTX 4090 · Rust `1.97.1` (`--release`, `x86_64 AVX-512 VBMI/VNNI + AVX2 inline asm`)
- **Benchmark Command**: `.\tools\bevy_dev.ps1 -Action BenchM46` (`jianghu_bench --m46-perf`)
- **Workspace Gate**: `.\tools\bevy_dev.ps1 -Action Verify` → **`60 / 60` unit tests PASS**, **`0` clippy warnings** (`-D warnings`)

---

## 1. Optimization Changes Shipped in M46

1. **Zero-Dependency Deterministic Parallel Autonomous Living Cohort (`jianghu_sim::desiring_living`)**:
   - Added `PreparedSongDayContext` hoisting per-day adjusted Yuanfeng prices (`adj_cost_wen[7]`) and frost status once per day, eliminating `7 × N` integer divisions per simulated day.
   - Added `run_coupled_song_cohort_parallel` using Rust stdlib `std::thread::scope` across contiguous resident slices (`CompactSongResident = 200 B` zero-heap `Copy` POD), reducing totals and BLAKE3 `StateHash` in exact ascending `0..resident_count` index order for **100% bit-exact scalar parity**.
2. **O(1) Tier-0 Resident Reverse-Lookup LUT (`jianghu_sim::life_sim`)**:
   - Replaced the O(32) linear scan inside `LivingWorldRoutineState::resident_for_agent` (invoked inside `SimWorld::step`'s hot Tier-0 loop) with a flat prebuilt `agent_to_resident: Vec<u8>` LUT (`u8::MAX` sentinel).
3. **Inlined Spatial Hash Hot Path (`jianghu_sim::agents`)**:
   - Annotated `SpatialHash::{bucket, insert, query_rect}` with `#[inline(always)]` to eliminate indirect call overhead during 60 Hz local crowd separation.
4. **Zero-Re-Layout Bevy UI Dirty-Checking & Buffer Reuse (`jianghu_client::{hud, wuxia_overlay}`)**:
   - Added `set_text_if_changed` inspecting `txt.as_ref().0` before mutating `Text` so unchanged strings never set Bevy's `Changed<Text>` flag or trigger `cosmic-text` glyph re-shaping.
   - Added `Local<...>` dirty caches on location title/subline, HP/Qi vital numerals, showcase caption/combo, minimap coordinates (`1 m` grain), and the 5-slot MMORPG buff tray (skipping `Vec` + 5 `String` + 5 `Handle<Image>` rebuilds on ~98% of frames), replaced per-frame whisper `Vec::collect()` with a stack `[Option<&CombatLogEntry>; 2]`, and reused a `Local<Vec<...>>` scratch buffer for minimap NPC sorting.

---

## 2. Measured Hardware Benchmarks (`BenchM46`)

| Workload | Baseline / 1T | M46 Optimized | Speedup / Throughput | Determinism |
|---|---:|---:|---:|---|
| **Autonomous Living Cohort (`2,000 × 365d = 730,000` rd)** | `136.54 ms` | **`21.92 ms`** (`16T` prepared) | **`6.23×`** · **`33.30M rd/s`** | `hash = 75909798689e0ee0` (**Bit-Exact OK**, `H = 2.301 b`, `0` viol) |
| **Autonomous Living Cohort (`10,000 × 365d = 3,650,000` rd)** | `696.54 ms` | **`86.74 ms`** (`16T` prepared) | **`8.03×`** · **`42.08M rd/s`** | `hash = 6d91507322c75a41` (**Bit-Exact OK**, `H = 2.305 b`, `0` viol) |
| **`CompactSongResident` Zero-Heap POD Size** | `<= 256 B` budget | **`200 B`** (`Copy`) | `21.9%` under budget | Verified by unit test |
| **`100,000`-Agent Tiered 60 Hz Step (`180` ticks)** | `p50 = 0.225 ms` | **`p50 = 0.210 ms`** (`mean 0.236 ms`) | `98.6%` 60 Hz headroom | `hash = 28c8d49f4d5cc5c6` (**Bit-Exact OK**) |
| **`Full-100K` Integrate (`AVX2 + prefetcht0`)** | `0.026 ms` scalar | **`0.013 ms`** | **`2.02×`** | Bit-Exact OK |
| **`Full-100K` AoE Sweep (`AVX2 + bsf_asm`)** | `0.070 ms` scalar | **`0.018 ms`** | **`3.79×`** | Bit-Exact OK |
| **`LUT64_VPERMB` (`102,400 B`, AVX-512 VBMI)** | `22.00 us` scalar | **`1.00 us`** | **`22.00×`** | Bit-Exact OK |
| **`MLP64_VNNI` (`6,400` params, AVX-512 VNNI)** | `895.4 ns/eval` | **`94.8 ns/eval`** | **`9.45×`** | Bit-Exact OK |
| **`LISP_AOT` vs `FORTH_VM` (`100K` tuples)** | `93.55 ns/tuple` | **`7.80 ns/tuple`** | **`12.00×`** | Bit-Exact OK |
| **`EVENT_Q` (`1M` pending, `25K` ops/step)** | `7.399 ms` Heap | **`0.176 ms`** Wheel | **`42.13×`** | Deterministic |
| **`20,000,000` Song Empire SoA (`32 B/res`)** | `610.4 MiB` RAM | **`0.092 ms/tick`** (`1T`) | **`99.5%` 60 Hz headroom** | Deterministic |
