# M48 Meticulous Northern Song Item & Material Ontology Network + Optimized Asset Production Pipeline

- **Milestone**: M48 (Stride 4 of M45–M49 Campaign)
- **Architectural References**: `<bevy-survival-lab>` Report 41 Stride 2 (Non-Aliasing Checked SKU Packing + Strict Mass-Conserving BoM + Zero-Bullwhip Base-Stock `inventory_position = on_hand + on_order` Lead-Time Policy), Yuanfeng `《元丰九域志》` & `《天工开物》` craft provenance.

---

## 1. Six-Layer Typed Material & Item Ontology DAG (`jianghu_core::ontology`)

Every item supply in Xingzhe Jianghu must be **logically grounded, economically rational, and functionally purposeful**:

```
Layer 0: 12 Origin Biomes & Trade Corridors (Post-Road 2d / Grand Canal 4d / Maritime Bureau 12d)
   ↓
Layer 1: 24 Raw Materials (exact unit mass in grams + Yuanfeng copper price in wen)
   ↓  (processed at Layer 2: 10 Artisan Craft Stations)
Layer 3: 24 Intermediate Substrates (strict BoM 1..3 raw inputs, mass-conserving: out_g <= sum(in_g))
   ↓  (assembled at Layer 2: 10 Artisan Craft Stations)
Layer 4: 48 Finished Northern Song Supplies across 7 Domains:
         [Couture/Garments, Cosmetics/Incense, Gastronomy/Banquet, Medicine/Alchemy,
          Tea/Wine/Beverages, Ceramics/Curios/Music, Martial/Travel Gear]
   ↓
Layer 5: 8 Functional Gameplay Roles:
         [Sustenance, CoutureDignity, FragranceCare, MedicalRecovery,
          MartialEdge, AcousticCulture, TradeArbitrage, CeremonialGift]
```

### Machine-Checked Ontology Invariants (`verify_ontology_invariants()`)
1. **Strict Layered DAG**: Zero cycles; every intermediate strictly consumes Layer-1 raw materials; every finished supply strictly consumes Layer-3 intermediates.
2. **Zero Orphans**: 100% of the `12` Origin Corridors, `24` Raw Materials, `10` Craft Stations, `24` Intermediate Substrates, and `8` Functional Roles are actively referenced in the production graph.
3. **100% Provenance Closure**: Every single one of the `48` Finished Supplies resolves transitively down to explicit Layer-0 Song Origin Corridors and valid transport lead times.
4. **Physical Mass Conservation**: Every recipe satisfies `output_grams <= sum(ingredient_grams * qty)`.
5. **Non-Aliasing Checked SKU Packing (`OntologySkuId`)**: Bit-packed `(domain: 4b, supply_idx: 8b, quality_grade: 4b, origin_corridor: 4b, variant_hash: 12b) -> u32` with checked constructors and bijective round-trip verification (`0` aliasing across all `48 × 5 × 12` SKU combinations).

---

## 2. Strict BoM & Zero-Bullwhip Base-Stock Supply Engine (`jianghu_sim::ontology_supply`)

Adapted from `<bevy-survival-lab>` Report 41 Stride 2:
- **Zero Phantom Goods**: `craft_supply()` validates every intermediate substrate (and recursively refines from raw stock if the artisan station has stock), deducting exact BoM quantities before emitting output.
- **Zero-Bullwhip Lead-Time Replenishment**: Ordering computes `inventory_position = on_hand + on_order` across corridor-specific transit pipelines (`2d` Post-Road, `4d` Grand Canal, `12d` Mingzhou Maritime), placing `order_qty = (base_stock_target - inventory_position).max(0)` so even a 40-day Grand Canal embargo/shock recovers cleanly without oscillatory inventory spikes.

---

## 3. Optimized Parallel Asset Production Pipeline (`tools/asset_pipeline_m48.py`)

Replaces ad-hoc serial baking with a production-grade deterministic bakery:
- **Shared Disk Texture Cache (`E:\tmp\jianghu\m48_tex_cache`)**: SHA-256 keyed PNG cache so unchanged procedural PBR materials skip redundant synthesis across pipeline runs.
- **Parallel Multi-Worker Blender `5.3.0` Dispatch**: Fans out all 6 ontology craft-station GLBs across parallel worker processes with wall-clock timing telemetry.
- **Automated GLB Budget & Integrity Gate**: Parses every emitted GLB's binary header + JSON chunk to verify `triangles <= 12_000`, `size <= 600 KiB`, valid `TANGENT` attributes, and packed PBR textures, emitting `rust/assets/models/m48_ontology/manifest.json`.
