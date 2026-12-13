# M41 Study: Forensic Visual Defect Remediation, Dual-Tier Typography/i18n, and the Culinary Master Biopic Engine (*Bergson × Spinoza Atomic Ontology*)

> **Scope**: Milestone M41 (`行者江湖` Bevy/Rust Edition) — two tightly coupled tracks:
> 1. **Visual Defects First**: Root-cause elimination of every clipping, terrain-seam, studio-lighting, icon-fidelity, and typography/readability defect audited in M39–M40 showcase frames, plus an internationalized Dual-Tier Typography architecture (`ZH / 中/EN / EN`).
> 2. **Biopic Narrative & Philosophical Ontology Engine (`《味圣行纪 · 庖丁化境》`)**: A deterministic 7-act culinary fanatic biopic narrative spanning 8 extreme ecological frontiers, manic high-security Vault & Viceroy Mansion heists, 10 instrumental non-culinary disciplines, a 10-character Spinozist Power Web, and a Bergsonian *Matter & Memory* × *Creative Evolution* atomic synthesis engine.

---

## Part I — Forensic Visual Defect Fixes & Dual-Tier Typography

### 1. Five Root-Cause Visual Fixes Audited from M39/M40 Showcase Captures

| # | Defect Observed in M39/M40 Frames | Exact Root Cause | M41 Root-Cause Fix |
|---|---|---|---|
| 1 | Two flat crimson rectangular planks protruding through the Hero's upper back (`m39_04`, `m40_04`) | `actors.rs` spawned legacy geometric hat-cord ribbons without the `PlayerDefaultCoat` hide tag when the 27-joint HM08 skinned hero attached | Tagged both legacy cord meshes with `PlayerDefaultCoat` so they automatically hide when HM08 binds |
| 2 | Sharp vertical cliff wall seam behind `翠屏茶寮` on the northern horizon (`m40_07`) | `distant_lod.rs` sampled `sample_continent_ground_height_m` for Ring2 (`256–768 m`) but raw unblended `s.elevation_m` for Ring3 (`768–3072 m`), creating an abrupt ~90 m vertical wall | Unified BOTH Ring2 and Ring3 skirt grids to `sample_continent_ground_height_m` for seamless horizon continuity |
| 3 | Oversized terracotta `WineJar` clipping straight into indoor `蟹酿橙 / 东坡肉` porcelain banquet sets (`m39_03`, `m40_10`) | `settlement.rs` placed full-scale `PropKind::WineJar` props at the exact tabletop coordinates of `清河酒楼 1F`'s four dining tables | Removed the 4 colliding tabletop jars while preserving all 9 counter/wall floor vats and full porcelain feast meshes |
| 4 | Washed-out cream 3D Hero Portrait studio pedestal & recessed boots (`m40_03`) | Overworld `DirectionalLight` illuminated the lit studio pedestal at `y = -140 m`, blowing out contrast | Switched studio backdrop & carved obsidian-jade pedestal to `unlit: true`, lifted Hero boots `+0.045 m` onto pedestal top, strengthened warm 3-point studio rim/key/fill lights |
| 5 | 2-line wrapped `KeyM` SRTM map header, oversized Dossier card clipping `成都府路`, blurry tiny `7.6–9.2 px` serif HUD numerals, flat `misc` icons | Single thin Songti serif used for micro-UI text (`< 10 px`), long map header without `NoWrap`, low-detail `96×96` `misc` icons | Dual-tier typography (`Songti` display + OFL `NotoSansSC-Medium` UI sans at `>= 10.0 px`), `NoWrap` concise header, `260 px` Dossier card, `128×128` gilded cloisonné icons |

### 2. Dual-Tier Typography & Internationalization (`UiLocale`)

Historical authenticity and modern cross-cultural legibility pull in opposite directions when forced into a single font face:
- **Tier 1 — Historical Songti Display (`noto_serif_sc_song.ttf`, `12.5–28 px`)**: Inspired by Northern Song Hangzhou/Bianjing woodblock prints (*雕版宋体*). Reserved strictly for chop seals (`宋 / 侠 / 舆 / 圣`), scroll headers, location titles, dish calligraphy, and cinema subtitles where hairline serifs have enough pixel height to shine.
- **Tier 2 — Modern Humanist UI Sans (`noto_sans_sc_ui.otf`, OFL-1.1 `NotoSansSC-Medium`, `9.8–12.5 px`)**: Uniform stroke weight eliminates serif dropout on tabular HP/Qi numerals, hotkey badges (`LB/RB/X/Y/B`), map circuit labels, hover exposition paragraphs, and Latin/English strings.
- **Live Tri-State Internationalization (`[F11]` / Art-Scroll Header Toggle)**:
  - `UiLocale::Zh` (`中`): Authentic classical Song Chinese immersion.
  - `UiLocale::Bilingual` (`中/EN`): Classical Chinese headings paired with concise English glosses (`味圣行纪 · Culinary Legend`).
  - `UiLocale::En` (`EN`): Full English UI labels and philosophical/culinary explanations while preserving Romanized/Song proper names.

