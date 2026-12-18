# *国漫绘卷* (*Guoman* Stylized Wuxia ACG) Art-Direction Study & Bevy `0.20.1` Engineering Specification

- **Document ID**: `guoman_wuxia_aesthetics_study_v1`
- **Target Modes**: Dual-selectable visual presentation in `jianghu_client` — **`国漫绘卷` (`guoman_huijuan`, Stylized Wuxia ACG)** alongside **`写实古韵` (`song_photoreal`, Northern Song Photoreal Baseline)**
- **Reference Corpus**: 8 *河洛群侠传2* showcase reference frames (`88_35` – `95_35`), audited alongside Jianghu's live Bevy `0.20.1` Forward PBR pipeline (`main.rs`, `skin.wesl`, `botaniq_wind.wesl`, `spec_plane.rs`)
- **Declarative Runtime Spec**: `rust/assets/specs/art_style_presets.json` (100% pure integer / milli / basis-point schema, `< 0.5 ms` hot-reload, zero Rust recompile)
- **Narrative Asset Pack**: `rust/assets/ui/guoman/` (3 *水墨国漫* widescreen cutscene plates `1024×512` + 2 painted half-body *立绘* portraits `512×512` RGBA, `< 4 MB` total)

---

## 1. Visual North Star: *半写实* × *国漫绘卷* Philosophy

Whereas `写实古韵` (`song_photoreal`) pursues grounded museum-grade Northern Song archival realism (restrained earthy chroma, subtle sky haze, chiaroscuro AgX tonal roll-off), **`国漫绘卷` (`guoman_huijuan`)** transforms the exact same deterministic 3D world and *营造法式* architecture into a luminous, painterly *半写实* (semi-realistic) *Guoman* Wuxia scroll:

1. **Painterly Color Temperature Split**: Replace flat neutral grey atmospheric haze with a deliberate **warm amber-peach solar key vs. cool indigo/plum sky shadow fill**, keeping shadow luminance crisp and readable rather than crushed to black.
2. **Hero Silhouette Pop**: Guarantee instant figure-ground readability for *侠客* protagonists and companions across busy plazas, *轻功* rooftop leaps, and sunlit groves via vibrant azure/jade/vermilion silk sashes and subtle Fresnel rim-light grazing.
3. **Architectural & Botanical Jewels**: Elevate *营造法式* glazed emerald *琉璃瓦* eaves, terracotta stall canopies, overhead crimson-and-white lantern garlands, golden *银杏* canopies, and pink *桃花* groves into vivid focal anchors without crossing into plastic neon.
4. ***水墨国漫* Narrative Theatre**: Seamlessly transition world exploration into torn-ink horizontal widescreen *水墨国漫* comic cutscenes, overlapping painted half-body *立绘* portraits, a sleek charcoal-ink dialogue bar with champagne-gold hairline, and teal-cyan highlighted multi-solution RPG choice stacks.
5. **Frameless Minimalist HUD**: Replace cluttered chrome boxes with an ultra-slim translucent dark smoke-gradient top compass ribbon tracking traditional *十二时辰* (`◆ 辰时 08:29 | 西 · 北 · 东 · 南`).

### 1.1 Eight-Frame Reference Deconstruction Matrix

