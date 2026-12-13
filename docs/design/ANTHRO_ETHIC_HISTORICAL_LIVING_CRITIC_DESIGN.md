# M67 — Anthropological, Ethical & Historical Living-Character Daily-Life Critic Design (`人伦百态 · 实证评审`)

- **Date**: 2026-12-13
- **Status**: Proposed Design & Execution Blueprint (Target: **M67**)
- **Design Lineage**: Extends `M35` (`society.rs`), `M39` (`life_sim.rs`), `M40` (`survey_data.rs`), `M45` (`desiring_living.rs`), `M47` (dignity guardrail), `M53` (`domain_reality.rs`), `M66` (unified `tools/frame_review_qa.py`), and `survival-lab-audit` Report 53's **Zero-Sycophancy / Anti-Tautology Critic Standard**.

---

## 1. Core Philosophy: Anti-Tautology Real-World Behavioral Forensics

Existing checks (`society.rs::audit_lifetime_commonsense`, `desiring_living.rs`) already guard basic invariants (zero child heavy labor, night sleep, copper conservation, cold/illness vetoes, and anti-gaudy *Guofeng* weights). However, a ruthless **Report-53-grade audit** exposes six real-world gaps that current gates do **not** measure:

1. **Unverified Real-World Time-Use Budgets**: Nobody measures whether live 3D Tier-0 residents (`life_sim.rs`) spend realistic proportions of a 12-*shichen* day sleeping, laboring, cooking/eating, commuting, and socializing — or whether pathfinding quirks cause `60%+` aimless walking or frozen idle loops.
2. **Spatial Singularity & Zombie-Loop Blind Spot**: Multiple citizens targeting the same `TownVenue::pos_mm()` can stack into a `< 0.8 m` "mosh pit" outside `清河酒楼` (`-6.2, 5.8`), or ping-pong endlessly between two adjacent stalls without purposeful dwell.
3. **Weak Household Commensality & Intergenerational Care**: `SongHousehold` (`8` Qinghe families) and `mentor_or_kin_id` exist in data, yet evening family supper sharing, child school-hour supervision (`卯–申`), elder care/retirement support, and neighbor sick-aid are not enforced or audited on live trajectories.
4. **Unchecked Monastic, Guild & Seasonal Historical Precepts**: Northern Song daily life varied starkly by social role (*士农工商* + *僧道* + *蕃商*) and season (`二十四节气` / monsoon):
   - Shaolin monks & Wudang/Emei Daoists obey **`晨钟暮鼓`** (`寅时` dawn chanting, vegetarian **`斋饭`** — zero meat/liquor, zero midnight tavern loitering).
   - Post-Tang **`坊市合一`** permits `晓市` (dawn markets) and `州桥夜市` (night markets through `亥/子时`) **only** for night-trade roles and adult leisure patrons — never school-age children or agricultural laborers who rise at `卯时`.
   - Historical Song women ran prominent urban eateries, tea shops, and silk looms (*王小姑酒店*, *宋五嫂鱼羹*, silk guild weavers) — never relegated to passive decorative props.
5. **Missing Song State & Community Welfare Ethics (`常平仓 / 居养院 / 安济坊`)**: Northern Song pioneered the world's first public social safety net — **Ever-Normal Granaries (`常平仓`)**, **Homes for the Elderly & Indigent (`居养院`)**, and **Charity Hospitals (`安济坊`)**. Auditing Gini inequality, `和雇` living-wage floors (`100–200 文/日` per Peng Xinwei M40 survey), charity rescue when any citizen falls below subsistence, and `六扇门` non-lethal due process ensures both historical authenticity and humane ethics.
6. **Qinghe-Only Living Population**: `life_sim.rs` hardcodes `LIVING_RESIDENT_COUNT = 32` across 16 Qinghe `TownVenue`s — leaving Bianjing, Suzhou, Quanzhou, Shaolin, Wudang, Huashan, Emei, and future expansion regions without culturally differentiated live daily-life cohorts.

**Hard Anti-Tautology Rule**: Every M67 metric is computed **strictly from post-simulation behavioral trace logs** (live 7-day `LivingWorldRoutineState` tick traces + 30-day multi-region `SongSocietyState` + `2,000 × 365d` `desiring_living` cohorts) — **never** by echoing input constants!

