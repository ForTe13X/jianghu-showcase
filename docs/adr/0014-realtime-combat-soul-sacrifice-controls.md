# ADR-0014: Real-Time Seamless Indoor/Outdoor Action Combat & Soul Sacrifice Offering Deck

- **Status**: Accepted (Supersedes ADR-0005 for the Bevy runtime track)
- **Date**: 2026-12-11
- **Context**: Rather than deterministic auto-battle replay on a locked topological screen, the Bevy track adopts **direct real-time action combat** that flows seamlessly **both outdoors and indoors** (GTA-style: no battle scene transition, smashing doors or fighting straight from a market street across doorways into a furnished *Jiulou* winehouse hall and upper storeys while damaging surrounding objects). Combat controls must stay ergonomic on a dual-stick gamepad (and map cleanly to keyboard + mouse) while still giving rapid access to Jianghu's rich 20+ martial arts roster without pausing into clumsy radial menus.
- **Decision**:
  1. **Dual-Stick Movement & Aim Focus**:
     - Left stick (`WASD`) controls free 360° planar movement grounded continuously on terrain/floor elevation (`mm` fixed-point simulation coordinates).
     - Right stick (or mouse cursor world-plane projection, with soft directional assist onto enemies inside a narrow aim cone) drives the live **Joystick Focus Vector** rendered as a crisp calligraphic arc/lane telegraph on the ground.
  2. **Soul Sacrifice (PSV)-Inspired Offering Deck & Trigger Release**:
     - The player carries an **Offering Deck (招式策 / 秘籍匣)** organized into **3 Offering Pages × 3 Active Slots = 9 ready martial skills** (loaded directly from `godot/labs/combat_lab/data/skills/*.json`):
       - **Page I · 锋刃破阵 (Blade & Cleave)**: `X` `破风刀` (`pofeng_dao`, sweeping blade arc wave), `Y` `横扫千军` (`hengsao_qianjun`, 360° whirlwind cleave), `B` `柳叶飞刀` (`liuye_feidao`, directional 5-blade volley).
       - **Page II · 五行内劲 (Elemental Palms & Thunder)**: `X` `烈火拳` (`liehuo_quan`, explosive crimson meteor palm leaving scorch ember zone), `Y` `寒霜掌` (`hanshuang_zhang`, freezing jade fan cone chilling & shattering brittle objects), `B` `雷神印` (`leishen_yin`, sky-calling chain-lightning strike pillar + brief stun).
       - **Page III · 擒拿破招 (Control, Thrust & Qi Surge)**: `X` `洞门指` (`skill.dianxue.pozhao`, `dianxue_pozhao.json`, high-velocity piercing dash thrust breaking enemy posture), `Y` `抛网` (`pao_wang`, fan snare net immobilizing fleeing/flanking foes), `B` `蓄力诀` (`xuli_jue`, meditative golden-ink qi pulse expanding around the caster and empowering the next trigger release by +50% power & radius).
     - **Button Combo to Change Active Skill**:
       - Tap **`X` / `Y` / `B`** (`1`/`2`/`3` or `J`/`K`/`L`) to **arm/select** that slot immediately as the active focused technique.
       - Hold **`LB` / `RB`** (`Q` / `E`, or hold `RB` + tap `X`/`Y`/`B` mirroring Soul Sacrifice's right-shoulder deck flip) to flip seamlessly between Pages I, II, and III mid-combo without dropping movement or aim focus. Mouse wheel with `Shift` also cycles pages.
     - **Trigger Button to Charge & Release**:
       - Hold **`RT`** (Left Mouse Button) to channel Qi along the Joystick Focus Vector — dynamically widening/brightening the live ground telegraph through **Stage 0 (Quick Tap)** → **Stage 1 (蓄势 Tempered, ≥ 0.28 s, 1.35× power)** → **Stage 2 (墨鸣 Ink Overcharge, ≥ 0.65 s, 1.80× power + extended burst VFX + heavy structural damage)** — and **release `RT`** to unleash the armed skill!
       - Hold **`LT`** (Right Mouse Button) for **Qi Guard / Deflect Stance (护体卸力)** — parrying within the opening 180 ms triggers crisp hitstop and restores Qi.
       - Tap **`A`** (`Space`) for **Qinggong Dash (轻功瞬步)** along movement input, leaving translucent ink-cyan afterimages and granting short evade frames.
  3. **Seamless Indoor/Outdoor Execution & Destructible World Objects**:
     - Combatants, projectiles, shockwaves, and ray/cone sweeps share one unified continuous world space spanning streets, riverbanks, bridges, courtyard gates, doors, and interior dining halls.
     - Wall segments block movement and light projectiles (while Stage 2 overcharged heavy strikes can shatter weak timber lattice partitions and doors!). Entering an interior footprint triggers smooth roof and camera-facing cutaway wall hiding (`survival-lab-audit` cutaway idiom) with zero fade-to-black.
     - Surrounding props carry durable `PropKind`, `PropMaterial` (`Ceramic`, `LacquerWood`, `PaperScreen`, `Bamboo`, `IronBrazier`, `SilkLantern`, `TimberCrate`, `WeaponRack`, `TimberDoor`), `hp`, `max_hp`, and footprint radius:
       - Wine jars burst into amber splashes and clay shards; tea tables and benches splinter into lacquer timber planks; ink folding screens tear down with floating paper/ink decals; bamboo stalks snap leaving short cut stumps; braziers spill burning embers that damage adjacent entities; red lanterns flare sparks on shatter.
       - Property destruction and street violence emit `CrimeWitness` events inside audible/visual radius, shifting nearby civilians from `Routine` into `FleePanic` and raising **Six Doors Heat (六扇门热度)** to dispatch patrolling constables — preserving Jianghu's core consequence pillar ("群架必须可怕，作恶必承后果").
  4. **Deterministic Fixed-Tick Authority**:
     - Real-time input samples are quantized to fixed `i16` direction vectors (`-1000..=1000`) and fed as `CombatIntent` commands into the 60 Hz deterministic reducer in `jianghu_sim`. Hitboxes, knockback, damage (`Bps`), hitstop frames, poise break, and prop fracture run deterministically on integer millimeter coordinates.
- **Consequences**:
  - Satisfies responsive real-time martial feel while preserving deterministic replayability and direct reuse of `godot/labs/combat_lab/data/skills/*.json`.
  - Requires readable telegraph contrast, short punchy hitstop (3–6 ticks), strong indoor/outdoor wall cutaway hysteresis, and clear audio/HUD charge cues.