| Ref Frame | Scene & Mood | Key Lighting / Color Signature | Concrete Jianghu Translation |
| :--- | :--- | :--- | :--- |
| **`88_35`** | Sunlit *白马寺* temple plaza from tiled eaves | High-key warm sandstone sun (`~58k lx`), crisp cool blue-violet cast shadows, saturated hero azure-cyan sash (`#2B8AC8` / `#C8E0EE`) against terracotta stall awnings & red hanging lanterns | Daylight `guoman_huijuan` key/fill split, hero sash luminance-chroma separation, catenary red/white lantern strings across Qinghe & Bianjing plazas |
| **`89_35`** | Amber-peach twilight sunset overlooking town roofs | Low-angle golden-peach sun (`~18°` elev) creating warm coral atmospheric scatter (`#F5A26E`) over distant hills, deep cool plum-indigo roof shadows (`#2A1E28`), crisp amber rim-light on hero & rampart, glowing crimson street lanterns | Golden-hour/dusk *国漫绘卷* LUT shift, warm-directional fog scatter, lifted plum ambient fill (`0.42, 0.30, 0.44`), Fresnel silhouette rim boost, emissive lantern halo via `Bloom::NATURAL` |
| **`90_35`** | Crisp sunlit avenue with emerald *琉璃瓦* eaves | Cerulean sky, carved stone fretwork lantern plinths, tall red-tasseled medallion lantern poles, gleaming emerald glazed tile eaves, vibrant pedestrians in muted indigo/ochre letting hero azure pop | *营造法式* emerald *琉璃瓦* specular/albedo vibrance multiplier (`1.26×`), high-clarity sky-blue horizon fog (`start: 155 m`), carved street lantern rhythm |
| **`91_35`** | Giant golden-amber *银杏* tree & village dialogue | Backlit translucent gold-amber ginkgo crown over deeply furrowed trunk, vibrant pink/white/crimson wildflowers, sleek bottom charcoal-ink dialogue bar (`rgba(16,18,22,0.82)`) with champagne-gold top hairline (`#C9A96E`) & `[F] 继续` | Hero tree subsurface warm translucency (`botaniq_wind.wesl` / `willow.wesl`), charcoal-ink dialogue bar geometry & typography spec |
| **`92_35`** | *水墨国漫* sword-vs-fan cutscene + *立绘* portrait | Widescreen letterbox with ragged torn-ink top/bottom edges, warm aged *宣纸* wash (`#C8C0B2`), crisp black comic ink linework & dry-brush hatching, swirling white cloud ribbons, bottom-left painted half-body *立绘* breaking over the lower frame edge | `1024×512` *水墨国漫* cutscene plate spec + `512×512` RGBA painted *立绘* portrait overlap compositing (`guoman_story_ui.rs`) |
| **`93_35`** | *水墨国漫* giant bear smashing boulders | Dramatic high-contrast sumi-e ink washes, dense dry-brush fur/rock cross-hatching, radial impact burst, hero seen in 3/4 back view, bottom-center `旁白` narration strip | M106 secret-crypt boulder/mechanism resolution cutscenes (`cutscene_jianmen_crypt_boulder.png`) using unified torn-ink widescreen frame |
| **`94_35`** | In-world multi-solution RPG choice stack at boulders | 3D world remains live & richly lit behind a floating vertical stack of translucent ink-wash bars; hovered row lights up with luminous **teal-cyan gradient (`#227C85` -> `#42B8C2` bottom rim)**; tags show `[驭兽]` / explosive / strength / leave | Multi-solution *河洛*-style RPG encounter schema in `art_style_presets.json` supporting `[驭兽]`, `[机括]`, `[火药]`, `[体魄]`, `[庖厨]`, `[轻功]` checks |
| **`95_35`** | Pink *桃花* & bamboo cottage + top compass ribbon | Dappled morning sunlight (`~32°`), saturated pink *桃花* blossom cluster against cool emerald bamboo & wildflower verge; top-edge frameless smoke gradient showing `◆ 白天 08 点 29 分` + `西 北 东 南` with tiny center caret | Spring/peach-blossom chroma boost (`1.24×`), ultra-minimalist *十二时辰* top compass ribbon (`◆ 辰时 08:29 \| 西 · 北 · 东 · 南`) |

---

## 2. Pillar I — Lighting, Atmosphere & Color Grading (Bevy `0.20.1`)

All parameters below map directly onto live components already present in `rust/crates/jianghu_client/src/main.rs` (zero external rendering crates required). Integer encodings in `art_style_presets.json` use **basis points (`bps`, `10_000 = 1.0`)**, **millidegrees / tenths of degrees (`deg_x10`)**, **milli-units (`x1000`)**, **lux (`u32`)**, and **sRGB `0..=255` RGBA quads**.

### 2.1 Side-by-Side Bevy `0.20.1` Calibration Matrix

