# M52 — Live M45/M48 Ontology & Autonomous Living UI Surfacing + Final Full-Stack Regression Audit

- **Date**: 2026-12-13
- **Showcase Video**: `jianghu_m52_full_integration.mp4` *(local capture — see contact sheet)* (`720` frames, `24.0 s @ 30 fps`, `1920×1080`, `46.11 MiB`, AAC `48 kHz` stereo, `126` spatial SFX cues, `18.4 capture fps`)
- **Contact Sheets & CV Report**: [m52_contact_sheet.jpg](m52_contact_sheet.jpg) (`925.9 KiB`), [m52_annotated_sheet.jpg](m52_annotated_sheet.jpg) (`920.5 KiB`), [M52_FULL_INTEGRATION_QA.md](M52_FULL_INTEGRATION_QA.md)
- **Result**: **PASS — Full 7-Action Regression Green (`Verify` `68/68` PASS + `0` clippy, `PlaytestM50` `90,000` ticks / `0` defects / `det = true`, `ExamM49` `8/8` PASS, `BenchM46` `11.11×` / `67.16M rd/s`, `ShowcaseM52` `91.6/100` composite / `15/16` PASS / `0/720` anomalies, `DiskAudit` `E:` `589.3 GB` free)**

## 1. Live M45 & M48 Telemetry Surfaced in `KeyC` & `KeyM` (Full `ZH / Bilingual / EN` Parity)

1. **`KeyC` (`侠客行卷`) — Tab `行旅·百业` / `Trade` (`character_ui.rs` + `desiring_living.rs`)**:
   - Added `PsychicDriverKind::name_en()` (`Sensory / Objet-a / MemoryCone / Sublimation / Self-Care / Conatus / Amor Fati`) alongside `name_zh()`.
   - Built a dedicated left-side inspect dossier AND 8 live rows for `DrawerTab::Life` in `ZH / Bilingual / EN` displaying:
     - **Row 0 — M45 Autonomous Living Engine**: live grounded citizen count (`32/32`), mean Spinozan `Conatus%`, mean *Guofeng* Couture `Dignity%`, dominant psychic driver (`Conatus (31/32)`), and `200 B` zero-heap POD anti-gaudy guardrail status.
     - **Row 1 — M48 6-Layer Material & Item Ontology DAG**: `12` Origin Corridors → `24` Raw Materials → `10` Artisan Stations → `24` Substrates → `48` Finished Supplies (`7` Domains), live `Crafted` (`48→56`), `In-Transit`, `Delivered`, `Bullwhip = 0`, and `Day` cursor.
     - **Rows 2–7**: Live Northern Song Commerce (`Export`, `Import`, `Commercial Tax`), Town Pulse, top 3 bound Song citizens with their REAL live M45 driver, Conatus%, Couture Dignity%, copper & diary, and 4 Macro Corridors + `[A] Ore Master Forge`.
   - Upgraded `ontology_supply.rs::step_supply_day()` from `finished_stock < 5` to immediate 1-for-1 Base-Stock restocking (`finished_stock < 6`) so live BoM artisan crafting activates cleanly from Day 1 (`ont_crafted = 32` in `ExamM49` #7 and `Craft 56` by Day 7 in `ShowcaseM52` with `0` bullwhip overshoots!).
2. **`KeyM` (`舆图大观`) — SRTM Empire & Regional Dossier Card (`world_map.rs`)**:
   - Appended a crisp, zero-overflow 2-line live telemetry readout to the bottom-left dossier card in full `ZH / Bilingual / EN` parity (`【本体补给 M48】12道→48品 · 造器56 · 在途0 · 牛鞭0` + `【自驱民生 M45】32/32合常理 · 努力63% · 雅韵67%`), verified cleanly via direct pixel inspection on `m52_15.png` (**`93.6 / 100 PASS`**).

## 2. Full Final Regression Matrix (M46 + M49 + M50 + M51 + M52)

| Gate / Action | Measured Outcome | Status |
|---|---|---|
| `Format` + `Verify` | `68 / 68` Rust unit tests (`13 core + 45 sim + 10 world`), `0` clippy warnings (`-D warnings`) | **PASS** |
| `PlaytestM50` (`90,000` ticks) | `5` personas in `18.42 s` (`4,886 ticks/s`), `9/9` regions, `393` skills, `169` activities, `5` save roundtrips, `0` defects, `det = true`, `hash = 3bc04adb2559292d` | **PASS** |
| `ExamM49` (`8` invariants) | `8 / 8 PASS` in `186.04 ms` (`ont_crafted = 32`, `bullwhip = 0`, `viol = 0`, `hash = dc54d0b13ee7bd3b`) | **PASS** |
| `BenchM46` (Performance) | `100K` `SimWorld` **`p50 = 0.209 ms/tick`** (`7.06 MiB` SoA); `20M` Empire `0.080 ms/tick` (`610.4 MiB`); M45 Parallel `10K × 365d` **`11.11×` speedup = `67.16M rd/s`** (`0` violations, bit-exact) | **PASS** |
| `ShowcaseM52` (`1920×1080`) | `720` frames in `39.14 s` (`18.4 capture fps`), asset barrier cleared in `0.90 s` + `36` settle frames, **`0 / 720` anomalies**, **`91.6 / 100` composite** (Detail **`99.4`**, Nat **`85.0`**, Flat **`17.0%`**, Sat **`0.08%`**, `15 / 16 PASS`; `m52_00 = 97.1`, `m52_04 = 96.8`, `m52_03 = 96.5`, `m52_15 = 93.6`, `m52_11 = 92.4`, `m52_13 = 88.1`) | **PASS** |
| `DiskAudit` | `E:` **`589.3 GB`** free, `H:` `1,354.6 GB` free, zero `C:`/`D:` writes | **PASS** |