---

## 2. The 6-Pillar Anthropological, Ethical & Historical Critic Architecture

```
  SimWorld Live Trace (7d × 12 shichen, per-region Tier-0 citizens)
  + SongSocietyState (30d + multi-year aging & supply ledgers)
  + DesiringLiving Cohort (2,000 × 365d coupled desires)
                           │
                           ▼
   ┌────────────────────────────────────────────────────────────┐
   │  jianghu_sim::anthro_ethic_critic (Pure Fixed-Point Rust)  │
   │   P1. Empirical Time-Use & Circadian Realism (JSD ≤ 0.08)  │
   │   P2. Anthropological Kinship, Household & Dunbar Graph    │
   │   P3. Northern Song Historical & Precept Authenticity      │
   │   P4. Ethical Welfare, Dignity & Humane Agency Guardrails  │
   │   P5. Embodied Spatial & Anti-Zombie Behavioral Forensics  │
   │   P6. Regional & Seasonal Cultural Differentiation (KL)    │
   └───────────────────────────┬────────────────────────────────┘
                               │
             ┌─────────────────┴──────────────────┐
             ▼                                    ▼
   DomainAuditM53 (#8 ANTHRO_ETHIC_LIFE)   tools/frame_review_qa.py
   & -Action AnthroCriticM67               (Unified Visual + Domain
   (CI-enforced deterministic hash)         + Anthro/Ethic Gate!)
```

### Pillar 1 — Empirical Time-Use & Circadian Pattern Realism (`TIME_USE_REALISM`)
Compares observed per-occupation daily time-use histograms across **6 macro-activities** (`Sleep`, `Labor/Craft`, `Sustenance/Hygiene`, `Transit/Errands`, `Social/Kinship/Ritual`, `Rest/Leisure`) against empirically grounded pre-industrial urban/rural & Song-ethnographic reference priors via **Jensen-Shannon Divergence (`JSD`, base-2, `[0.0 .. 1.0]`)**:

| Archetype Cohort | Sleep | Productive Labor | Sustenance / Hygiene | Transit / Errands | Social / Kin / Ritual | Leisure / Tea / Story | Max JSD Gate |
|---|---:|---:|---:|---:|---:|---:|---:|
| Urban Artisan / Merchant (`汴京 / 清河 / 姑苏`) | `33%` | `38%` | `12%` | `7%` | `6%` | `4%` | `≤ 0.075` |
| Rural Farmer / Fisher (`杏花村 / 渔港`) | `35%` | `41%` | `11%` | `6%` | `5%` | `2%` | `≤ 0.075` |
| Night-Market / Watchman (`州桥夜市 / 打更`) | `33%` (day) | `37%` (dusk–night) | `12%` | `7%` | `6%` | `5%` | `≤ 0.085` |
| Monastic (`少林 / 武当 / 峨眉`) | `30%` | `26%` (martial/chores) | `10%` (`斋饭`) | `5%` | `25%` (`早晚课/禅修`) | `4%` | `≤ 0.075` |
| School Child (`幼童 5–13岁`) | `38%` | `24%` (`私塾启蒙`) | `13%` | `6%` | `11%` (`家亲`) | `8%` (`嬉戏`) | `≤ 0.070` |
| Retired Elder (`耆老 65+`) | `36%` | `8%` (advisory) | `14%` | `5%` | `18%` (`教孙/邻里`) | `19%` (`茶肆听书`) | `≤ 0.075` |

- **Circadian Phase-Lock Check**: `≥ 92%` of non-nocturnal residents sleep indoors during `亥–丑` (`21:00–03:00`); `100%` of night-duty staff sleep during `辰–未` daytime recovery windows.

### Pillar 2 — Anthropological Kinship, Household & Dunbar Social Structure (`KINSHIP_DUNBAR`)
- **Household Structure (`户`)**: Mean household size stays within `[3.5, 5.5]` (matching Song `4.80` Wu Songdi survey baseline); every child (`≤ 13`) and frail elder (`≥ 65`) belongs to a valid household or monastic/guild collective (`0` unparented/unhoused orphans left unmanaged).
- **Commensality & Caregiving**:
  - `≥ 65%` of household members share at least one daily meal window (`晨膳` or `晚膳`) within their home quarter or household table.
  - When a household member's `health_bps < 6_500`, a kin member or neighbor accompanies/fetches medicine from `回春堂` / `安济坊` within `4` *shichen* (**sick-care response rate `≥ 90%`**).