| Bevy `0.20.1` Component / Parameter | `写实古韵` (`song_photoreal`, Live Baseline) | `国漫绘卷` (`guoman_huijuan`, Stylized Wuxia ACG) | Artistic Rationale |
| :--- | :---: | :---: | :--- |
| `DirectionalLight.color` (sRGB) | `[255, 240, 209]` (`1.00, 0.94, 0.82`) | `[255, 224, 184]` (`1.00, 0.88, 0.72`) | Warmer amber-peach key sun echoing `88_35` & `89_35` golden warmth |
| `DirectionalLight.illuminance` (`lux`) | `54_000` | `62_500` | Brighter sunlit specular snap on *琉璃瓦*, silk sashes, and *银杏* leaves |
| Default Sun Elevation (`deg_x10`) | `365` (`36.5°`) | `285` (`28.5°`) | Lower painterly raking angle elongating dramatic shadows & architectural relief |
| Sunset / Golden-Hour Sun Color (sRGB) | `[255, 205, 160]` | `[255, 166, 114]` | Vivid coral-peach rim scatter across hills & eaves (`89_35`) |
| `GlobalAmbientLight.color` (sRGB) | `[163, 201, 247]` (`0.64, 0.79, 0.97`) | `[138, 134, 212]` (`0.54, 0.53, 0.83`) | Cool indigo-plum sky fill eliminating muddy grey shadows (`88_35` / `89_35`) |
| `GlobalAmbientLight.brightness` | `128` | `168` | Lifted shadow readability so dark roofs & foliage retain painterly chroma |
| `AtmosphereEnvironmentMapLight.intensity` (`bps`) | `10_500` (`1.05`) | `11_800` (`1.18`) | Richer sky-dome bounce on ceramic tiles & satin brocade |
| `DistanceFog.color` (sRGB) | `[173, 196, 217]` (`0.68, 0.77, 0.85`) | `[184, 178, 224]` (`0.72, 0.70, 0.88`) | Luminous lavender-azure aerial perspective instead of flat grey mist |
| `DistanceFog.directional_light_color` (sRGBA) | `[255, 235, 199, 89]` (`a=0.35`) | `[255, 198, 148, 138]` (`a=0.54`) | Pronounced golden Mie in-scattering toward the solar disc (`89_35`) |
| `DistanceFog.falloff` (`start_m` / `end_m`) | `128` / `465` | `155` / `540` | Cleaner foreground & midground clarity on vibrant streetscapes (`90_35`) |
| `VolumetricFog.ambient_color` (sRGB) | `[214, 224, 240]` | `[228, 196, 214]` | Subtle rose-plum atmospheric bloom inside valley shafts |
| `VolumetricFog.ambient_intensity` (`bps`) | `550` (`0.055`) | `720` (`0.072`) | Dreamier sunlit bamboo & mountain mist rays (`95_35`) |
| `Exposure.ev100` (`x1000`) | `12_150` (`12.15`) | `11_950` (`11.95`) | `+0.20 EV` crisp bright-world lift without clipping highlights |
| `Tonemapping` | `AgX` | `AgX` | Preserves luminous peach/gold highlight desaturation cleanly |
| `ColorGrading.global.post_saturation` (`bps`) | `10_300` (`1.03`) | `11_850` (`1.185`) | Vibrant *国漫* color separation without neon oversaturation |
| `ColorGrading.global.temperature` (`bps`, signed) | `+60` (`+0.006`) | `+380` (`+0.038`) | Golden scroll warmth across daylight & sunset regimes |
| `ColorGrading.global.tint` (`bps`, signed) | `-50` (`-0.005`) | `+120` (`+0.012`) | Delicate peach-plum editorial bias replacing greenish neutrality |
| `ColorGrading.shadows/highlights.gain` (`bps`) | `10_850` (`1.085`) | `11_250` (`1.125`) | Lifted shadow transparency (**must keep `shadows == highlights`!** See §2.2) |
| `ColorGrading.shadows/highlights.saturation` (`bps`) | `9_250` (`0.925`) | `10_600` (`1.060`) | Keeps cool indigo/plum shadows colorful instead of desaturated soot |
| `ColorGrading.midtones.contrast` (`bps`) | `10_800` (`1.080`) | `11_350` (`1.135`) | Crisp comic-illustration tonal separation on architecture & stone |
| `ColorGrading.midtones.gamma` (`bps`) | `9_700` (`0.970`) | `9_550` (`0.955`) | Punchier midtone weight for hero robes and foliage canopies |
| `ColorGrading.midtones.saturation` (`bps`) | `10_400` (`1.040`) | `11_600` (`1.160`) | Rich midtone chroma for turquoise sashes, emerald tiles & terracotta awnings |
| `Bloom.intensity` (`bps`) | `1_400` (`0.140`) | `2_250` (`0.225`) | Soft sunlit halation on golden *银杏*, red lanterns & *轻功* sword-chi |
| `Bloom.low_frequency_boost` (`bps`) | `6_800` (`0.680`) | `7_800` (`0.780`) | Painterly wide atmospheric veil around bright lanterns & sky horizon |
| `Vignette.intensity` (`bps`) | `1_600` (`0.160`) | `1_150` (`0.115`) | Lighter frame corners preserving bright open-world sky & top compass ribbon |
| `ContrastAdaptiveSharpening.sharpening_strength` (`bps`) | `4_200` (`0.420`) | `5_400` (`0.540`) | Crisp illustrated edge clarity on carved stone bases & ink-like eaves |

