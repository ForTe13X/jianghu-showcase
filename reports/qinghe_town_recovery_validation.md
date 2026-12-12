# Qinghe Town Recovery Validation

## Scope and authority

- Baseline under test: `250f1a61901555fbf192f8f2ac46a33e74a874a8`, tree
  `6445cbbcf4d79a3b09950749bcf1d23d823fa4b5`.
- This capsule adds only a Town projection surface and Main wiring for an explicit existing medicine
  consume intent. It adds no save field, ID, Lore fact, item rule, reducer, RNG stream or battle behavior.
- Protected pre-existing residues remain outside scope and are not staged or removed.

## Behavior receipt

- Low HP + valid `consumables` DTO: a waypoint points the player to 林晚; only after ordinary movement and
  explicit talk at the Lin Wan projection does a compact above-fold panel show deterministic item order,
  count, heal and waste text. The first usable item is focusable but is not auto-consumed.
- Button activation emits only `consume_requested(item_id)`. Main applies existing `consume_deltas` through
  `Reducer.apply`, persists, and refreshes the same Town instance/coordinate. Cold Continue resets transient
  Town position to spawn while preserving HP and inventory consequences.
- Full HP, terminal, empty/no-medicine, malformed, duplicate-id and unusable entries fail closed or hide
  honestly; rapid duplicate activation is guarded to one deferred intent.

## Verification

- Focused Town: `10/10`, `111` assertions, exit 0. Geometry covers injured/not-near, near Lin Wan with two
  valid medicines, full HP, terminal, menu overlap and native 640x360 containment; active A-He/market/rival
  notices outrank the healer waypoint; rapid duplicate activation and duplicate DTO IDs are fail-closed.
- Focused Main: `151/151`, `1072` assertions, exit 0. Log: `%USERPROFILE%\AppData\Local\Temp\qinghe_recovery_main_focused2.log`.
- Full GUT: `79` scripts, `2625/2625` tests, `31448` assertions, exit 0, 115.202s. Log:
  `%USERPROFILE%\AppData\Local\Temp\qinghe_town_recovery_full_gut_final2.log`.
- Changed-file gates: `check_gd` 5/0, `check_rng` 0, `check_lab_boundary` 0; Godot import exit 0;
  `check_status_freshness.py --threshold 0` 6 labs/0 stale; `git diff --check` green.
- `check_docs` is red only on the coordinator-owned README aggregate count (README says 121 reports,
  measured 122 after this new report); README was not edited. The full log contains only expected negative
  test errors and no signal 11, FATAL, out-of-bounds, parse error or unexpected script failure.
- Native real-input route and Human Acceptance remain NOT_RUN; this is engineering evidence only.
