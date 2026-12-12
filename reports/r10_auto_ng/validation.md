# R10-AUTO-NG-1 validation — first production UI-only attempt

## Verdict

`contradicted` at `8432dcc7f810424f32289caa3ba20c23e484a1bc`.

The first production New Game attempt did not reach boss completion. It had already exceeded the playable-slice 15-minute limit before its first recovery checkpoint, so later segments are diagnostic continuation rather than an attempt to flip the gate green. A blind UI-only player lost the Bamboo Road ambush, used the player-visible rally/recovery/economy path to return to Qinghe Town, equipped the obtained thunder talisman, then followed the visible two-step route to the authored boss tile. The run terminated on arrival: day 7, Ruined Temple, satiety 0. The boss action was disabled and the only CTA was the terminal/new-journey exit.

This is a product-level blocker, not a failing unit test and not proof that every seed is impossible. It proves that one honest first-run path, without seed selection or state injection, can consume the entire route budget before the player can attempt the stated goal.

## Protocol

- Started from an empty production save directory and production `main.tscn`.
- No direct state/tile/HP/inventory/result injection, private gameplay calls, executor shortcuts, seed selection, restart or seed swap.
- The player agent received only the goal and operated the visible `Jianghu (DEBUG)` window with real input.
- Ordinary defeat was retained. The agent returned, rallied, consumed items, scavenged, traded and equipped through visible UI.
- Three uncut capture segments are preserved by ignored raw locator and immutable SHA-256. Segment B is quarantined because the evaluator incorrectly told the player to choose an internal control name; the player-visible menu actually distinguishes “继续旅程（读档 · 不开战）” from “演武一场（读档 · 会掉气血）”. Segment C restated only the product goal and resumed the same save.
- The three-slot terminal save ring is preserved under ignored raw locators; `save.2` is day 3 Qinghe Town, `save.1` day 5 Bamboo Road, and `save` day 7 terminal.

The replayable locator/digest table, exact state/RNG values and action trace live in [`reports/r10_auto_ng/manifest.json`](r10_auto_ng/manifest.json). Raw media remain ignored because they contain full-desktop capture; they are local evidence, not redistributable presentation assets.

## First blocker

The product exposes the goal and route, but the attempt could not see or secure enough satiety capacity for the visible Qinghe Town → Bamboo Road → Ruined Temple journey after recovering from the first ambush. The two moves consumed 80 satiety (40 each) and ended the run at the boss tile before a boss attempt. The UI shows each step's days but not the same-source satiety cost, arrival balance or “terminal on arrival” consequence; the checkpoint also had no guaranteed satiety supply (coin 0, the only satiety item consumed, and authored food loot not guaranteed).

There is one zero-number hypothesis worth testing before any balance change: after the Bamboo defeat, recover in place and travel directly from Bamboo Road to the adjacent Ruined Temple, avoiding the return-to-town detour. This is not a proven route and must be replayed through the real UI on the preserved failing seed; source inspection cannot promote it to acceptance evidence.

The next correction must be a cross-lab natural-slice reliability capsule, not a hidden successful seed and not an isolated market polish:

1. Add a zero-RNG, Node-free `TravelQuote/TravelPlan` public contract whose path and elapsed days share the same deterministic plan as real travel; skeleton may then combine it with the survival contract to project `satiety_before/cost/after/terminal_on_arrival` without copying arithmetic into UI.
2. Reconstruct the player-visible route/resource decision surface from `WorldGrid`/travel/survival/loot contracts and the failed save ring. Show arrival consequence before committing a terminal move; warning alone is insufficient if no supply/recovery action exists.
3. Add an acceptance fixture that starts from production New Game, preserves the losing branch, and proves at least one discoverable recovery route through real UI without planner knowledge. First test the Bamboo→Temple direct-recovery hypothesis without changing numbers.
4. Prefer better route quote/onboarding and a reachable food/recovery source before changing authored costs or drop rates; if numbers must change, bind one local knob to a deterministic all-route/multi-seed policy report and preserve the failing seed as a regression.
5. Only after Autonomous Agent Completion passes should `DEMO-V1-PRESENTATION` promote the existing grid-combat work into a coherent art direction, map/HUD/battle composition, animation/feedback and licensed asset pipeline.

## Presentation finding

The continuous recording also independently fails the Demo Presentation Gate: giant monochrome text over flat grey, a debug/performance overlay, no environmental composition, character depiction, cohesive iconography, transition animation, audio feedback or polished hierarchy. Existing screenshots and synthetic visual probes remain engineering evidence, not a player demo.

Lore/narrative may later supply provenance-backed characters, places, motifs and public/player-known copy through a read-only presentation manifest. The current safe art-direction pool includes Qinghe Town, the Old Tea Shed/A He, Lin Wan's medicine hut, Duan Wu's armorer surface and Bamboo Road public facts. Existing generated concepts are `project_internal_ai_generated`, `concept`, `canon_decision=not_authorized`, `human_review=not_run`: they may guide a grey-green rain / worn paper / wet wood / iron / restrained vermilion visual language, but cannot ship as canonical backgrounds without review. Presentation must consume `immutable WorldSnapshot → player-safe View → PresentationManifest → Godot UI`; it must not become a second canonical state source or let an LLM mutate runtime/canon.

The presentation program also has reusable, reviewed-but-non-main Git material: grid-combat promotion `a1410a3` through `codex/grid-combat@35e150d`, battle-board composition/animation `0efc123` through `8a0f454`, and the art/polish sequence beginning at `e1ce2b8` through `codex/board-art-pb@04de5f1` (later `f58b474` is documentation). These are semantic donors, not merge candidates: both branches contain non-product lineage and must be ported by bounded path/symbol review with fresh mainline tests, licenses and framebuffer evidence.

## Scope and provenance

- Product source/tree: `8432dcc7f810424f32289caa3ba20c23e484a1bc` / `4e740af12e711c28150b3a0839a7c60d365d4228`.
- Godot `4.6.2.stable`; ffmpeg `8.1.2`; capture 1536×864 @ 30 fps; product viewport 640×360.
- Runtime only reused repository Godot/product content. No external code, art, audio, Lore data, ID/tag/schema or README demo change.
- Prior user saves were moved to the recoverable archive `saves.pre_r10_auto_ng.20260812_174958`; this attempt’s saves remain in the production save directory and ignored raw evidence.

## Handoff

R10-AUTO-NG-1 is complete as a contradicted evidence capsule. Do not rerun the seed to manufacture green evidence. Open a new natural-slice reliability capsule, preserve seed `1786528854170` as a regression, and keep the presentation program dependent on a passing autonomous route.
