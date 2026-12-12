# ADR-0027: Scene-owned controller input for C02 group training

Status: Accepted, 2026-10-10. Scope: the realtime-first launcher and detached C02 training presentation. [ADR-0020](0020-realtime-default-and-legacy-boundary.md) keeps realtime combat the default; [ADR-0026](0026-optional-group-training-route.md) keeps C02 an optional, reward-free training route.

## Decision

The launcher registers Joypad A as `ui_accept` and B as `ui_cancel` only while its scene is mounted, removing only the events it added on exit. The RT battle session exposes `gamepad_input_enabled` for its existing controller action map and UI focus behavior. The C02 wrapper enables this generic flag. Causeway's older `causeway_gamepad_input_preview` continues to enable its own scene-specific Help wording and presentation; C02 does not inherit that wording. When a focused compact Orders command opens the Party Orders panel, focus moves to the companion selector so D-pad and A can complete an order.

This supersedes the implicit Causeway-only controller gate for the optional group scene. Consumers are the launcher, the C02 wrapper and the shared battle session presentation. Controller events still enter the same command path as keyboard events. The reducer remains the sole battle-state writer; no input mapping changes save, RNG, world settlement or rewards.

## Checks and limits

The [C02 controller report](../../godot/reports/next_stage/c02_controller_route_20261010/README.md) records the scene test, launcher smoke, synthetic Joypad walkthrough, screenshots and narrated video. Physical-controller feel, analog movement and human readability remain unverified. B01 production world entry still waits for its approved geometry and setup.
