# M100 Asset PBR Fidelity, KTX2 BC7/BC5 Cook & 6-DoF Alpine Slope Audit
# (M100 资产精雕升级、KTX2 BC7/BC5 贴图烘焙与 6-DoF 坡面贴合审计报告)

- **Overall Audit Verdict (总评结论)**: `PASS`
- **Report-70 Gap Addressed (闭环缺口)**: High Gap #3 — `ASSET_PBR_FIDELITY` (`54.0%` baseline depth; Struggle 1 Absorption Gap & Priority #6 KTX2 / Micro-PBR / 6-DoF Settling)
- **Wave 5A/5B Hero GLB Upgrade (Wave 5A/5B 核心建筑升级)**: **`7/7` PASS** | Total Triangles: `7,832` → **`115,348`** (**`14.73x`** density boost) | All `>= 6` multi-material PBR slots with packed `metallicRoughnessTexture` + Scharr OpenGL Normal + 2D-FFT Albedo
- **KTX2 Encoder Status (编码器实测状态 — 零粉饰)**: `LIVE_BC7_BC5_ENCODE` | `toktx`: `toktx v4.4.2` (`E:\Tools\ktx\bin\toktx.exe`) | `ktx`: `ktx version: v4.4.2` (`E:\Tools\ktx\bin\ktx.exe`)
- **KTX2 Cooked & Verified (实机烘焙与头校验)**: `60` KTX2 textures encoded (`BC7` + `BC5` + full mipchain + Zstd) into staging cache + `241/241` existing `rust/assets/pbr/*.ktx2` headers verified
- **Offline 6-DoF Alpine Slope Settling (离线 6-DoF 坡面贴合)**: `PASS` across `0°..35°` sweep, curved alpine ridge (`-99.8%` sink clip), 7/7 Wave 5A/5B GLB footprints, and `3/3` anti-tautology negative controls caught

---

## 1. Wave 5A & Wave 5B Hero GLB Upgrade — Before vs. After & AR7 Parity
## (Wave 5A/5B 建筑资产升级前后对比与 AR7 包围盒尺度一致性)

Every upgraded GLB preserves its exact filename, grounded base (`|y_min| <= 0.02 m`), MikkTSpace `TANGENT` attributes, unit-length finite normals, and AR7 bounding-box parity (`<= 5.0%` per-axis drift, anchored to `1.72 m` human scale).

| Asset File (`rust/assets/models/...`) | Before Tris | After Tris | Density | Mats (MR Tex) | Before Bounds (m) | After Bounds (m) | Max AR7 Drift | `y_min` (m) | Status |
|---|---:|---:|---:|:---:|:---:|:---:|---:|---:|:---:|
| `m94_jingdezhen_dragon_kiln_chimney.glb` | 1,496 | **13,700** | **9.16x** | 6→**8** (`0→8`) | `3.60×5.05×2.70` | `3.61×5.05×2.70` | `0.21%` | `0.0000` | **PASS** |
| `m94_lushan_white_deer_stone_gate.glb` | 436 | **10,468** | **24.01x** | 4→**6** (`0→6`) | `4.86×4.86×1.46` | `4.86×4.86×1.48` | `0.93%` | `0.0000` | **PASS** |
| `m94_yellow_crane_bronze_bell_tower.glb` | 932 | **19,384** | **20.80x** | 5→**7** (`0→7`) | `3.41×5.02×3.42` | `3.45×5.02×3.45` | `1.14%` | `0.0000` | **PASS** |
| `m96_bianhe_double_sluice_winch.glb` | 1,200 | **19,724** | **16.44x** | 6→**6** (`0→6`) | `5.00×5.06×3.00` | `4.98×5.06×3.10` | `3.18%` | `0.0000` | **PASS** |
| `m96_cangzhou_salt_granary_tower.glb` | 1,188 | **17,668** | **14.87x** | 6→**7** (`0→7`) | `4.94×5.22×4.83` | `4.95×5.22×4.80` | `0.66%` | `0.0000` | **PASS** |
| `m96_luzhou_tea_horse_relay_arch.glb` | 1,348 | **19,080** | **14.15x** | 5→**6** (`0→6`) | `4.78×5.00×1.51` | `4.76×5.00×1.52` | `0.43%` | `0.0000` | **PASS** |
| `m96_zigong_zhuotong_salt_derrick.glb` | 1,232 | **15,324** | **12.44x** | 5→**7** (`0→7`) | `4.08×5.22×2.25` | `4.15×5.26×2.25` | `1.67%` | `0.0000` | **PASS** |

