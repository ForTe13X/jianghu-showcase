# Qinghe Battle Feel Demo Validation

## Scope and boundary

This batch only improves deterministic `BattleReport` playback on the existing battle board.
It does not resolve or re-simulate combat, mutate canonical state/report data, consume RNG, or
change combat rules, balance, Town, save, or Lore. Movement cues are short presentation lunges
derived from sourced actor/target beats; they are not claims that the report contained movement
coordinates.

## Implemented cues

- Actor anticipation: deterministic side-aware lunge/return and attack pose for action beats.
- Impact: target flash, fixed micro-shake, four fixed-position pixel sparks, hit/down state and
  existing numeric HP update. Unsupported or malformed beat kinds emit no cue.
- Audio: existing `SkeletonPresentationAudio` math-synth cues are mapped deterministically:
  action/move→confirm, hit/miss/dot/reflect→hit, shield/immune/stun→receipt,
  death→defeat, result→victory/defeat. No audio device is required for tests.
- Pause freezes beat timer, visual cue creation and audio scheduling; resume does not duplicate a
  beat token. Terminal result playback schedules one victory/defeat cue only; snapshot (`--beat`)
  mounting has an empty cue ledger and no `AudioStreamPlayer`, remaining silent and deterministic.

## Evidence ledger

Exact baseline under test: `529e49cdf73bdb1b04e7b305540841e265a2e4ff`, tree
`75f5c10360525da9a0c2e099a9064a77c77dbca9`; no final commit SHA is claimed.

- Focused battle presentation: 12/12 tests, 313 assertions, exit 0.
- Fresh full GUT: 78 scripts, 2,611/2,611 tests, 31,313 assertions, exit 0; log:
  `%USERPROFILE%\AppData\Local\Temp\qinghe_battle_feel_demo_full_gut_correction2.log`.
- `check_gd`, `check_rng`, `check_lab_boundary`, import, threshold-0 status freshness and
  `git diff --check` are green.
- `check_docs` is green after coordinator synchronization of the two README aggregate counters at 117;
  README first-screen demo media remains unchanged.
- Hierarchy4 native engineering frames remain valid for 1v1, 1v3, 1v6 and terminal layout; this
  batch did not replace them. Continuous audio/video capture is `NOT_OBSERVED`: the existing shot
  runner produces PNGs only and no authorized capture hook exists in this lease.

## Acceptance and limitations

The board remains a truthful playback projection. Human acceptance, polished narrated presentation,
continuous Town-to-battle capture and final art/audio package remain `NOT_RUN`. Simplified sprites
and props are engineering assets, not final presentation art.
