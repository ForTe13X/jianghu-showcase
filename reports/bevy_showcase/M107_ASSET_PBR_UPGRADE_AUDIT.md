# M107 Asset PBR Fidelity Upgrade Audit

- **Overall Audit Verdict**: `PASS`
- **Target Pillar**: `ASSET_PBR_FIDELITY` (closing the 14 non-PoT signage gap, committing the live BC7/BC5 Wave-5 KTX2 pack + manifest, and upgrading all 16 boxy Wave 1–4 *营造法式* landmark GLBs)
- **Standalone `rust/assets/textures/` PoT Readiness**: **`15/15` PoT (`100.0%`)**, `0` non-PoT flagged (previously `1/15` PoT, `14` non-PoT `m39_signage` PNGs)
- **Committed Wave-5 KTX2 Pack (`rust/assets/pbr/wave5/`)**: **`PASS`** | `45` deduplicated Zstd-supercompressed KTX2 files (`5,565,688 B` / **`5.31 MiB`** < `8.00 MiB` budget) | `141` deterministic manifest entries (`schema_version=1`) | Formats: `{'BC7_SRGB': 15, 'BC5_UNORM': 15, 'BC7_UNORM': 15}` | Encoders: `toktx v4.4.2` / `ktx version: v4.4.2`
- **Wave 1–4 Hero Landmark GLB Upgrade**: **`16/16` PASS** | Triangles: `20,434` → **`225,782`** (**`11.05x`** density boost) | Embedded PBR Textures: `93` unique maps (`93/93` PoT, `93/93` Sobel anti-clay, `31/31` tangent normals valid)
- **Wave 5A/5B Preservation Check**: **`7/7` PASS** (`7,832` → **`115,348` tris**, zero regressions)

---

## 1. Standalone `rust/assets/textures/` — 100% PoT Chinese Song Calligraphy Signage

All 14 Northern Song shop plaques (*匾额*), wine flags (*酒旗*), couplets (*楹联*), tavern menu boards (*樊楼时令水牌*), and Su Dongpo scrolls (*中堂立轴*) were natively re-baked at true Power-of-Two dimensions using `noto_serif_sc_song.ttf` with procedural wood/linen/Xuan-paper micro-grain and cinnabar *朱文印* chop seals.

| Texture File | Role | Upgraded Size | PoT | Mip Levels | Sobel Mean / Std (Anti-Clay) | Disk Size |
|---|---|---:|:---:|---:|:---:|---:|
| `rust/assets/textures/m39_signage/banner_chuibing.png` | `signage` | `256×512` | **YES** | `10` | `0.0363` / `0.0821` (PASS) | `71.7 KiB` |
| `rust/assets/textures/m39_signage/banner_diancha.png` | `signage` | `256×512` | **YES** | `10` | `0.0376` / `0.0780` (PASS) | `70.5 KiB` |
| `rust/assets/textures/m39_signage/banner_ice_drinks.png` | `signage` | `256×512` | **YES** | `10` | `0.0435` / `0.0917` (PASS) | `70.5 KiB` |
| `rust/assets/textures/m39_signage/banner_wine_flag.png` | `signage` | `256×512` | **YES** | `10` | `0.0442` / `0.0893` (PASS) | `72.5 KiB` |
| `rust/assets/textures/m39_signage/couplet_winehouse_l.png` | `signage` | `256×1024` | **YES** | `11` | `0.0357` / `0.0789` (PASS) | `140.4 KiB` |
| `rust/assets/textures/m39_signage/couplet_winehouse_r.png` | `signage` | `256×1024` | **YES** | `11` | `0.0353` / `0.0789` (PASS) | `138.4 KiB` |
| `rust/assets/textures/m39_signage/indoor_scholar_scroll.png` | `signage` | `512×1024` | **YES** | `11` | `0.0244` / `0.0641` (PASS) | `175.4 KiB` |
| `rust/assets/textures/m39_signage/indoor_tavern_menu_board.png` | `signage` | `1024×1024` | **YES** | `11` | `0.0418` / `0.0940` (PASS) | `424.0 KiB` |
| `rust/assets/textures/m39_signage/plaque_huichuntang.png` | `signage` | `1024×256` | **YES** | `11` | `0.0364` / `0.0836` (PASS) | `67.9 KiB` |
| `rust/assets/textures/m39_signage/plaque_jianzhan_teahouse.png` | `signage` | `1024×256` | **YES** | `11` | `0.0385` / `0.0853` (PASS) | `79.4 KiB` |
| `rust/assets/textures/m39_signage/plaque_night_market.png` | `signage` | `1024×256` | **YES** | `11` | `0.0387` / `0.0868` (PASS) | `76.5 KiB` |
| `rust/assets/textures/m39_signage/plaque_qinghe_winehouse.png` | `signage` | `1024×256` | **YES** | `11` | `0.0409` / `0.0896` (PASS) | `78.3 KiB` |
| `rust/assets/textures/m39_signage/plaque_qixia_academy.png` | `signage` | `1024×256` | **YES** | `11` | `0.0396` / `0.0884` (PASS) | `75.2 KiB` |
| `rust/assets/textures/m39_signage/plaque_smithy.png` | `signage` | `1024×256` | **YES** | `11` | `0.0367` / `0.0819` (PASS) | `75.1 KiB` |
| `rust/assets/textures/m40_surveys/song_real_dem_relief.png` | `height_survey` | `1024×1024` | **YES** | `11` | `0.0248` / `0.0247` (PASS) | `1768.4 KiB` |

