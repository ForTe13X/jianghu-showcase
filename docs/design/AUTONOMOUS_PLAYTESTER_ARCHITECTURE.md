# M50 Autonomous Long-Horizon Gameplay Testing & Defect-Hunter Architecture

- **Milestone**: M50 (Stride 1 of M50–M52 Campaign)
- **Implementation**: [playtester.rs](../../rust/crates/jianghu_sim/src/playtester.rs) · CLI `.\tools\bevy_dev.ps1 -Action PlaytestM50` (`jianghu_bench --m50-playtest`) · Live Bevy Client Visual Patrol (`M51`: `--m51-visual-patrol`)

---

## 1. Why Scripted Showcases Are Not Enough

Scripted camera/input showcases (`ShowcaseDirector`) verify golden happy paths, but real players explore chaotically over tens of minutes and hundreds of in-game days: climbing stairs while mounted, cancelling living activities mid-animation with a Qinggong dash, spamming Menpai switches during charge-release combos, saving/reloading mid-raid, traveling across all 9 regions while background supply chains and 32 autonomous citizens run continuously, and pushing memory pools over 10+ minutes of uninterrupted 60 Hz ticks.

To expose defects across **almost every aspect of the game**, M50 + M51 establish a **Two-Tier Autonomous Gameplay Testing Architecture**:

```
┌─────────────────────────────────────────────────────────────────────────────┐
│ TIER 1 (M50 — High-Speed Deterministic Headless Soak & Fuzz Engine)         │
│   5 Autonomous Player Personas × 18,000–36,000 ticks (90,000+ real ticks!)  │
│   Pure `PlayerIntent` controller interface (ZERO internal state cheats!)    │
│   ↓                                                                         │
│   12 Continuous Tick-by-Tick Defect Oracles + Save/Load Roundtrip Verifier  │
│   ↓                                                                         │
│   Minimized Deterministic Repro Capsule (`seed`, `tick`, last 64 intents)   │
└─────────────────────────────────────────────────────────────────────────────┘
                                      │
                                      ▼
┌─────────────────────────────────────────────────────────────────────────────┐
│ TIER 2 (M51 — Live GPU-Rendered Autonomous Visual Patrol in Bevy Client)    │
│   Same Autonomous Playtester Personas driving the real 3D Bevy Client       │
│   ↓                                                                         │
│   `track_qa.rs` (foot grounding, OOB, stall) + `frame_review_qa.py` CV      │
│   (black/washed frames, gray texture pop-in, flat-tile%, HUD overlap)       │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## 2. Six Defect Surfaces Covered

| Defect Surface | How Autonomous Personas Stress It | Active Oracle(s) |
|---|---|---|
| **1. Spatial / Physics / Multi-Storey Geometry** | Multi-region roaming across all 9 Song regions, Qinggong jumps, doorways, bridges, 1F↔2F↔3F stairs, warhorse mount/dismount, tomb entry | `PlayerOutOfBounds`, `NavigationStall`, `MountedIndoorOrTombLeak`, `FloorElevationMismatch` |
| **2. Combat, Offering Deck & State Machines** | Rapid Soul Sacrifice page/slot combos, charge-release, delay-cancel, all 10 Menpai arts, sect/weapon/meridian/suit swaps, dash/guard cancellation | `VitalInvariantBreach`, `ActionSoftLock` |
| **3. Economy, Crafting, Ontology & Save/Load** | Foraging, 36-dish Song gastronomy, ore forging, jade fusion, stash equip/salvage, market arbitrage, 7-Act biopic, mid-session JSON `SaveSnapshot` round-trips | `OntologyBullwhipOrNegativeStock`, `SaveLoadRoundtripDrift`, `CopperOrInventoryCorruption` |
| **4. Autonomous Living & Narrative Depth** | 32 live `desiring_residents` + `life_sim` + `society` + `biopic` stepped continuously under chaotic player interference | `AutonomousLivingCommonsenseBreach` |
| **5. Long-Horizon Memory & Queue Stability** | Uninterrupted 36,000-tick endurance soak monitoring all transient queues (`vfx_queue`, `audio_queue`, `decals`, `debris`, `projectiles`, `skill_fields`, `substance_pools`, `damage_popups`, `log`, `in_transit`) | `UnboundedQueueLeak` |
| **6. Determinism & Rendered Visual QA** | Dual-run BLAKE3 `StateHash` verification on every persona + M51 live GPU-rendered frame inspection & zero-pop-in readiness gate | `NonDeterminism` + M51 Visual Patrol CV |

---

## 3. Five Autonomous Player Personas (`jianghu_sim::playtester`)

1. **`ExplorerParkourist` (`轻功游侠`)**: Roams all 9 Song regions via real `travel_region`, leaps with `jump_pressed`, mounts/dismounts warhorses, scouts (`scout_pressed`), opens nearby chests/clues (`interact_pressed`), and tests boundary/elevation stability.
2. **`CombatMenpaiFuzzer` (`百战狂侠`)**: Fuzzes Soul Sacrifice offering combos (`select_page_and_slot`, `page_delta`), charge-release, guard/dash cancels, all 10 Menpai skills, sect/weapon/meridian/suit cycling, ultimates, and `reset_raids`.
3. **`ArtisanGastronomeBiopic` (`百工味圣`)**: Exercises cooking (`cook_recipe`, `cook_song_dish`), forging (`reforge_slot`, `ore_forge_slot`), jade fusion (`fuse_jades`), stash equip/salvage, lodging (`rest_at_inn`), 7-Act Biopic chapters (`biopic_action`), and mid-session JSON save/load roundtrips.
4. **`SocialOutlawChaosMonkey` (`市井顽徒`)**: Fires all 13 living-world activities (`trigger_activity 1..=13`), cycles uniforms, provokes Six-Doors wanted escalation, and tests mid-activity dash/combat interrupts.
5. **`LongHorizonSoakBot` (`百年行者`)**: 36,000-tick (10-minute real-time) mixed-workload endurance soak hunting slow queue leaks, memory growth, overflow, and soft-locks.

---

## 4. Minimized Deterministic Repro Capsules

Whenever any oracle triggers, `PlaytestRunner` captures a `DefectReproCapsule` containing:
- `persona`, `seed`, `tick`, `oracle`, `region_zh`, `pos_mm`, `elevation_mm`, `floor_level`, `detail`
- `recent_intents`: ring-buffer snapshot of the exact preceding `64` quantized `PlayerIntent` frames so any discovered defect can be reproduced deterministically in milliseconds and locked down as a permanent regression test.