### Architectural & Visual Fidelity Highlights (营造法式精雕与 1:1 审图修正)
- Replaced boxy primitive massing (`436–1,496` tris, flat scalar roughness) with multi-material *Yingzao Fashi* geometry: concave *juzhe* (`举折`) upturned roofs with flush 3D cylindrical tile ribs (`筒瓦`) and *wadang* eaves drip caps, articulated 3D *dougong* (`斗拱`) bracket rows, carved *Xumizuo* stepped stone plinths & *baogushi* drum buttresses (`抱鼓石`), lathe-revolved Qingbai porcelain vessels / imperial Chu bronze bell (36 raised bronze boss nipples) / tripod *ding* censer / flanged iron salt cauldron, slatted drying racks, riveted oak canal sluice gate with interlocked forged-iron lifting chains, spoked wooden bull-wheel hoist, and warm recessed oiled-paper lattice windows.
- **1:1 Visual Audit Defect Closure (Law 1 Candid Fix)**: Initial Blender 1:1 studio previews exposed two genuine geometry defects — (a) roof tile rib Euler pitch sign inversion causing slanted ribs on curved roof slopes, and (b) alternating flat-ring gaps on the Bianhe sluice lifting chains. Both were corrected via exact quaternion alignment (`Vector((0,0,1)).rotation_difference(dv)`) and interlocking orthogonal torus links, then re-baked and re-verified 1:1.

---

## 2. KTX2 (`BC7`/`BC5`) Mipmap & Micro-PBR Texture Audit
## (KTX2 BC7/BC5 多级渐远纹理与微表面 PBR 质检)

- **Existing `rust/assets/pbr/` KTX2 Library**: `241/241` valid KTX2 headers (`201.00 MiB` total, `241/241` PoT, `241/241` full mipchain; formats: `{'VK_FORMAT_BC7_UNORM_BLOCK': 99, 'VK_FORMAT_BC7_SRGB_BLOCK': 80, 'VK_FORMAT_BC5_UNORM_BLOCK': 62}`).
- **Wave 5A/5B Embedded PBR Textures**: `45` unique maps across `141` GLB image slots — **`45/45` PoT**, **`45/45` anti-clay Sobel pass**, **`15/15` normal-map unit-length pass** (`mean | ||n|| - 1 | <= 0.025`, `nz > 0` >= `99%`).

### 2.1 Wave 5A/5B Unique Embedded PBR Texture & KTX2 Cook Table

