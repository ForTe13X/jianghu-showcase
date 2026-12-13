# M48 Northern Song Material & Item Ontology Network + Parallel Asset Pipeline Audit

- **Date**: 2026-12-13
- **Design Study**: [ITEM_ONTOLOGY_PIPELINE_STUDY.md](../../docs/design/ITEM_ONTOLOGY_PIPELINE_STUDY.md)
- **Core Ontology DAG**: [ontology.rs](../../rust/crates/jianghu_core/src/ontology.rs) (`12` Origin Corridors → `24` Raw Materials → `10` Craft Stations → `24` Intermediate Substrates → `48` Finished Supplies across `7` Domains → `8` Functional Roles + checked non-aliasing `OntologySkuId`)
- **Supply Engine**: [ontology_supply.rs](../../rust/crates/jianghu_sim/src/ontology_supply.rs) (Strict mass-conserving BoM + Zero-Bullwhip Base-Stock `inventory_position = on_hand + on_order` Lead-Time Policy, embedded live in `SimWorld`)
- **Parallel Asset Pipeline**: [asset_pipeline_m48.py](../../tools/asset_pipeline_m48.py) → [manifest.json](../../rust/assets/models/m48_ontology/manifest.json)
- **Showcase Video**: `jianghu_m48_ontology_pipeline.mp4` *(local capture — see contact sheet)* (`1920×1080 @ 30 fps`, `720` frames / `24.0 s`, `44.11 MiB`, `18.8 capture fps`, `0 / 720` track anomalies, **`90.8 / 100` composite photorealism**)
- **Workspace Gate**: `.\tools\bevy_dev.ps1 -Action Verify` → **`65 / 65` unit tests PASS**, **`0` clippy warnings** (`-D warnings`)

---

## 1. Machine-Checked Ontology & Supply-Chain Invariants (`4 / 4` New Unit Tests PASS)

| Invariant / Test | Verification Result |
|---|---|
| `ontology::tests::song_item_ontology_dag_is_complete_orphan_free_and_mass_conserving` | **PASS** — `12/12` corridors, `24/24` raw materials, `10/10` stations, `24/24` intermediates, `48/48` supplies, `8/8` functional roles, **`0` orphans**, **`0` mass violations**, **`0` provenance gaps** |
| `ontology::tests::ontology_sku_id_packing_is_bijective_and_non_aliasing` | **PASS** — `240` packed `(domain, supply, grade, origin, salt)` SKUs bijectively round-trip with **`0` collisions**; invalid bounds rejected cleanly |
| `ontology_supply::tests::strict_bom_prevents_phantom_goods_and_conserves_exact_inputs` | **PASS** — depleted stock strictly blocks phantom crafting; exact BoM inputs craft `1` unit and deduct exact grams to `0` |
| `ontology_supply::tests::base_stock_pipeline_holds_zero_bullwhip_across_40_day_canal_shock` | **PASS** — `120` simulated Song days including a `40`-day Grand Canal embargo (`Days 30..70`) produce **`0` bullwhip overshoots** while crafting `200+` supplies and delivering `40+` corridor shipments |

---

## 2. Parallel Blender `5.3.0` Asset Pipeline Telemetry (`manifest.json`)

- **Wall-Clock Bake Time**: **`1.02 s`** across `6` parallel workers (`5.80 s` cumulative worker time → **`5.69×` parallel speedup**) with shared hash-keyed PNG texture cache on `E:\tmp\jianghu\m48_tex_cache`.
- **Automated GLB Budget Gate**: `<= 600 KiB`, `<= 12,000 tris`, `0` missing `TANGENT` attributes, `>= 1` packed PBR image.

| GLB Asset | Artisan Station | Size | Triangles | Packed Tex | Budget Gate |
|---|---|---:|---:|---:|---|
| `song_silk_brocade_loom.glb` | `宋锦织机坊` | `122.5 KiB` | `896` | `2` | **PASS** |
| `song_dragon_kiln_rack.glb` | `龙泉青瓷晾坯架` | `159.0 KiB` | `1,520` | `2` | **PASS** |
| `song_jade_carving_lathe.glb` | `琢玉旋车坊` | `123.2 KiB` | `916` | `2` | **PASS** |
| `song_tea_roasting_pan.glb` | `西湖焙茶铁锅灶` | `80.0 KiB` | `436` | `2` | **PASS** |
| `song_apothecary_herb_cabinet.glb` | `回春百草药柜` | `124.6 KiB` | `944` | `3` | **PASS** |
| `song_lacquer_dye_vats.glb` | `生漆茜草染缸坊` | `154.6 KiB` | `664` | `3` | **PASS** |

- **Direct Visual QA**: Inspected `m48_00`, `m48_01`, `m48_03`, `m48_04`, `m48_06`; cleared foreground post occlusion on `m48_03` by relocating Qinghe's west artisan row (`回春百草药柜`, `西湖焙茶铁锅灶`, `生漆茜草染缸坊`) to `x = -11.4 m` cleanly visible in Pass 2 (`90.8 / 100` composite photorealism, Detail `98.2`, Naturalism `82.4`, Flat `18.9%`, Neon `0.06%`, `0 / 720` anomalies).