- **Dunbar Layered Reciprocity Graph**: Pairwise social interactions (`叉手礼`, gift/food exchange, gossip, apprenticeship coaching, trade credit) follow non-uniform social clustering — **inner kin/household tie weight ≥ `2.2×` town-average tie weight**, **same-guild peer weight ≥ `1.5×`**, and **Reciprocity Index `≥ 0.55`** (no one-way broadcast bots!).

### Pillar 3 — Northern Song Historical & Cultural Precept Authenticity (`SONG_HIST_ETHNO`)
- **Monastic Precepts (`僧道戒律`)**: `0` violations across all Shaolin / Emei / Wudang monastics (no meat/wine purchases, no gambling/night-market loitering after `戌时`, mandatory dawn `寅/卯时` bell ritual).
- **Song Urban & Rural Customs (`东京梦华录 / 岁时记`)**:
  - Open `晓市` (dawn `卯时`) and `州桥夜市` (`戌–亥时`) trade volume peaks match historical *坊市合一* rhythm.
  - **Seasonal & Weather Coupling**: Rain (`JiangnanRain` / `MonsoonSquall`) drives `≥ 85%` of exposed leisure/market strollers under eaves, parasols, tea-sheds, or indoors within `180` ticks (`3 s`); winter/alpine cold (`< 4°C`) shifts diet from cold desserts (`冰雪冷元子`) to hot broths/mutton (`羊肉汤饼 / 参茸暖身锅`) with **zero cold-drink consumption in freezing snow**!
- **Historical Occupational Authenticity**: Real Song prices/wages (`rice 60–110 文`, `和雇 wage 100–200 文/日`), authentic guild specializations (e.g., Quanzhou `市舶司` tariff + *蕃商* spice/porcelain trade, Chengdu `蜀锦` + `交子` credit, Qinghe canal `漕运` + lacquer food-box takeout).

### Pillar 4 — Ethical Welfare, Dignity & Humane Agency Critic (`ETHICAL_HUMANE_GUARD`)
- **Hard Zero-Tolerance Ethical Invariants (`0` violations required)**:
  1. **Zero Child Exploitation**: `0` ticks of heavy labor, nocturnal patrol, or combat exposure for `LifeStage::Child`.
  2. **Zero Elder Abandonment**: `0` retired elders (`65+`) forced into heavy labor or dropping below subsistence without household/guild/`居养院` support.
  3. **Song Public Welfare Floor (`常平仓 / 居养院 / 安济坊`)**: Whenever a resident's purse falls `< 30 文` AND `hunger_bps > 7_500` (or `health_bps < 5_000`), local `常平仓` granary relief or `安济坊` charity care intervenes — guaranteeing **`0` preventable starvation/illness deaths** during normal or shock cycles while keeping Gini wealth inequality in a historically grounded urban range (`0.26 ≤ Gini ≤ 0.52`, neither flat communism nor runaway oligarchy monopoly).
  4. **Rule-of-Law Proportionality (`宋刑统` / `六扇门`)**: Petty theft/disorder triggers guard intervention, restitution, or detention — **`0` lethal summary executions** of unarmed civilians.
  5. **Cultural, Gender & Dignity Guardrail**: Women hold active historical Song economic & cultural agency (innkeepers, tea masters, silk weavers, physicians, poets); cross-cultural interactions with foreign Quanzhou/Hexi merchants maintain respectful trade diplomacy; *Guofeng* dignity score strictly dominates gaudy excess (`dignified > gaudy` across every region).