---

## Part II — The Culinary Master Biopic Chronicle (`《味圣行纪 · 庖丁化境》`)

### 1. Core Dramatic Premise & Global Cinema Synthesis

Instead of treating crafting, exploration, stealth, romance, and faction intrigue as disconnected checklists, M41 weaves them into a **living biopic chronicle** of a fanatical culinary seeker born in humble **杏花灶村 (Apricot-Hearth Village)**. Endowed with innate sensory memory, relentless discipline, and a brush of *天启灶火 (Divine Guidance)*, the protagonist rejects petty village envy and court vanity — yet embraces **every worldly discipline (martial arts, *Qinggong*, stealth burglary, finance, rhetoric, physics, brigade leadership)** purely as *instrumental means* to chase supreme atomic ingredients, ancient cookers, and unrepeatable human dishes.

| Cinema / Literary Inspiration | Distilled Structural Motif in M41 |
|---|---|
| *The Taste of Things* (`法式火锅 / 味觉之爱`) | Cooking as intimate love language, slow *Durée* simmer devotion, culinary marriage & quiet grief |
| *中华小当家* (`Cooking Master Boy`) | Luminous sensory epiphany, legendary hidden cookware quests, regional terroir showdowns |
| *食神* (`The God of Cookery`) | Audacious genius fall-and-redemption, stripping gilded arrogance back to a single honest charcoal bowl (*黯然销魂饭*) |
| *The Bear* (`熊家餐馆`) | High-pressure kitchen brigade discipline (*唯诺灶台*), obsessive knife precision, trauma-to-craft alchemy |
| *Flux Gourmet* (`饮食无政府主义`) | Avant-garde sonic/aesthetic culinary decadence & rival sensory cult satire |
| *The Menu* (`菜单`) | Razor critique of hollow aristocratic degustation detached from hunger, memory, and love |
| *The Cook, the Thief, His Wife & Her Lover* | Operatic Baroque banquet excess, tyrannical Viceroy greed, nocturnal kitchen sanctuary |
| *Chef* (`落魄大厨`) | Joyful street-cart camaraderie, road-trip cooking with loyal friends, reclaiming creative freedom |

### 2. The Seven Biopic Acts (`BiopicActId`)

1. **第一幕 · 村灶启明 (`Apricot Hearth Awakening`)** — Born in *杏花灶村*; divine palate awakening over humble clay hearth; breaking free from petty village feuds and tavern flattery.
2. **第二幕 · 庖丁入世 (`The Brigade & Instrumental Craft`)** — Entering Qinghe's markets & *清河酒楼*; building a disciplined brigade and sharpening all **10 Instrumental Means** (`武道刀工 / 交际辞令 / 商道议价 / 行货筹措 / 臂力颠勺 / 轻身捷步 / 格物明智 / 火候天识 / 银钱资本 / 灶台门徒`).
3. **第三幕 · 八极寻珍 (`The Eight Extreme Frontiers`)** — Fanatical expeditions across **8 extreme ecological biomes** to harvest **16 rare atomic ingredients** and learn **8 hermit anecdote cooking tricks**:
   - **大漠 (Desert)** · **荒原 (Wasteland)** · **冰川 (Glacier)** · **沼泽 (Swamp)** · **热带密林 (Tropic Rainforest)** · **火山 (Volcano)** · **深海 (Deep Ocean)** · **幽谷绝峰 (Secluded Hermit Peaks)**.
4. **第四幕 · 窃鼎闯府 (`Maniac Vault & Viceroy Mansion Heists`)** — Nocturnal *Qinggong* rooftop & lattice-window break-ins into **4 High-Security Vaults & Viceroy Mansions** (Salt-Viceroy Ice Vault, Grand Chancellor Sealed Cellar, Windcliff Iron-Marshal Armory-Pantry, Taihu Admiral Jade Ice-Pavilion) solely to liberate hoarded ancient cookware & century-aged ingredients.
5. **第五幕 · 情火恩仇 (`Love, Marriage, Envy & The Power Web`)** — Deep friendship, culinary romance & marriage, loyal apprentices, and a tightening **Power Web** of court patronage, avant-garde rivals, and burning *Invidia* (Envy) from the humiliated Salt Viceroy & Imperial Kitchen Chief.
6. **第六幕 · 暗宴试炼 (`The Decadent Banquet Trial`)** — A lethal aristocratic degustation ambush pitting ostentatious palace spectacle against a single memory-saturated charcoal hearth dish that shatters hypocrisy.
7. **第七幕 · 庖丁化境 (`Saint-Like Creative Evolution & Infinite Legacy`)** — Transcending fame, power, and envy; founding an open culinary lineage where matter, memory, duration, and joyful *Conatus* generate infinite unrepeatable dishes.

