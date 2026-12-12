# Asset Quality, Visual Fidelity, Animation & Wuxia VFX Pipeline

> Research & engineering plan aligned with `E:\Dev\Bevy\survival-lab-audit` conventions and tools **already installed on this workstation** (all authoring & cache paths strictly on `E:` / `H:`).

---

## 1. Visual Direction: "Cutaway Living Scroll" (清明上河图 × PBR × 泼墨武侠)

Adapting `survival-lab-audit`'s crisp isometric-oblique cutaway readability (`CAMERA_OFFSET = (36, 43, 40)`, orthographic `FixedVertical`, deep contact shadows, muted architectural planes framing lively foreground figures) into a **Northern Song wuxia** identity:

- **Readability Discipline (Ground Low-Contrast, Action High-Contrast)**:
  - Architectural stone flagstones, lime-plaster courtyard walls, *nanmu*/pine plank floors, and grey *tongwa* curved roof tiles stay desaturated and mid-value (`sRGB 0.22–0.58`, roughness `0.68–0.92`) with crisp ambient occlusion seams and subtle mossy weathering along river aprons.
  - Clothing pulls from authentic Song mineral & plant dyes: indigo (*dianqing* 靛青), tea brown (*chahe* 茶褐), unbleached hemp (*subai* 素白), pine smoke charcoal (*songyan* 松烟), vermilion official accents (*zhusha* 朱砂 for Six Doors constables & lacquer pillars), cinnabar hanging lanterns.
  - **Martial VFX break value and chroma budgets intentionally**: HDR emissive cores (`intensity 2.5–8.0`) riding Bevy's ACES/AgX tonemapper + soft thresholded `Bloom`, framed by **dark sumi-ink outer contours** (`sRGB 0.03, 0.035, 0.045`) so sword waves and palms stay unmistakably legible in *both* sunlit courtyards and warm lantern-lit winehouse halls!

---

## 2. Workstation Toolchain Inventory (Zero `C:`/`D:` Writes)

| Tool / Asset | Location on Workstation | Role in Jianghu Pipeline |
|---|---|---|
| **Blender 5.3.0** | `E:\Tools\blender\blender-5.3.0-windows-x64\` | Parametric *Yingzao Fashi* kit modeling, Rigify/humanoid retargeting, headless Python mesh baking, **Vertex Animation Texture (VAT)** export |
| **gltfpack** | `E:\Tools\gltfpack\` | Meshopt vertex/index compression, duplicate material merge, automated triangle decimation (`-si 0.5`, `-si 0.22`) for LOD1/LOD2 `.glb` bundles |
| **KTX-Software (`ktx`)** | `E:\Tools\ktx\` | Offline supercompressed **KTX2** texture transcoding (BC7 RGBA for albedo/emissive, BC5 RG for tangent normals, BC4 R for roughness/AO/masks) with perceptual mipmaps |
| **Real-ESRGAN** | `E:\Tools\realesrgan\` | 2×/4× upscaling & micro-detail enhancement for hand-painted ink wash decals, calligraphy shop banners (*zhao huang* 招幌), and tiled surface syntheses |
| **Sibling `art_baker` pattern** | `E:\Dev\Bevy\survival-lab-audit\bevy-survival-lab\crates\art_baker` | Deterministic Rust offline baker using `bevy_mikktspace`, `intel_tex_2`, `ktx2`, `ruzstd`, and `blake3` content hashes to skip unchanged assets |
| **AI 3D Concept Prototyping (Optional)** | User env `TRIPO_API_KEY` (detected present; never committed) | Rapid hero-prop blockouts (stone lion guardians, Buddha cliff statues, bronze tripods, ornamental wine vats) → Blender decimation/retopo → KTX2 bake (never shipped raw) |
| **FFmpeg 8.1.2** | Read-only system binary (WinGet) | Piped raw RGBA8 → H.264 `yuv420p` (`+faststart`) MP4 showcase encoding & tiled frame-review QA contact sheets written to `E:` |

---

## 3. Recommended 5-Stage Offline Asset Bake Pipeline

```mermaid
flowchart LR
    A["Stage 1: Author / Generate<br/>Blender 5.3 headless Py<br/>Yingzao Fashi modular kits<br/>+ hero props + decals"] --> B["Stage 2: Topology & LODs<br/>gltfpack LOD0 (100%)<br/>LOD1 (45%) · LOD2 (18%)<br/>MikkTSpace tangents"]
    B --> C["Stage 3: Surface & VAT Bake<br/>Procedural / ESRGAN PBR maps<br/>4-region dye-mask RGBA<br/>16-bit VAT pos + octa normal"]
    C --> D["Stage 4: GPU Compression<br/>ktx / intel_tex_2<br/>BC7 albedo · BC5 normal<br/>BC4 ORM · Zstd KTX2"]
    D --> E["Stage 5: Manifest & QA<br/>blake3 asset_catalog.json<br/>fixture footprint lint<br/>play-camera turntable render"]