### 2.2 Continuous Grading Invariant & Fresnel Rim-Light Shader Hook

1. **`main.rs` Continuity Guard (`shadows == highlights`)**: As documented in `main.rs::qinghe_dusk_grade_is_continuous_at_the_lower_transition`, Bevy `0.20.1`'s `ColorGrading` transitions at linear `0.1`; mismatched `shadows` and `highlights` create a visible luminance band across skin, timber, and water. Both presets in `art_style_presets.json` keep `shadows == highlights` identically while preserving `shadows.saturation < midtones.saturation`.
2. **Stylized Character Fresnel Rim-Light (`skin.wesl` / Actor `ExtendedMaterial`)**:
   - In `song_photoreal`, `rim_light_strength_bps = 1_200` (`0.12`, subtle physical grazing).
   - In `guoman_huijuan`, `rim_light_strength_bps = 4_600` (`0.46`) with Fresnel exponent `rim_power_x100 = 320` (`3.2`) and warm peach-gold rim tint `[255, 214, 166]` modulated by `max(dot(N, sun_dir), 0.15)`:
     ```wgsl
     let ndotv = clamp(dot(p.N, p.V), 0.0, 1.0);
     let fresnel = pow(1.0 - ndotv, rim_power);
     let sun_mask = smoothstep(-0.15, 0.65, dot(p.world_normal, sun_dir));
     let rim_glow = rim_color * fresnel * rim_strength * mix(0.32, 1.0, sun_mask);
     col = vec4(col.rgb + rim_glow, col.a);
     ```
   - This reproduces the signature sunlit shoulder-and-sash edge pop visible in `88_35`, `89_35`, and `90_35` while keeping GPU overhead `< 0.05 ms` on RTX 4090 and leaving `StandardMaterial` PBR energy conservation intact in `song_photoreal`.

---

## 3. Pillar II — Hero & Crowd Silhouette Contrast (*侠客* vs. Masonry)

In `88_35`, `89_35`, and `90_35`, the camera sits in elevated third-person or isometric cutaway looking down over warm beige sandstone flagstones and charcoal-grey roof tiles. The player's eye locks onto the protagonist in `< 100 ms` due to a disciplined **Three-Tier Value & Chroma Hierarchy**:

1. **Tier 1 — Hero & Named Companions (`hero_sash_chroma_bps = 12_800` in `guoman_huijuan` vs `10_000` in `song_photoreal`)**:
   - **Protagonist *行者***: Saturated **Cerulean-Azure (`#2B8AC8`) + Frost-Silk White (`#D8EAF4`)** trailing shoulder/waist sash (`披帛 / 蹀躞带`) layered over charcoal-slate Northern Song `交领右衽` robes (`#2C313A`) with brushed-gold trim (`#C9A45A`). High chroma against warm limestone and cool plum shadows alike.
   - **Companions (*林晚*, *苏书生*, *展捕头*)**: Distinct jewel-tone secondary anchors — *林晚* in **Celadon-Jade (`#3FA88C`) & Ivory Silk**, *苏书生* in **Moon-White & Scholar Indigo (`#3B5B92`)**, *展捕头* in **Vermilion-Iron Lacquer (`#B83B2E`)** — harmonized with M89 aura tints (`companion_render.rs`).
   - **Dynamic *轻功* Motion Readability**: In `song_cloth.rs`, raise sash spring stiffness damping slightly under `guoman_huijuan` so azure silk ribbons sweep smoothly in legible calligraphic S-curves during rooftop vaults rather than noisy high-frequency flutter.