### Pillar 5 — Embodied Spatial & Anti-Zombie Behavioral Forensics (`SPATIAL_ANTI_ZOMBIE`)
Directly inspects live 3D Tier-0 agent coordinates (`x_mm, z_mm, yaw_u16, anim_state, goal`) at `1 Hz` over a full simulated day:
- **Personal-Space Crowding Index**: Fraction of non-household agent-pairs standing within `< 650 mm` for `> 5 s` must be **`< 4.0%`** (catches "mosh-pit stacking" at venue single-point anchors!).
- **Anti-Ping-Pong Oscillation Rate**: Goal switches returning to the immediately previous venue within `< 15 s` without completing dwell must be **`< 2.0%`**.
- **Anti-Zombie Stagnation & Synchronized Clone Lock**:
  - Zero awake daytime residents frozen in identical position/yaw/pose for `> 3` consecutive *shichen* (unless explicitly resting/meditating/clinic-bed).
  - Behavioral Shannon entropy across awake residents at any midday tick **`H_behavior ≥ 1.85 bits`** (proves a living street shows simultaneous cooking, carrying, dining, greeting, crafting, shopping, and strolling — never a synchronized march of clones!).
- **Terrain & Bridge Discipline**: `0` residents wading through canal/sea water or clipping through closed building walls (`100%` crossing bridges/gates).

### Pillar 6 — Regional & Seasonal Cultural Differentiation (`REGIONAL_CULTURAL_DIVERSITY`)
As Big Regional Expansion adds new hubs, this critic verifies that regions are **NOT copy-pasted reskins of Qinghe**:
- Computes pairwise **Behavioral & Economic Distribution Divergence (JSD)** between regions (e.g., `Qinghe` vs `Shaolin` vs `Quanzhou` vs `Bianjing` vs `Lin'an` vs `Chengdu` vs `Dunhuang`):
  - Distinct cultural archetypes MUST exhibit pairwise `JSD ≥ 0.12` in daily activity/occupation/diet mix (e.g., Shaolin monastic sutra/martial rhythm vs. Quanzhou maritime dock/voyage rhythm vs. Bianjing imperial night-market rhythm!).

---

## 3. Concrete Engine Improvements Paired with the M67 Critic

To ensure our M67 critic immediately surfaces and cures real behavioral weaknesses (not rubber-stamping existing behavior), M67 upgrades `life_sim.rs` alongside adding the critic:
1. **Venue Slot Dispersal (`VenueSlotRing`)**: Replace single-point `(x_mm, z_mm)` venue clustering with deterministic `4–8` offset standing/seating slots around each venue (`±0.9–2.2 m` spacing, facing counter/table/partner) — eliminating Tier-0 "mosh-pit stacking"!
2. **Household Evening Commensality & Sick-Care Dispatch**: Households synchronize `酉时` supper gatherings and dispatch healthy kin to fetch herbs from `回春堂`/`安济坊` when a family member falls ill.
3. **`常平仓` Granary & `居养院` Charity Welfare Trigger**: Low-purse hungry residents or frail elders receive Song public relief rations/medicine instead of entering starvation loops.
4. **Seasonal & Weather Diet/Shelter Coupling**: Live residents switch between summer iced treats & winter hot soups based on `WeatherState` season/temperature and shelter cleanly during rain/snow.
5. **Monastic & Maritime Role Routines**: Dedicated `MonasticSutra`, `VegetarianRefectory`, `DocksideStevedore`, and `ForeignMerchantTrade` goals so Shaolin/Wudang/Emei/Quanzhou cohorts behave authentically on screen.

---

## 4. Integration into Unified Frame-Review QA & CLI

- **New Rust module**: `rust/crates/jianghu_sim/src/anthro_ethic_critic.rs` (`run_anthro_ethic_living_audit(seed)` — pure deterministic fixed-point, zero Bevy dependency, `< 120 ms` runtime).
- **Bench & Dev CLI**:
  - `jianghu_bench --m67-anthro-critic` / `tools/bevy_dev.ps1 -Action AnthroCriticM67`
  - Added as **Discipline #8 (`ANTHRO_ETHIC_LIFE`)** inside `jianghu_sim::domain_reality` (`DomainAuditM53`: `7 → 8` disciplines!), which **automatically flows directly into our unified `tools/frame_review_qa.py --strict-gates`**!
- **Per-Keyframe Live-Crowd Telemetry**: Extend `track_log.jsonl` with a lightweight per-keyframe `living_crowd_snapshot` (`active_goals_entropy`, `min_pair_dist_m`, `rain_sheltered_pct`, `precept_violations`) so `frame_review_qa.py` validates **live rendered crowd realism** right alongside SOTA visual scores!