```

### Concrete Quality Standards per Asset Class (at Playable Camera Distance ~20–45 m)
1. **Architecture (*Yingzao Fashi* 营造法式 Grammar)**:
   - Modular `3.0 m` structural bay (*jian* 间), standard 1st-storey ceiling `3.4 m`, upper eaves overhang `1.1 m` with upturned ridge tips (*chiwei* 鸱吻) and stepped dark-grey cylinder tile ribs (*tongwa* 筒瓦).
   - **Cutaway-native wall construction**: Split walls into *permanent knee plinth* (`0.42 m` high, stays visible when cut away so room topology & doorways never read as floating furniture) + *upper wall bay / lattice screen door (geshan 格扇)* that smoothly switches off or fades when the player enters the building footprint or passes behind the camera-facing south/east wall plane.
   - **Texel density**: `256 px/m` for floors, walls, street flagstones, and interior timber; `512 px/m` for interactive tabletops, shop banners, wine jars, and calligraphy screens; `64–128 px/m` macro splat blending (`natural_soil.wesl` idiom) for riverbanks, mud trails, and moss.
2. **Characters (3-Tier Rig & Material Budget)**:
   - **Zero per-NPC bespoke `Mesh` allocation** (hard rule learned from `survival-lab-audit` Report 04).
   - Every NPC shares one of 6–8 silhouette archetypes (Wanderer, Innkeeper, Scholar, Laborer, Bandit, Six Doors Constable, Elder, Monk) driven by a **4-channel RGBA dye mask** (R = skin, G = outer robe *daopao/yuanlingpao*, B = sash/trousers/hair, A = trim/weapon wrap) packed into `vec4<u32>` instance data — yielding thousands of visually distinct Song citizens in **1 instanced draw call per archetype**.
   - **LOD 0 (Hero & Tier 0 Duelists, 0–38 m)**: 2,200–4,200 tris, 22-bone humanoid skeleton + 4 secondary cloth/ribbon swing bones (sleeves, front robe panel, waist sash, bamboo hat cord). Upper/lower-body masked animation blending so the player can charge a `RT` blade draw or aim `柳叶飞刀` at any right-stick angle while legs strafe along the left-stick vector!
   - **LOD 1 (Tier 0 Distant / Tier 1 District, 38–115 m)**: 450–750 tris driven by baked **Vertex Animation Textures (`crowd_vat.wesl` / `crowd_lod.wesl`)** — `Rgba16Unorm` object-space delta positions + `Rg16Snorm` octahedral normals across core cycles (`idle`, `walk`, `run_panic`, `work_carry`, `sit_tea`, `guard_stance`, `knockdown`), 2-frame cross-blend in vertex shader, **0 CPU skinning cost**.
   - **LOD 2 (> 115 m overview zoom)**: 60–140 tri extruded capsule/douli proxy or octahedral impostor card, shadows disabled.
3. **Destructible Props (Intact + Damaged + Fracture Debris)**:
   - Every interactive prop defines `intact`, `chipped` (optional at `< 50% HP`), `stump/remnant` (persistent flat footprint silhouette after smash so fights visually scar the winehouse and street), `debris_shards` (pooled shared unit shard meshes tinted by material — ceramic glaze, red lacquer plank, bamboo segment, torn xuan paper, glowing charcoal ember — spawned from a fixed-capacity ring buffer to guarantee bounded entity/draw counts during huge AoE combos), and optional `surface_decal` (spilled yellow rice wine puddle, black scorch mark, translucent frost ice crust, torn ink blotch).
4. **Vegetation & Ecology**:
   - Tall segmented bamboo stalks (instanced sway in vertex shader from wind field + impulse bend away from nearby shockwaves, snapping cleanly when hit by slash/blast radii).
   - Multi-plane crown willow/pine clusters along riverbanks (`batched_cards.rs` idiom) with soft sun filtering shadows and shoreline reed tufts + wet mud roughness transition.

---

## 4. Animation Craft for Responsive Real-Time Wuxia Combat

Every martial offering splits into 4 explicit fixed-tick windows (`60 Hz` integers in `SkillTimingSpec`):

1. **Charge / Stance Hold (`RT` held)**: Root drops slightly (`-0.08 m` knee crouch), weapon sweeps back behind lead hip, body twists torso-yaw cleanly toward the right-stick focus vector, shoulder robe billows; at Stage 1 (`0.28 s`) and Stage 2 (`0.65 s`), emit a sharp concentric ink-flash glinting ring at the weapon tip + micro camera tighten (`-4%` ortho scale).
2. **Anticipation / Startup (`4–10 ticks`, `66–166 ms`)**: Fast silhouette pullback — snappy on quick taps (`破风刀`, `柳叶飞刀`), heavier windup on `烈火拳` and `雷神印` so both player input feels weighted and enemy telegraphs can be read and deflected with `LT`.
3. **Active Strike + Hitstop (`4–14 ticks`, plus `3–6 tick` freeze on solid hit)**: Aggressive overshoot arc with smear ribbon mesh locked to tip/root sweep positions (`120°` to `360°`). Freeze attacker + struck enemy animation phase for `3–6` fixed ticks on impact (while sparks, camera micro-jitter, and emissive flash keep pulsing!) — this single technique separates crisp action combat from weightless slicing.
4. **Recovery & Cancel Windows (`10–22 ticks`)**: After active frame end + `4` ticks, **Qinggong Dash (`A`/`Space`)**, **Qi Guard (`LT`)**, or **Offering Page Flip (`LB`/`RB`)** cleanly cancels tail recovery for high-skill fluid flow.

---

## 5. Signature Wuxia VFX Design Catalog (Offering Deck Pages I–III)

| Page / Slot | Skill (`id`) | Silhouette & Motion Language | Core / Ink Rim Palette (Linear HDR) | Lighting & Aftermath |
|---|---|---|---|---|
| **I · X** | **破风刀** `pofeng_dao` | Twin layered crescent blade wave ribbon sweeping forward `125°`, trailing shredded wind slivers & bamboo-leaf swirl | Jade-white core `(3.8, 5.0, 4.6)` · cyan wind body · sumi-ink inner edge | Brief cyan travel glint; kicks up floor dust puffs; slices bamboo & jars cleanly in arc |
| **I · Y** | **横扫千军** `hengsao_qianjun` | Double-stacked counter-rotating `360°` tornado disc ring + expanding calligraphic brush circle on the ground plane | Pale steel-gold core `(4.5, 4.1, 2.9)` · ash-ink vortex band | Radial knockback on foes + outward flying furniture splinters in full ring |
| **I · B** | **柳叶飞刀** `liuye_feidao` | Fan burst of 5–7 elongated gleaming needle blades spinning along crisp tapered contrail ribbons | Silver-ice glint `(4.6, 5.2, 6.0)` · slate streak | Fast micro-spark pops on wall/armor impacts; shatters individual hanging lanterns/jars at range |
| **II · X** | **烈火拳** `liehuo_quan` | Ground-skimming roaring ember surge erupting into a layered vertical lotus plume + shockwave torus + rising cinder swarm | Incandescent gold-white core `(8.0, 4.2, 1.1)` · vermilion flame · soot-black ash shell | Intense warm orange point-light spike (`intensity 280k`, `range 12 m`) + persistent dark scorch/ember decal + ignites braziers |
| **II · Y** | **寒霜掌** `hanshuang_zhang` | Wide `85°` low-hugging glacial mist fan sprouting jagged crystalline frost spikes sequentially outward from caster's palms | Frost-cyan core `(2.4, 5.4, 6.8)` · pale jade crystal facets | Cool cerulean flash + glistening translucent ice-crust ground patch + chilled blue enemy tint & slow |
| **II · B** | **雷神印** `leishen_yin` | Rotating ground talisman seal ring → instantaneous vertical jagged lightning bolt column from sky + orbiting arc tendrils + vertical rebound burst | Violet-white HDR core `(5.8, 5.4, 9.5)` · electric indigo forks · ink-char halo | Dramatic sky-bolt point light (`intensity 420k`), heavy micro-shake, stun sparks orbiting hit foes |
| **III · X** | **点穴破招** `dianxue_pozhao` | Explosive forward pierce streak leaving 4 stepped dash afterimages + concentric spiral pressure cone bursting through the point of contact | Deep azure-gold core `(3.4, 4.8, 7.5)` · crimson meridian shatter burst on posture break | High hitstop (`6` ticks), breaks enemy guard/poise cleanly |
| **III · Y** | **抛网** `pao_wang` | Expanding woven hemp-and-iron-weight cross-grid canopy arching rapidly toward focus point and pinning down across ground/enemies | Oiled bronze-amber weights `(3.2, 2.3, 1.1)` · taut cord lattice | Drops persistent tangled ring decal pinning foes in snare state |
| **III · B** | **蓄力诀** `xuli_jue` | Rising golden-ink meridian rings spiraling inward then bursting outward in a calm lotus dome, leaving rotating shoulder aura beads until consumed | Amber-gold core `(6.0, 4.5, 1.4)` · translucent brush calligraphy floor ring | Buffs next `RT` release to `+50%` power & `+30%` AoE radius; gently pushes back encroaching dust/debris |

---

## 6. M1 Runtime Realization vs. Next Asset Milestones

- **Delivered in M1 (this migration slice)**: Procedural tiled PBR ground/plaster/plank/roof/water/lattice textures generated deterministically at startup, *Yingzao Fashi*-inspired 清河酒楼 (Qinghe Winehouse) + outdoor market street + river stone bridge + bamboo grove + six-doors patrol corner, smooth roof & front-wall indoor/outdoor cutaway transitions, pooled articulated LOD0 wuxia figures + instanced custom WESL shader (`crowd_lod.wesl`) for scaled crowd overview, 9 live data-bridged Soul Sacrifice offering skills with layered HDR emissive + sumi-ink geometric VFX, Bloom + ACES/TonyMcMapface tonemapping, dynamic impact lighting, 9 destructible prop archetypes with bouncing material debris & ground remnant decals, and live offscreen RTX 4090 MP4 capture.
- **M2 Next Steps**:
  1. Port a headless Blender 5.3 exporter script (`tools/art/bake_song_kit.py`) generating curved barrel-tile eaves, carved *dougong* bracket sets, octagonal palace lanterns, porcelain jars, and tapered willow/bamboo meshes optimized via `gltfpack`.
  2. Port `art_baker` (`ktx2` + `intel_tex_2` + `bevy_mikktspace`) for offline BC7/BC5/BC4 KTX2 cooking and `bake_vat.py` for 6-clip animated crowd VAT textures driving 2,000+ visibly animated distant villagers in one draw call.
  3. Add custom WESL scrolled-noise flame/ink ribbon shaders with Voronoi alpha erosion and UV-scrolled sword smear trails replacing faceted alpha rings, plus skeletal upper/lower body aim blending and procedural/foley spatial combat SFX piped straight into the native MP4 capture muxer.