| Texture Stem | Role | Src Size | PoT | Sobel Mean / Std (Anti-Clay) | Normal Unit Err (Mean/P95) | Target Codec | Cooked KTX2 Format & Mips | VRAM (RGBA8 → BC) | Disk KTX2 |
|---|---|---:|:---:|:---:|:---:|:---:|:---|---:|---:|
| `wave5_kiln_brick_normal` | `normal` | `256×256` | YES | `0.0838` / `0.0797` (PASS) | `0.0019` / `0.0039` (OK) | `BC5` | `BC5_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `71 KiB` |
| `wave5_kiln_brick_albedo` | `albedo` | `512×512` | YES | `0.0193` / `0.0187` (PASS) | — | `BC7` | `BC7_SRGB_BLOCK` · `10` mips · `ZSTANDARD` | `1365→341 KiB` (4.0x) | `269 KiB` |
| `wave5_kiln_brick_orm` | `orm` | `256×256` | YES | `0.0727` / `0.0886` (PASS) | — | `BC7` | `BC7_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `52 KiB` |
| `wave5_qingbai_porcelain_normal` | `normal` | `256×256` | YES | `0.0070` / `0.0046` (PASS) | `0.0008` / `0.0028` (OK) | `BC5` | `BC5_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `75 KiB` |
| `wave5_qingbai_porcelain_albedo` | `albedo` | `512×512` | YES | `0.0066` / `0.0055` (PASS) | — | `BC7` | `BC7_SRGB_BLOCK` · `10` mips · `ZSTANDARD` | `1365→341 KiB` (4.0x) | `224 KiB` |
| `wave5_qingbai_porcelain_orm` | `orm` | `256×256` | YES | `0.0072` / `0.0048` (PASS) | — | `BC7` | `BC7_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `55 KiB` |
| `wave5_seasoned_timber_normal` | `normal` | `256×256` | YES | `0.0804` / `0.0579` (PASS) | `0.0019` / `0.0039` (OK) | `BC5` | `BC5_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `75 KiB` |
| `wave5_seasoned_timber_albedo` | `albedo` | `512×512` | YES | `0.0167` / `0.0163` (PASS) | — | `BC7` | `BC7_SRGB_BLOCK` · `10` mips · `ZSTANDARD` | `1365→341 KiB` (4.0x) | `241 KiB` |
| `wave5_seasoned_timber_orm` | `orm` | `256×256` | YES | `0.0358` / `0.0637` (PASS) | — | `BC7` | `BC7_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `39 KiB` |
| `wave5_cast_iron_normal` | `normal` | `256×256` | YES | `0.0531` / `0.0288` (PASS) | `0.0019` / `0.0039` (OK) | `BC5` | `BC5_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `76 KiB` |
| `wave5_cast_iron_albedo` | `albedo` | `512×512` | YES | `0.0104` / `0.0053` (PASS) | — | `BC7` | `BC7_SRGB_BLOCK` · `10` mips · `ZSTANDARD` | `1365→341 KiB` (4.0x) | `243 KiB` |
| `wave5_cast_iron_orm` | `orm` | `256×256` | YES | `0.0296` / `0.0167` (PASS) | — | `BC7` | `BC7_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `69 KiB` |
| `wave5_kiln_ember_normal` | `normal` | `256×256` | YES | `0.0521` / `0.0285` (PASS) | `0.0019` / `0.0039` (OK) | `BC5` | `BC5_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `76 KiB` |
| `wave5_kiln_ember_albedo` | `albedo` | `512×512` | YES | `0.0362` / `0.0274` (PASS) | — | `BC7` | `BC7_SRGB_BLOCK` · `10` mips · `ZSTANDARD` | `1365→341 KiB` (4.0x) | `268 KiB` |
| `wave5_kiln_ember_orm` | `orm` | `256×256` | YES | `0.0600` / `0.0393` (PASS) | — | `BC7` | `BC7_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `60 KiB` |
| `wave5_dark_slate_tile_normal` | `normal` | `256×256` | YES | `0.0423` / `0.0381` (PASS) | `0.0019` / `0.0041` (OK) | `BC5` | `BC5_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `67 KiB` |
| `wave5_dark_slate_tile_albedo` | `albedo` | `512×512` | YES | `0.0101` / `0.0052` (PASS) | — | `BC7` | `BC7_SRGB_BLOCK` · `10` mips · `ZSTANDARD` | `1365→341 KiB` (4.0x) | `227 KiB` |
| `wave5_dark_slate_tile_orm` | `orm` | `256×256` | YES | `0.0381` / `0.0171` (PASS) | — | `BC7` | `BC7_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `40 KiB` |
| `wave5_lushan_granite_normal` | `normal` | `256×256` | YES | `0.0735` / `0.0674` (PASS) | `0.0019` / `0.0039` (OK) | `BC5` | `BC5_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `74 KiB` |
| `wave5_lushan_granite_albedo` | `albedo` | `512×512` | YES | `0.0196` / `0.0176` (PASS) | — | `BC7` | `BC7_SRGB_BLOCK` · `10` mips · `ZSTANDARD` | `1365→341 KiB` (4.0x) | `267 KiB` |
| `wave5_lushan_granite_orm` | `orm` | `256×256` | YES | `0.0548` / `0.0777` (PASS) | — | `BC7` | `BC7_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `51 KiB` |
| `wave5_tarnished_brass_normal` | `normal` | `256×256` | YES | `0.0260` / `0.0145` (PASS) | `0.0019` / `0.0037` (OK) | `BC5` | `BC5_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `76 KiB` |
| `wave5_tarnished_brass_albedo` | `albedo` | `512×512` | YES | `0.0107` / `0.0059` (PASS) | — | `BC7` | `BC7_SRGB_BLOCK` · `10` mips · `ZSTANDARD` | `1365→341 KiB` (4.0x) | `242 KiB` |
| `wave5_tarnished_brass_orm` | `orm` | `256×256` | YES | `0.0151` / `0.0131` (PASS) | — | `BC7` | `BC7_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `57 KiB` |
| `wave5_oxblood_lacquer_normal` | `normal` | `256×256` | YES | `0.0203` / `0.0111` (PASS) | `0.0019` / `0.0038` (OK) | `BC5` | `BC5_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `78 KiB` |
| `wave5_oxblood_lacquer_albedo` | `albedo` | `512×512` | YES | `0.0083` / `0.0055` (PASS) | — | `BC7` | `BC7_SRGB_BLOCK` · `10` mips · `ZSTANDARD` | `1365→341 KiB` (4.0x) | `249 KiB` |
| `wave5_oxblood_lacquer_orm` | `orm` | `256×256` | YES | `0.0105` / `0.0076` (PASS) | — | `BC7` | `BC7_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `50 KiB` |
| `wave5_chu_bronze_normal` | `normal` | `256×256` | YES | `0.0326` / `0.0181` (PASS) | `0.0019` / `0.0038` (OK) | `BC5` | `BC5_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `76 KiB` |
| `wave5_chu_bronze_albedo` | `albedo` | `512×512` | YES | `0.0104` / `0.0053` (PASS) | — | `BC7` | `BC7_SRGB_BLOCK` · `10` mips · `ZSTANDARD` | `1365→341 KiB` (4.0x) | `254 KiB` |
| `wave5_chu_bronze_orm` | `orm` | `256×256` | YES | `0.0231` / `0.0209` (PASS) | — | `BC7` | `BC7_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `63 KiB` |
| `wave5_canal_ashlar_normal` | `normal` | `256×256` | YES | `0.0645` / `0.0613` (PASS) | `0.0019` / `0.0039` (OK) | `BC5` | `BC5_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `73 KiB` |
| `wave5_canal_ashlar_albedo` | `albedo` | `512×512` | YES | `0.0179` / `0.0168` (PASS) | — | `BC7` | `BC7_SRGB_BLOCK` · `10` mips · `ZSTANDARD` | `1365→341 KiB` (4.0x) | `242 KiB` |
| `wave5_canal_ashlar_orm` | `orm` | `256×256` | YES | `0.0459` / `0.0731` (PASS) | — | `BC7` | `BC7_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `44 KiB` |
| `wave5_ochre_roof_tile_normal` | `normal` | `256×256` | YES | `0.0430` / `0.0387` (PASS) | `0.0019` / `0.0041` (OK) | `BC5` | `BC5_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `68 KiB` |
| `wave5_ochre_roof_tile_albedo` | `albedo` | `512×512` | YES | `0.0063` / `0.0033` (PASS) | — | `BC7` | `BC7_SRGB_BLOCK` · `10` mips · `ZSTANDARD` | `1365→341 KiB` (4.0x) | `212 KiB` |
| `wave5_ochre_roof_tile_orm` | `orm` | `256×256` | YES | `0.0362` / `0.0166` (PASS) | — | `BC7` | `BC7_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `48 KiB` |
| `wave5_lattice_paper_normal` | `normal` | `256×256` | YES | `0.0277` / `0.0154` (PASS) | `0.0019` / `0.0038` (OK) | `BC5` | `BC5_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `76 KiB` |
| `wave5_lattice_paper_albedo` | `albedo` | `512×512` | YES | `0.0074` / `0.0038` (PASS) | — | `BC7` | `BC7_SRGB_BLOCK` · `10` mips · `ZSTANDARD` | `1365→341 KiB` (4.0x) | `219 KiB` |
| `wave5_lattice_paper_orm` | `orm` | `256×256` | YES | `0.0126` / `0.0060` (PASS) | — | `BC7` | `BC7_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `62 KiB` |
| `wave5_hemp_salt_normal` | `normal` | `256×256` | YES | `0.0816` / `0.0332` (PASS) | `0.0019` / `0.0040` (OK) | `BC5` | `BC5_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `61 KiB` |
| `wave5_hemp_salt_albedo` | `albedo` | `512×512` | YES | `0.0111` / `0.0055` (PASS) | — | `BC7` | `BC7_SRGB_BLOCK` · `10` mips · `ZSTANDARD` | `1365→341 KiB` (4.0x) | `228 KiB` |
| `wave5_hemp_salt_orm` | `orm` | `256×256` | YES | `0.0331` / `0.0098` (PASS) | — | `BC7` | `BC7_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `18 KiB` |
| `wave5_seasoned_bamboo_normal` | `normal` | `256×256` | YES | `0.0255` / `0.0230` (PASS) | `0.0019` / `0.0038` (OK) | `BC5` | `BC5_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `75 KiB` |
| `wave5_seasoned_bamboo_albedo` | `albedo` | `512×512` | YES | `0.0151` / `0.0093` (PASS) | — | `BC7` | `BC7_SRGB_BLOCK` · `10` mips · `ZSTANDARD` | `1365→341 KiB` (4.0x) | `256 KiB` |
| `wave5_seasoned_bamboo_orm` | `orm` | `256×256` | YES | `0.0174` / `0.0219` (PASS) | — | `BC7` | `BC7_UNORM_BLOCK` · `9` mips · `ZSTANDARD` | `341→85 KiB` (4.0x) | `39 KiB` |

### 2.2 Standalone `rust/assets/textures/` Audit (100% Power-of-Two Closure)

Scanned `15` standalone PNG textures (`15/15` PoT-ready, **`0` non-PoT flagged** — M107 re-baked all 14 *青河镇* / *汴京* `m39_signage` Northern Song calligraphic PNGs natively at true PoT dimensions).

| Source Texture | Role | Src Size | PoT Ready | Cook Target Size | Sobel Mean / Std | KTX2 Cook Status | Disk KTX2 |
|---|---|---:|:---:|---:|:---:|:---|---:|
| `rust/assets/textures/m39_signage/banner_chuibing.png` | `signage` | `256×512` | YES | `256×512` | `0.0363` / `0.0821` | `COOKED_BC7_ZSTD` (`BC7_SRGB_BLOCK`, `10` mips) | `92 KiB` |
| `rust/assets/textures/m39_signage/banner_diancha.png` | `signage` | `256×512` | YES | `256×512` | `0.0376` / `0.0780` | `COOKED_BC7_ZSTD` (`BC7_SRGB_BLOCK`, `10` mips) | `90 KiB` |
| `rust/assets/textures/m39_signage/banner_ice_drinks.png` | `signage` | `256×512` | YES | `256×512` | `0.0435` / `0.0917` | `COOKED_BC7_ZSTD` (`BC7_SRGB_BLOCK`, `10` mips) | `91 KiB` |
| `rust/assets/textures/m39_signage/banner_wine_flag.png` | `signage` | `256×512` | YES | `256×512` | `0.0442` / `0.0893` | `COOKED_BC7_ZSTD` (`BC7_SRGB_BLOCK`, `10` mips) | `92 KiB` |
| `rust/assets/textures/m39_signage/couplet_winehouse_l.png` | `signage` | `256×1024` | YES | `256×1024` | `0.0357` / `0.0789` | `COOKED_BC7_ZSTD` (`BC7_SRGB_BLOCK`, `11` mips) | `179 KiB` |
| `rust/assets/textures/m39_signage/couplet_winehouse_r.png` | `signage` | `256×1024` | YES | `256×1024` | `0.0353` / `0.0789` | `COOKED_BC7_ZSTD` (`BC7_SRGB_BLOCK`, `11` mips) | `179 KiB` |
| `rust/assets/textures/m39_signage/indoor_scholar_scroll.png` | `signage` | `512×1024` | YES | `512×1024` | `0.0244` / `0.0641` | `COOKED_BC7_ZSTD` (`BC7_SRGB_BLOCK`, `11` mips) | `208 KiB` |
| `rust/assets/textures/m39_signage/indoor_tavern_menu_board.png` | `signage` | `1024×1024` | YES | `1024×1024` | `0.0418` / `0.0940` | `COOKED_BC7_ZSTD` (`BC7_SRGB_BLOCK`, `11` mips) | `432 KiB` |
| `rust/assets/textures/m39_signage/plaque_huichuntang.png` | `signage` | `1024×256` | YES | `1024×256` | `0.0364` / `0.0836` | `COOKED_BC7_ZSTD` (`BC7_SRGB_BLOCK`, `11` mips) | `85 KiB` |
| `rust/assets/textures/m39_signage/plaque_jianzhan_teahouse.png` | `signage` | `1024×256` | YES | `1024×256` | `0.0385` / `0.0853` | `COOKED_BC7_ZSTD` (`BC7_SRGB_BLOCK`, `11` mips) | `94 KiB` |
| `rust/assets/textures/m39_signage/plaque_night_market.png` | `signage` | `1024×256` | YES | `1024×256` | `0.0387` / `0.0868` | `COOKED_BC7_ZSTD` (`BC7_SRGB_BLOCK`, `11` mips) | `93 KiB` |
| `rust/assets/textures/m39_signage/plaque_qinghe_winehouse.png` | `signage` | `1024×256` | YES | `1024×256` | `0.0409` / `0.0896` | `COOKED_BC7_ZSTD` (`BC7_SRGB_BLOCK`, `11` mips) | `96 KiB` |
| `rust/assets/textures/m39_signage/plaque_qixia_academy.png` | `signage` | `1024×256` | YES | `1024×256` | `0.0396` / `0.0884` | `COOKED_BC7_ZSTD` (`BC7_SRGB_BLOCK`, `11` mips) | `94 KiB` |
| `rust/assets/textures/m39_signage/plaque_smithy.png` | `signage` | `1024×256` | YES | `1024×256` | `0.0367` / `0.0819` | `COOKED_BC7_ZSTD` (`BC7_SRGB_BLOCK`, `11` mips) | `91 KiB` |
| `rust/assets/textures/m40_surveys/song_real_dem_relief.png` | `height_survey` | `1024×1024` | YES | `1024×1024` | `0.0248` / `0.0247` | `COOKED_BC7_ZSTD` (`BC7_UNORM_BLOCK`, `11` mips) | `1150 KiB` |

---

## 3. Offline 6-DoF Alpine Slope Prop-Settling & Anti-Tautology Validation
## (离线 6-DoF 高山坡面贴合与反同义反复负对照校验)

### 3.1 Planar Alpine Slope Sweep (`0°..35°`) — Naive Flat vs. 6-DoF Settled

| Slope | Naive Max Sink (mm) | Naive Max Float (mm) | Naive Normal Err | 6-DoF Settled Sink (mm) | 6-DoF Settled Float (mm) | 6-DoF Normal Err | Contact Ratio | Verdict |
|---:|---:|---:|---:|---:|---:|---:|---:|:---:|
| `0°` | 0.0 | 0.0 | `0.0°` | **0.00** | **0.00** | **`0.000°`** | `100%` | **PASS** |
| `5°` | 71.2 | 71.2 | `5.0°` | **0.00** | **0.00** | **`0.000°`** | `100%` | **PASS** |
| `10°` | 143.6 | 143.6 | `10.0°` | **0.00** | **0.00** | **`0.000°`** | `100%` | **PASS** |
| `15°` | 218.2 | 218.2 | `15.0°` | **0.00** | **0.00** | **`0.000°`** | `100%` | **PASS** |
| `20°` | 296.4 | 296.4 | `20.0°` | **0.00** | **0.00** | **`0.000°`** | `100%` | **PASS** |
| `25°` | 379.7 | 379.7 | `25.0°` | **0.00** | **0.00** | **`0.000°`** | `100%` | **PASS** |
| `30°` | 470.1 | 470.1 | `30.0°` | **0.00** | **0.00** | **`0.000°`** | `100%` | **PASS** |
| `35°` | 570.1 | 570.1 | `35.0°` | **0.00** | **0.00** | **`0.000°`** | `100%` | **PASS** |

- **Curved Compound Alpine Ridge (`24°` + harmonic undulation)**: Naive flat sink `353.1 mm` / float `356.1 mm` → 6-DoF settled sink **`0.70 mm`** / float **`0.70 mm`** (**`-99.8%` terrain clip elimination** at `0.000 ms` runtime cost!).

### 3.2 Real Wave 5A/5B GLB Base Footprint 6-DoF Settling

| Wave 5A/5B GLB | Footprint Contact Pts | Slope | Settled Sink (mm) | Settled Float (mm) | Normal Err | Verdict |
|---|---:|---:|---:|---:|---:|:---:|
| `m94_jingdezhen_dragon_kiln_chimney.glb` | 32 | `6°` | 0.00 | 0.00 | `0.000°` | **PASS** |
| `m94_lushan_white_deer_stone_gate.glb` | 64 | `16°` | 0.00 | 0.00 | `0.000°` | **PASS** |
| `m94_yellow_crane_bronze_bell_tower.glb` | 24 | `12°` | 0.00 | 0.00 | `0.000°` | **PASS** |
| `m96_bianhe_double_sluice_winch.glb` | 32 | `3°` | 0.00 | 0.00 | `0.000°` | **PASS** |
| `m96_cangzhou_salt_granary_tower.glb` | 20 | `4°` | 0.00 | 0.00 | `0.000°` | **PASS** |
| `m96_luzhou_tea_horse_relay_arch.glb` | 64 | `10°` | 0.00 | 0.00 | `0.000°` | **PASS** |
| `m96_zigong_zhuotong_salt_derrick.glb` | 43 | `18°` | 0.00 | 0.00 | `0.000°` | **PASS** |

### 3.3 Anti-Tautology Negative Controls (Must Catch & Reject)

| Negative Control Case | Max Sink (mm) | Max Float (mm) | Normal Err | Contact Ratio | Validator Catch | Failure Diagnostics |
|---|---:|---:|---:|---:|:---:|---|
| `floating_85mm` | 0.0 | 85.0 | `0.0°` | `0%` | **CAUGHT** | floating air-gap 85.00 mm > 2.00 mm; insufficient contact ratio 0.00 < 0.50 |
| `unsettled_flat_25deg` | 326.4 | 326.4 | `25.0°` | `18%` | **CAUGHT** | sunk/clipping 326.42 mm > 2.00 mm; floating air-gap 326.42 mm > 2.00 mm; normal misalignment 25.00 deg > 0.50 deg; insufficient contact ratio 0.18 < 0.50 |
| `sunk_65mm` | 65.0 | 0.0 | `0.0°` | `0%` | **CAUGHT** | sunk/clipping 65.00 mm > 2.00 mm; insufficient contact ratio 0.00 < 0.50 |

---

## 4. M107 Closure Status & Remaining Candid Gaps (Zero Greenwashing)

1. **100% PoT Standalone Signage Closure (`m39_signage`, `15/15` PoT)**: All 14 formerly non-PoT Northern Song calligraphy signage PNGs (`匾额`, `酒旗`, `楹联`, `樊楼时令水牌`, `中堂立轴`) were upgraded natively via `noto_serif_sc_song.ttf` to true Power-of-Two dimensions (`1024×256`, `256×512`, `256×1024`, `1024×1024`, `512×1024`), eliminating `14/14` non-PoT warnings.
2. **Committed Wave-5 BC7/BC5 KTX2 Pack (`rust/assets/pbr/wave5/`)**: `45` Zstd-supercompressed KTX2 textures (`5.31 MiB` < `8.00 MiB` budget) + deterministic `ktx2_manifest.json` (`141` material-slot entries, `valid=True`) are now committed in-tree for `ktx2_runtime.rs` runtime loading.
3. **Wave 1-4 Landmark Hero GLB Upgrade (`16/16` PASS)**: Upgraded all `16` low-poly (`< 2,500` tris) procedural Wave 1-4 *营造法式* landmark & maritime GLBs from `20,434` → **`225,782` tris** (**`11.05x`** density), `>= 5` full 3-map PBR materials each, `y_min = 0.0000 m`, AR7 drift `<= 2.5%` (full per-asset table in `reports/bevy_showcase/M107_ASSET_PBR_UPGRADE_AUDIT.md`).
4. **Remaining Candid Sub-Gaps**: (a) Non-landmark small props and legacy packs outside Wave 1–5B (`m48_ontology`, `m85_song_hand_props`, organic creatures such as `m69_silkroad_camel.glb`) remain out of M107 scope; (b) live Bevy runtime visual verification of KTX2 sidecar binding & upgraded Wave 1-4 landmarks runs in the subsequent integration showcase pass.