---

## 2. Committed Wave-5 BC7/BC5 KTX2 Pack & Manifest (`rust/assets/pbr/wave5/`)

- **Manifest Path**: `rust/assets/pbr/wave5/ktx2_manifest.json` (`schema_version: 1`, `asset_root_rel: "rust/assets"`, `141` entries mapping all `47` Wave 5A/5B GLB materials × `3` PBR slots onto `45` deduplicated `.ktx2` files).
- **Compression & Integrity**: `toktx v4.4.2` UASTC quality 2 + `--genmipmap` (`--normal_mode --normalize` for tangent normals) → `ktx transcode --target bc7|bc5 --zstd 18 --testrun` + Khronos `ktx2check` + pure-Python KTX2 v2.0 magic/header/SHA-256 verification.
- **Pack Footprint**: `5,565,688` bytes (**`5.31 MiB`** vs. `8.00 MiB` budget — `4.0x` runtime GPU VRAM reduction over RGBA8).
- **Format Distribution**: `15` × `BC7_SRGB` (`512×512`, `10` mips, albedo), `15` × `BC7_UNORM` (`256×256`, `9` mips, packed ORM), `15` × `BC5_UNORM` (`256×256`, `9` mips, tangent normal).

---

## 3. Wave 1–4 Landmark Hero GLB Upgrade (`16/16` PASS)

Upgraded all 16 boxy (`< 2,500` tris, `0` packed ORM maps) procedural architectural, monument, and maritime landmark GLBs across Wave 1 (`m69_wave1`), Wave 2 (`m70_wave2`), Wave 3 (`m71_wave3`), and Wave 4 (`m91_wave4_frontiers`) with *营造法式* geometry: concave *举折* & upturned *飞檐* roofs with flush quaternion-aligned 3D cylindrical *筒瓦* ribs and *瓦当* drip caps, articulated 3D *斗拱* bracket rows, carved *须弥座* plinths, *抱鼓石* drum buttresses, interlocking forged-iron sluice & bell chains, recessed *棱花格扇* glowing lattice windows, lathe-revolved bronze *礼鼎* tripods / *塔刹* finials, and 100% PoT 3-map PBR triples (including PoT `512×256` gilded Chinese calligraphy plaques).

