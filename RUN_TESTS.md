# Verification commands — Jianghu

Run from the repository root. Use Godot 4.6.2-stable, the bundled GUT 9.6.0, and Python 3. Confirm the actual binary with `godot --version`.
`godot/` and `standalone/` are different project roots: evidence for one does not certify the other.

## Choose by changed surface

| Changed surface | Checks |
|---|---|
| Markdown / instructions only | Review scope and links; run `python tools/check_docs.py`. No claim of runtime verification. |
| GDScript | Changed-file compile, RNG and dependency checks; affected tests. |
| Public kernel / save / settlement / shared core | Affected tests plus full regression before promotion; recovery and duplicate-submission cases. |
| Scene / input / UI / resource | Import, relevant tests and engine smoke; ordinary input and visual inspection for interaction/layout claims. |
| Project settings | Project check, import and launch route. Preserve existing identity, renderer and viewport unless deliberately changed. |
| Domain JSON / IDs | Content linter, actual loader and consumer tests. Local UI/event tokens are not automatically global content IDs. |
| Third-party asset / tool | Source and dependency review; build/runtime checks for its consumer, not blanket approval. |

## Existing checks — 9 automated gates (7 Python + `--import` + GUT)

```text
python tools/check_gd.py
python tools/check_rng.py
python tools/check_lab_boundary.py
python tools/check_content.py
python tools/check_project.py
python tools/check_docs.py
python tools/check_status_freshness.py
godot --headless --path godot --import --quit
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit
```

Bevy 3D / unified progress governance checks (separate from the Godot baseline above):

```text
python tools/check_progress_sync.py
python tools/check_progress_sync.py --verify-wiring
python tools/check_critic_ratchet.py
python tools/unified_progress_dashboard.py --check --strict
```

`check_gd.py`, `check_rng.py` and `check_lab_boundary.py` accept changed file paths. Use their actual CLI for optional arguments; do not invent flags. Full scans remain useful at integration points, not a documentation-writing quota.
Import refreshes resources and global classes; it is **not** a substitute for the per-script compile check. A zero exit code must be considered together with diagnostics and the exercised path.
`check_lab_boundary.py` enforces explicit dependencies; changing a public seam requires reviewing caller/callee and the checker, not blanket exceptions.
`check_docs.py --facts` counts source definitions; those counts are not test results. Prefer linked evidence over copied test totals.
The status checker remains unchanged. A stale/missing status should be investigated and accurately updated; do not fabricate a test result or change the threshold merely to hide it.

## Realtime-first launcher

```text
python -m unittest tools.tests.test_realtime_default_launch -v
python tools/check_project.py
godot --headless --path godot --import --quit
godot --headless --path godot --script res://game/launch/tests/smoke_launch.gd
godot --path godot
```

The Python launcher tests are static. The engine smoke mounts routes; it does not play the full battle, certify controller feel or load real user saves.
Use ordinary keyboard/controller input for start, help/modal blocking, repeated input, battle exit/retry and return focus. Back up user saves before testing legacy Continue.
For the RT kernel, test current implemented interfaces, not proposed API names from an older design bundle. Source entry: [RT contract](godot/labs/combat_rt_lab/CONTRACT.md).

## Legacy world and battle

```text
godot --path godot res://labs/skeleton_lab/main.tscn
godot --headless --path godot -s res://labs/combat_lab/sim/sim_runner.gd -- --sim <scenario.json> --seed <n> --runs <k> --out <absolute-output.json>
godot --headless --path godot -s res://labs/world_tile_lab/sim/world_sim_runner.gd -- --worldsim --seed <n> --days <k> --out <absolute-output.json>
```

These runners exercise their legacy/domain rules. Do not require realtime and legacy battles to produce identical results from the same seed. Realtime determinism concerns the same rules/content/initial state and command trace.

## Python checker tests

```text
python -m unittest tools.tests.test_check_lab_boundary
python -m unittest tools.tests.test_check_content
python -m unittest tools.tests.test_hooks
python -m unittest tools.tests.test_check_docs
python -m unittest tools.tests.test_check_status_freshness
```

Run these when changing the corresponding checker/hook. This cleanup does not remove or loosen any executable check.

## Evidence

Record exact source revision, project root, command/input route, result and limitations. Separate PASS, FAIL and NOT_RUN; distinguish static inspection, synthetic input, engine smoke and human observation.
Screenshots need an actual rendered framebuffer. Compare logical 640x360 and relevant window sizes without passing a resized historical capture as fresh evidence.
No universal human headcount, exact screenshot hash or statistical win-rate target is imposed on every task. Keep such requirements only where the specific test/asset/behavior contract still needs them; changing one requires an explicit rationale and a replacement check.
A runtime route not yet tested stays unpromoted. Documentation-only work can finish with accurate static evidence.

Additional older recipes and explanations: [pre-cleanup manual](https://github.com/ForTe13X/Jianghu/blob/ec27d37ed88518d9ef5750168f263b999a86cf15/RUN_TESTS.md). Historical recipes are reference, not a mandatory session preamble.