2. **Tier 2 — Street Crowds (`crowd_vat.wesl`, `crowd_chroma_cap_bps = 7_600`)**:
   - Pedestrians wear authentic Northern Song earthy dyes — washed indigo (`#4B6278`), faded hemp (`#8A7D68`), muted moss (`#586E5C`), and dusty plum (`#6D545E`) — strictly capped below hero saturation (`<= 0.76×` hero chroma) so lively streetscapes (`90_35`) never camouflage the player.
3. **Tier 3 — Architectural Masonry & Flagstones (`masonry_chroma_cap_bps = 6_200`)**:
   - Warm weathered limestone (`#A89782`), cool blue-grey paving slates (`#6E7278`), and aged timber (`#5A4333`) remain mid-value neutral canvases, letting *琉璃瓦* roofs, terracotta canopies, red lanterns, and *侠客* sashes sing.

---

## 4. Pillar III — Botanical & Architectural Vibrance (*营造法式* & Living Flora)

Drawing from `88_35`, `90_35`, `91_35`, and `95_35`, `guoman_huijuan` selectively boosts four iconic environmental accents without breaking historical *营造法式* craft discipline (zero plastic neon, respecting `GUOFENG_COUTURE_AESTHETICS_STUDY.md`'s 70/30 rule):

1. **Emerald *琉璃瓦* Glazed Eaves (`glazed_tile_vibrance_bps = 12_600`, `glazed_tile_roughness_bps = 2_800`)**:
   - Double-tier pavilion roofs (`90_35`) display glossy malachite-emerald ceramic tiles (`#247858` -> `#3BA874` sunlit specular ridge) paired with cinnabar-lacquered timber columns (`#8E2E24`) and warm gold upturned ridge ornaments (`鸱吻`).
2. **Terracotta Stall Canopies & Catenary Lantern Garlands (`lantern_warmth_bps = 13_200`, `lantern_emissive_boost_bps = 14_500`)**:
   - Market stalls (`88_35`) use sun-bleached terracotta/persimmon canvas (`#C46347`) casting warm bounce light onto fruit/tea crates.
   - Overhead catenary ropes string alternating **crimson-vermilion spherical silk lanterns (`#D93829`)** and **warm parchment cylindrical lanterns (`#F4DFBE`)** across streets and plazas, switching from matte painted silk in midday (`90_35`) to warm glowing beacons (`emissive × 1.45` feeding `Bloom::NATURAL`) at sunset (`89_35`).
   - Carved square stone lantern pedestals (`90_35`) feature crisp Song fretwork reliefs (`回纹`) and hanging vermilion silk tassels.
3. **Hero Landmark Trees — Golden *银杏* & Pink *桃花* (`foliage_vibrancy_bps = 12_500`, `foliage_backlit_translucency_bps = 6_200`)**:
   - **Giant *银杏* (`91_35`)**: Layered amber-gold (`#E59A28`) to burnt-tangerine (`#D16220`) fan-leaf clusters with high backlit subsurface glow (`pow(clamp(dot(-V, sun_dir), 0.0, 1.0), 3.0) * translucency`) contrasting against deeply furrowed umber bark.
   - **Spring *桃花* & Bamboo Groves (`95_35`)**: Luminous sakura-peach blossom sprays (`#F09BB8` / `#F8CAD9`) paired with dappled jade bamboo (`#4C8A4B`) and multi-hue wildflower verges (`botaniq_wind.wesl` `flower_preserve = 1.0`, boosted chroma `1.25×`).

---

## 5. Pillar IV — *水墨国漫* Cutscene, *立绘* Portrait & RPG Choice Language

Directly distilling reference frames `91_35`, `92_35`, `93_35`, and `94_35`, Wave 2's `guoman_story_ui.rs` renders narrative moments using a cohesive four-layer *水墨国漫* visual grammar:

### 5.1 Widescreen *水墨国漫* Comic Cutscene Plates (`1024×512`, PoT)
- **Frame Aspect & Torn-Ink Border**: `2:1` widescreen scroll band (`1024×512` PoT texture, displayed centered vertically inside a pure `#060608` letterbox theater matte). Top and bottom borders feature organic **ragged dry-brush sumi-e torn-ink edges** (never hard razor-straight rectangles!).
- **Tonal & Line-Art Grammar**:
  - **Base Substrate**: Warm aged *宣纸* (xuan parchment) wash (`#DDD4C4` highlights -> `#A69E90` midtones -> `#38342E` wet-ink shadow pools) with subtle horizontal fiber tooth.
  - **Comic Ink Linework**: Crisp variable-weight charcoal-black ink (`#141210`) combining structural contour strokes, angular comic cross-hatching on rocks/robes, and kinetic dry-brush motion arcs.
  - **Atmospheric Layering**: Flowing translucent ivory-white **cloud/mist ribbons (`#EFEAE0`)** weaving horizontally between foreground silhouettes and background architecture/cliffs (`92_35`, `93_35`), accented by sparse ink-splatter flecks and drifting leaves.
  - **Zero Watermarks / Zero Baked Text**: All text is rendered live by Bevy UI in `noto_serif_sc_song.ttf` so localization and dynamic state remain 100% deterministic.

### 5.2 Painted *国漫* Half-Body Character *立绘* Portraits (`512×512`, RGBA PoT)
- **Compositing & Overlap**: Anchored bottom-left (`left: 4%`, `bottom: 0%`, height `~34%` of viewport), deliberately **overlapping above the lower torn-ink cutscene frame edge** (`92_35`) via clean RGBA alpha transparency!
- **Artistic Style**: Rich *国漫* semi-realistic digital gouache/cel-painterly brushwork — warm sunlit skin tones, sculpted dark-ink facial contours, expressive eyebrows/eyes, dramatic hair strands, and tactile fabric/armor sheen — standing out in full color against the monochrome *水墨* cutscene plate behind it.

### 5.3 Charcoal-Ink Dialogue Bar (`91_35`, `92_35`, `93_35`)
- **Container**: Centered bottom horizontal ribbon (`width: 66%` in narration/exploration, shifted right of *立绘* to `left: 24%..88%` during portrait cutscenes), translucent **Charcoal-Ink (`rgba(15, 16, 20, 0.84)`)** with soft horizontally feathered outer fades.
- **Champagne-Gold Top Hairline**: Delicate `1.5 px` tapered warm champagne-gold divider (`rgba(202, 169, 110, 0.92)`) framing a subtle chamfered speaker nameplate (`旁白` / `行者` / `林晚` / `展捕头`) rendered in warm cream-gold (`#E8CFA0`, `NotoSerifSC` `20 px`).
- **Dialogue Typography**: Crisp pure-white Song serif (`#F4F1EA`, `NotoSerifSC` `21 px`, line-height `1.45`) with `1 px` soft charcoal drop shadow for 100% legibility over bright sunlit grass or snow.
- **Advance Prompt**: Bottom-right compact boxed keycap `[F]` (`rgba(220, 214, 200, 0.85)` border, dark translucent fill) + `继续` (`#EAE5DA`, `16 px`).

### 5.4 Multi-Solution *河洛*-Style Branching Choice Stack (`94_35`)
- **Placement**: Floating vertically over the live 3D world (or cutscene) directly above the dialogue bar (`bottom: 24%`, aligned left with the dialogue text column, `4–6 px` vertical gap between rows).
- **Idle Row**: Translucent ink-wash strip (`rgba(16, 18, 22, 0.74)`) fading smoothly at left/right edges, warm ivory text (`#E8E3D8`), crisp bracketed skill/item prefix tags in pale jade/gold (e.g., `[驭兽]`, `[机括]`, `[火药]`, `[体魄]`, `[庖厨]`, `[轻功]`).
- **Hovered / Selected Row**: Vivid **Teal-Cyan Jade-Mist Highlight Gradient** (`rgba(28, 118, 128, 0.86)` fading gently rightwards) anchored by a luminous **`1.5 px` cyan-teal bottom glow hairline (`rgba(78, 208, 218, 0.95)`)** and pure white crisp text (`#FFFFFF`).
- **Determinism Rule (`AGENTS.md` #1)**: Every choice resolves through a declarative `outcome_tag` and deterministic skill/inventory check (`check_skill` + `check_threshold`), emitting a structured intent to `jianghu_sim` reducers — zero ad-hoc UI state mutation!

---

## 6. Pillar V — Minimalist Top Compass Strip & *十二时辰* Timekeeping (`95_35`)

To maximize world immersion under `国漫绘卷` (and optionally toggled in `[O]` Options), replace heavy corner banners with an ultra-lightweight top-edge compass ribbon (`height: 36 px`, full-width dark smoke vertical fade `rgba(10, 12, 16, 0.58) -> rgba(10, 12, 16, 0.0)`):

```text
 ◆ 辰时 08:29                西          北          东          南
 ──────────────────────                  ▲
```

- **Left Cluster (Time of Day)**: Tiny rotated ivory diamond (`◆`), traditional Northern Song ***十二时辰*** period name (`子时`..`亥时`) paired with 24-hour clock (`08:29`) derived deterministically from `SimWorld.time_of_day_bps` (`0..=10_000`), underscored by a razor-thin `1 px` pale-ivory hairline fading to transparent toward center (`#E6DFD0` at `65%` alpha).
- **Center Strip (Cardinal Compass)**: Spaced Song-serif glyphs `西 · 北 · 东 · 南` scrolling smoothly horizontally with camera yaw, anchored by a tiny `6 px` crisp ivory upward chevron (`▲`) at dead-center indicating current facing bearing (`#F0EBE0`).
- **Safe-Frame Compliance**: Leaves `> 96%` of the viewport completely unobstructed, never collides with `[O]` Options Drawer, `[M]` World Atlas, or `[F9]` CinemaScope bars.

---

## 7. Declarative Spec Contract & Wave 2 Integration Map

`rust/assets/specs/art_style_presets.json` follows `spec_plane.rs` conventions:

- **Schema Version**: `schema_version = 1`, `doc_id = "song_art_style_presets_v1"`.
- **Zero Floats**: Every lighting, grading, shader, and UI parameter uses pure integers (`u8` RGBA `0..=255`, `u16`/`i32` basis points `bps`, `u32` lux, `u16` tenths of a degree `deg_x10`, `u16` meters).
- **Dual Presets**:
  1. `guoman_huijuan` (`国漫绘卷`) — Default spotlight *Guoman* Wuxia ACG preset.
  2. `song_photoreal` (`写实古韵`) — Archival Northern Song photoreal baseline matching live `main.rs`.
- **Three Branching Chinese RPG Encounters (`story_encounters`)**:
  1. `enc_qinghe_hearth_oath` — Linked to **M105 Ch.1 (`campaign.song.ch1_qinghe_hearth`)**: *清河杏林论道 · 古铜掌勺之约* (uses `cutscene_qinghe_hearth_oath.png`, *林晚* & *行者* *立绘*, 4 choices spanning `[庖厨]`, `[侠义]`, `[商道]`, leave).
  2. `enc_jianmen_crypt_boulder` — Linked to **M106 R23 (`crypt.jianmen.golden_ox_arsenal_catacomb`)**: *金牛栈道玄械窟 · 封窟巨石* (direct homage to `93_35` / `94_35`, uses `cutscene_jianmen_crypt_boulder.png` & *行者* *立绘*, 4 choices: `[火药]` blasting powder, `[体魄]` iron pickaxe, `[驭兽]` summon giant mountain bear, leave).
  3. `enc_yuelu_stele_bell` — Linked to **M106 R22 (`crypt.hengshan.zhurong_ember_vault`) & M105 Ch.3**: *祝融火碑秘窟 · 暮钟鸣阵* (uses `cutscene_yuelu_stele_duel.png`, *行者* & *林晚* *立绘*, 4 choices: `[音律]` three dusk bell chimes, `[机括]` pry stone slab lever, `[轻功]` leap over maple archway, leave).
- **Wave 2 Consumer Files (Owned by Wave 2 Rust Agents)**:
  - `options_menu.rs`: Adds `画风模式` toggle (`国漫绘卷` / `写实古韵`) hot-reloading `art_style_presets.json` in `< 0.5 ms`.
  - `main.rs` / `sky_clouds.rs` / `skin.wesl`: Applies active preset's `lighting`, `atmosphere`, `color_grading`, `post_process`, and `stylized_shader` uniforms.
  - `guoman_story_ui.rs` & `hud.rs`: Renders the minimalist *十二时辰* top compass ribbon, charcoal-ink dialogue bar, teal-cyan choice stack, `1024×512` *水墨国漫* cutscene plates, and overlapping `512×512` RGBA *立绘* portraits.