| Wave 1–4 Landmark GLB | Landmark | Before Tris | After Tris | Density | Mats (MR Tex) | Before Bounds (m) | After Bounds (m) | Max AR7 Drift | `y_min` (m) | Status |
|---|---|---:|---:|---:|:---:|:---:|:---:|---:|---:|:---:|
| `m69_jiaozi_bureau_hall.glb` | *益州交子务* | 1,498 | **17,482** | **11.67x** | 6→**7** (`0→7`) | `15.10×10.23×10.89` | `15.08×10.23×10.87` | `0.17%` | `0.0000` | **PASS** |
| `m69_leifeng_pagoda.glb` | *雷峰塔* | 1,842 | **29,706** | **16.13x** | 6→**7** (`0→7`) | `11.50×20.60×11.50` | `11.30×20.90×11.30` | `1.74%` | `0.0000` | **PASS** |
| `m69_mogao_cliff_grotto.glb` | *莫高窟九层楼* | 1,898 | **22,294** | **11.75x** | 5→**6** (`0→6`) | `18.80×16.50×8.30` | `18.80×16.20×8.28` | `1.82%` | `0.0000` | **PASS** |
| `m69_santan_lantern.glb` | *三潭印月* | 1,356 | **8,580** | **6.33x** | 2→**5** (`0→5`) | `2.50×4.42×2.50` | `2.50×4.41×2.48` | `0.80%` | `0.0000` | **PASS** |
| `m69_westlake_huafang.glb` | *西湖画舫* | 1,280 | **9,820** | **7.67x** | 6→**6** (`0→6`) | `4.13×4.44×12.95` | `4.03×4.44×13.25` | `2.43%` | `0.0000` | **PASS** |
| `m70_canal_lock_gate.glb` | *运河复闸* | 1,082 | **19,578** | **18.09x** | 6→**7** (`0→7`) | `13.64×8.70×6.60` | `13.63×8.70×6.60` | `0.04%` | `0.0000` | **PASS** |
| `m70_frontier_beacon_tower.glb` | *边关烽燧* | 664 | **6,824** | **10.28x** | 6→**6** (`0→6`) | `5.80×11.23×5.80` | `5.80×11.23×5.80` | `0.00%` | `0.0000` | **PASS** |
| `m70_peony_garden_pavilion.glb` | *洛阳牡丹亭* | 1,134 | **14,290** | **12.60x** | 6→**7** (`0→7`) | `8.90×8.36×8.90` | `8.90×8.38×8.70` | `2.25%` | `0.0000` | **PASS** |
| `m70_yanyun_fortress_gate.glb` | *燕云边关城楼* | 1,470 | **19,034** | **12.95x** | 6→**7** (`0→7`) | `16.80×14.51×7.60` | `16.80×14.79×7.60` | `1.89%` | `0.0000` | **PASS** |
| `m71_arab_dhow_ship.glb` | *大食蕃舶* | 576 | **8,836** | **15.34x** | 4→**5** (`0→5`) | `3.25×10.00×13.27` | `3.30×10.00×13.60` | `2.48%` | `0.0000` | **PASS** |
| `m71_fanfang_bazaar_hall.glb` | *广州蕃坊* | 1,566 | **19,782** | **12.63x** | 6→**7** (`0→7`) | `15.90×9.91×11.19` | `15.79×9.91×11.19` | `0.72%` | `0.0000` | **PASS** |
| `m71_guangzhou_guangta.glb` | *怀圣光塔* | 1,200 | **8,104** | **6.75x** | 5→**5** (`0→5`) | `8.20×22.43×8.20` | `8.20×22.92×8.34` | `2.19%` | `0.0000` | **PASS** |
| `m71_taishan_fengshan_altar.glb` | *泰山封禅古坛* | 1,106 | **6,758** | **6.11x** | 5→**6** (`0→6`) | `12.60×9.01×12.60` | `12.80×9.14×12.80` | `1.59%` | `0.0000` | **PASS** |
| `m71_taishan_nantianmen.glb` | *泰山南天门* | 1,206 | **19,066** | **15.81x** | 5→**7** (`0→7`) | `15.40×14.15×7.34` | `15.40×14.37×7.20` | `1.96%` | `0.0000` | **PASS** |
| `m91_jianmen_cliff_beacon_braziers.glb` | *剑门关烽火台* | 1,432 | **6,764** | **4.72x** | 5→**5** (`0→5`) | `2.16×3.80×2.16` | `2.16×3.78×2.16` | `0.53%` | `0.0000` | **PASS** |
| `m91_yuelu_academy_stele_arch.glb` | *岳麓书院碑坊* | 1,124 | **8,864** | **7.89x** | 5→**6** (`0→6`) | `4.60×5.34×1.43` | `4.60×5.34×1.43` | `0.00%` | `0.0000` | **PASS** |

### 1:1 Studio Render Visual Audit Defect Closures (Zero Greenwashing)
- Every one of the 16 upgraded Wave 1–4 GLBs was rendered 1:1 via Blender 5.3.0 EEVEE on `E:\tmp\jianghu\m107_previews\` and inspected visually before sign-off.
- **Defects caught and fixed during 1:1 inspection**: (1) *莫高窟九层楼* (`m69_mogao_cliff_grotto.glb`) first-tier roof eave clipped the top of the `莫高禅窟` plaque — repositioned cleanly below the eave soffit; (2) *大食蕃舶* (`m71_arab_dhow_ship.glb`) initial mesh was `3,952` tris (`< 4,000` floor) and shrouds missed the raked masthead — snapped standing rigging flush onto the tilted mast collar and added stern sun-awning, rudder/tiller, deck barrels, and yard lashings (`3,952 → 8,836` tris); (3) *广州蕃坊* (`m71_fanfang_bazaar_hall.glb`) colonnade horseshoe arches widened to meet column capitals seamlessly; (4) *雷峰塔* (`m69_leifeng_pagoda.glb`) roof chord tessellation tightened (`34,938 → 29,706` tris) to keep GLB size lean.
- **Explicit Scope Boundaries (Honest Remaining Sub-Gaps)**: Already-detailed Wave 1–4 assets (`>= 2,500` tris: `m70_longmen_buddha_niche.glb`, `m70_yangzhou_24bridge.glb`, `m91_baidi_river_iron_chain_capstan.glb`), the organic creature `m69_silkroad_camel.glb`, Wave 5A/5B (`115,348` tris), `chargen_v2/`, and small interior/hand prop packs were preserved untouched. Runtime Bevy integration proof of `ktx2_runtime.rs` sidecar binding runs in the Wave 1 integration showcase pass.
