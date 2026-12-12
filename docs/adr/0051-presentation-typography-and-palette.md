# ADR-0051 — Presentation typography and palette

Status: accepted scoped decision, 2026-10-19. Supersedes ADR-0006's global UI
font/theme restriction; retains its Fusion12 report compatibility contract.

## Context

The owner requests a complete font and palette revision across the current
presentation, following the selected battle-aligned whole-screen reference.
The earlier pixel-only default was selected for a compact, monospaced text
report. That consumer still exists, while ordinary exploration, launcher,
journal, equipment and martial interfaces need their own readable hierarchy.
The old UI artwork may be reconstructed when needed; concept pixels are not
runtime assets.

## Decision

- Ordinary UI uses the bundled Noto Sans SC body family and Noto Serif SC title
  family through explicit FontVariation resources. The current body/title
  weights and role sizes are presentation tuning in `jianghu_ui.gd`, not rules,
  save fields or historical report metrics. Proportional UI text is not bound
  to Fusion's12px CJK/6px Latin grid or12px integer-multiple sizes.
- `assets/themes/jianghu_theme.tres` is the active project Theme. The local
  `assets/themes/jianghu_ui.gd` resource script supplies fonts, sizes, palette
  roles and style constructors to explicit consumers. It is not an autoload,
  global event bus or gameplay owner. Existing UI surfaces use the shared roles
  for dark ink/surface, warm text/brass, jade, danger and visible focus/disabled
  states instead of separately evolving palettes.
- Bundled font files, upstream identities and their licences remain explicit.
  Machine font fallback is disabled. Any declared fallback must also be bundled
  and checked; a missing glyph is not silently delegated to the user's OS.
- The existing legacy report still uses Fusion Pixel12px zh_hans, at12px, with
  the original no-antialias/no-hinting/no-subpixel/1× oversampling and no-fallback
  settings. The existing automatic-report `BattleScreen` binds the old pixel
  Theme locally for the entire legacy viewer, preserving its admitted room-art
  crop/layout and header/focus/report metrics. Its actual `%Log` and
  `%ReportDetail` RichTextLabels also bind that font and size explicitly. This
  local compatibility boundary does not change the modern realtime UI Theme;
  the old pixel Theme is no longer the active project default.
- This is a presentation revision. Existing reducers, accepted input semantics,
  world/RNG/save formats, battle/report content and exactly-once settlement keep
  their owning contracts. Font/palette changes grant no new canonical authority.

## Compatibility and verification

`test_font_coverage.gd` retains its existing glyph corpus, negative missing-glyph
case, Fusion import settings, exact2:1 grid and constant-table registration
checks. Only the former global-Theme assertion becomes an explicit legacy-Theme
and real legacy-viewer/report-consumer binding check; removing the old glyph/grid gate would
not be a valid implementation of this decision.

`test_jianghu_ui_fonts.gd` separately checks bundled font chains without OS
fallback, actual content display names and active scene/copy glyphs, heading
samples, declared weights against each font's supported OpenType axis and the
actual primary TextServer RID coordinates, actual
Theme role resolution and proportional shaping/settled compact
control metrics. Its corpus is named and bounded; inline dynamic text outside
those sources still needs the affected UI's own tests/capture. Metric checks
do not establish screenshot quality, whole-screen fit or human readability.

The changed screens require actual font/layout/focus tests and complete native
frames at their supported sizes. Visual hierarchy, palette/contrast, dense
Chinese text and controller focus need image/input evidence. A concept, glyph
presence, old runtime receipt or successful import alone is not that evidence.
Actual executed results belong in current status/qualification records, not in
this decision. No engine run or visual acceptance is claimed by this ADR.

Axis introspection follows the official Godot4.6
[Font API](https://docs.godotengine.org/en/4.6/classes/class_font.html#class-font-method-get-supported-variation-list)
and [FontVariation coordinates](https://docs.godotengine.org/en/4.6/classes/class_fontvariation.html#class-fontvariation-property-variation-opentype),
plus [TextServer backend coordinates](https://docs.godotengine.org/en/4.6/classes/class_textserver.html#class-textserver-method-font-get-variation-coordinates),
rather than inferring the selected weight from a base font's style name or a
declared resource dictionary alone.