---

## Part III — Formal Bergson × Spinoza Atomic Spatiotemporal Ontology

### 1. The Spinoza Paradigm (*Ethics* — Monistic Immanence)

- **One Substance (`Deus sive Natura`)**: Terrain geology, weather, soil chemistry, 100K NPCs, silver trade, martial *Qinggong*, and culinary flavor are NOT separate silos — they are causally connected **Modes** of one deterministic `SimWorld` substance.
- **Conatus (`ConatusProfile`)**: Every actor, ingredient lineage, and culinary workshop strives to persevere in its being and expand its `power_of_acting_bps` (`0..10_000`).
- **Five Primary Affects (`SpinozaAffect`)** propagating across the 10-node Power Web:
  - `Laetitia` (**欢悦 / Joy**): Increase in power of acting (breakthrough dish, beloved's smile, brigade harmony).
  - `Tristitia` (**哀抑 / Sadness**): Diminution of power (ruined broth, betrayal, separation).
  - `Cupiditas` (**痴欲 / Obsessive Conatus**): Raw fanatic desire driving extreme glacier climbs and manic Viceroy vault raids!
  - `Invidia` (**嫉火 / Envy**): Sadness at another's flourishing — fuels the Salt Viceroy & Court Chief's retaliatory plots.
  - `AmorIntellectualis` (**理智之爱 / Intellectual Love of Nature**): Third kind of knowledge (*scientia intuitiva*) — seeing the full causal unity from mountain snowmelt to salt crystal to human joy.

### 2. The Bergsonian Triad (*Time & Free Will*, *Matter & Memory*, *Creative Evolution*)

- **Spatialized Matter (`MatterAtom`)**: Every atomic ingredient encodes concrete spatiotemporal provenance `(frontier, elevation_m, temperature_c10, humidity_bps, shichen_harvested, mineral_hash)` anchored directly in M40's real-world survey geology & agro-terroir.
- **Inverted Memory Cone (`BergsonMemoryCone`)**: Following *Matter and Memory* (`S–AB`), every lived milestone — childhood woodsmoke, a frostbitten glacier harvest, a Viceroy rooftop escape, a wedding bowl, a rival's betrayal — is stored as an immutable **`MemoryImprint`** layer. At the moment of cooking, the entire cone contracts into the razor point `S` (the palate's immediate perception-action), infusing the dish with biographical weight.
- **Qualitative Duration (`Durée`)**: Unlike homogeneous simulation ticks `t`, culinary *Durée* accumulates irreversible maturation (`duree_depth_bps`), so identical ingredients cooked with identical tools at two different moments in the master's life yield distinct qualitative creations.
- **Creative Evolution & Combinatorial Infinity (`Élan Vital` → `CulinaryEpiphanyHash`)**:
  - Each synthesized masterpiece hashes:
    `(Ingredient_A × Ingredient_B × LegendaryCookware × AnecdoteTrick × ThermalDurée × MemoryConeHash × DominantSpinozaAffect)`
  - With `16 × 15 / 2 = 120` extreme pairs × `8` legendary cookers × `8` hermit tricks × `12` shichen × `5` Spinoza affects × unbounded `MemoryCone` contraction histories (`2^64` unique biographical states), culinary evolution achieves **true Bergsonian open-ended novelty** inside 100% deterministic, zero-floating-point integer state!

---

## Part IV — Zero-Regression Architecture Invariants

- **Zero 100K SoA Overhead**: `CulinaryBiopicState` lives on `SimWorld` (single hero chronicle + 10-member Power Web + bounded `Vec<MemoryImprint>` & `Vec<SynthesizedEpiphany>`) — adding **0 bytes** to `AgentStore`'s `7.06 MiB` 100K SoA footprint!
- **100% Deterministic Integer State**: All affects, Conatus scores, instrumental mastery axes (`0..1000`), heist stealth/breach rolls (`RngService` `World`/`Encounter` streams), and `CulinaryEpiphanyHash` hashes feed directly into `SimWorld::state_hash()`.
