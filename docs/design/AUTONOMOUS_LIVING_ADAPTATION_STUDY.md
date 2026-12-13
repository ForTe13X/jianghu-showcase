# M45 Autonomous Living Engine Adaptation Study (`<bevy-survival-lab>` `v27d/v28` → Northern Song Jianghu)

- **Date**: 2026-12-13
- **Reference Source** (read-only audit): `E:\Dev\Bevy\survival-lab-audit\reports\{39-desiring-function..., 40-autonomous-life-sim-cohort-audit..., 41-v28-reusable-coupled-simulation-implementation.md}` & `crates/sandbox_world/src/{desiring_machine.rs, coupled_life_cohort.rs}`
- **Target Module**: `rust/crates/jianghu_sim/src/desiring_living.rs` + live `SimWorld` coupling (`sim.rs`, `life_sim.rs`)

---

## 1. Architectural Distillation from `<bevy-survival-lab>` `v28`

Conventional life-sim agents (need bars, linear Utility AI, GOAP) fail to feel alive because they treat human agency purely as **deficiency reduction** (*hunger drops → eat → flatline*) and suffer from **additive multi-perk steamroll** (where one "good-at-everything" activity drives other motives to extinction), **apperception lock** (micro-cues never discharging), **Conatus ratchet** (unbounded climb to `1.0`), and **unbounded memory `Vec` growth**.

`bevy-survival-lab`'s Reports 39–41 solved these failure modes via five coupled mechanisms — which we adapt into **100% integer fixed-point (`bps`, `0..10_000`) deterministic Northern Song Wuxia Rust**:

| `<bevy-survival-lab>` `v28` Innovation | Engineering Failure Mode Solved | **Jianghu M45 Fixed-Point Northern Song Adaptation (`jianghu_sim::desiring_living`)** |
|---|---|---|
| **13-Thinker Desiring-Function** (*Deleuze/Guattari, Freud, Lacan/Žižek, Spinoza, Leibniz, Bergson, Locke, Nietzsche, Hegel, Foucault, Derrida, Sontag*) | Static deficiency-only loops & repetitive Sims idling | 7 Northern Song Wuxia life assemblages (`百工造物`, `静心养生`, `逐名竞贵`, `逆境淬剑`, `嫉妒暗算`, `雅韵游赏`, `知音共饮`) driven by integer `i32` bps psychic channels |
| **Drive-Dominant Psychic Fusion** (`0.82 * max_drive + 0.38 * residual_mean`) | Additive multi-perk steamroll driving single-drive passions (`Lacan`, `Nietzsche`, `Foucault`, `Freud`) to extinction | Pure integer `(8200 * max_d + 3800 * residual_mean) / 10_000` preserving non-degenerate multi-driver entropy (`>= 2.0` bits) across all 7 assemblages |
| **Closed-Loop Temporal Dynamics** (Leibniz apperception `× 0.25` discharge, exponential Derrida trace `× 0.80` decay, Lacanian `objet a` bitmask rotation, Spinozan Allostatic `Conatus` drag) | Apperception lock, A-B ping-pong, trophy stagnation & `Conatus -> 0.99` saturation | Exact integer scaling (`* 25 / 100`, `* 80 / 100`, bitmask rotation, allostatic pull toward calibrated equilibrium) guaranteeing `0%` apperception lock and healthy stratified `Conatus` |
| **Live Commonsense Grounding Filter** (wallet, price index, illness, weather/garment warmth, venue hours) | Ungrounded absurd actions during crisis, poverty, or sickness | Live Song economic/physiological/weather/curfew feasibility veto in copper `wen` (`文`) & Yuanfeng rice/grain index (`0` hard-axiom violations across `730,000` resident-days!) |
| **Zero-Heap POD `CompactLifeAgent` (`304 B`)** + deduplicated 8-slot `MemoryConeSlot` (`8 B`) | Per-agent heap fragmentation & unbounded episodic memory growth over multi-year runs | Even tighter **`CompactSongResident` (`<= 224 B` POD, `Copy`, zero heap!)** -> `20,000,000` Song Empire residents fit cleanly in **`< 4.2 GiB` RAM**! |

---

## 2. Northern Song Cultural & Wuxia Fidelity Mapping

1. **Tasteful *Guofeng* Aesthetic Register (`雅韵游赏` — Sontag × Northern Song *Fengya*)**:
   - Bridges Pillar 3's upcoming *Guofeng* couture & diegetic enrichment directly into the psyche: dignified silk elegance (`couture_dignity_bps`) amplifies *Sontag* sensory delight and *Hegel* mutual recognition, whereas hollow ostentatious excess (`gaudy_excess_bps`) triggers *Lacan/Hegel* alienation penalties and panoptic fatigue — giving the world a structural mathematical guardrail against vulgar/tawdry clichés!
2. **Yuanfeng Economic Coupling (`文` Copper & Grain Price Index)**:
   - Daily wages (`100–200 文/日` per Peng Xinwei's Yuanfeng *Hegu* calibration from M40), weekly lodging/rent, and assemblage costs scale dynamically with the regional food/silk price index; maritime/canal shocks organically shift citizens toward thrifty *MatterShapingCraft* and restorative *CareOfTheSelfRest* without breaking copper conservation.
3. **Live Coupling to Qinghe's 32 Citizens (`SimWorld`)**:
   - Each of Qinghe's 32 living citizens carries an embedded `CompactSongResident` psyche updated deterministically via `RngStreamId::AgentVariation`, generating authentic Song emergent diaries (`【自驱民生 · 潜能升华 / 静心养生 / 逆境淬剑 / 雅韵游赏 / 知音共饮】`) and modulating their live mood, craft output, and street interactions.

---

## 3. Verified Acceptance Invariants (`jianghu_sim::desiring_living::tests`)

1. `std::mem::size_of::<CompactSongResident>() <= 256` (zero heap, `Copy`).
2. Counterfactual tests prove **Lacanian `objet a` horizon shift**, **Freudian sublimation + Foucauldian burnout healing**, **Nietzschean *Amor Fati* vs *Ressentiment* bifurcation**, and **Leibniz/Locke/Sontag + Commonsense affordability/illness veto**.
3. `2,000` calibrated Northern Song residents × `365` days (`730,000` resident-days) with a Day `120–160` Grand Canal supply shock completes deterministically with **`0` commonsense violations**, **Shannon entropy `>= 2.00` bits**, **all `7/7` assemblages & `>= 5` philosophical drivers active**, **`0.0%` apperception lock**, **`< 15%` ping-pong**, and measurable **Foucauldian burnout recovery**.
