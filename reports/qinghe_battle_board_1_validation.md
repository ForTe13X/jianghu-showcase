# QINGHE-BATTLE-BOARD-1 validation receipt

## Authority and scope

- Working tree: `E:\Documents\Dev\Jianghu-qinghe-living-town-playtest-1`
- Baseline under test: `b27ee4b79d6458a4a1d09374868a6cedb19ce577` / `c5455a5b82cafd29f0393c742b82b8eca8bfd4ef`
- No Git stage, commit, push, branch, PR, or residue cleanup performed. The coordinator later corrected two README aggregate-count claims only; first-screen media remains untouched.
- Protected untracked residues remain outside scope: `chen_yu_sheet_source.png`, its `.import`, and `test_sim_runner_fail_closed.gd.uid`.

## Delivered seam

The canonical movement seam is now closed inside combat runtime. Public EncounterSetup cells remain
`[x,y]`; BattleAssembler stores private runtime `cell: {x:int,y:int}`, allowing existing scalar
Reducer operations to commit `cell.x`, `cell.y`, and `zone` atomically. BattleReport and movement
payloads are version 2, and replay reconciles consecutive moves against final_state positions.
The production `encounter.qinghe.temple_thunder_guard` is the bounded carrier for this receipt: its
existing world trigger is unchanged, but its authored start cells now use the existing
`topology.arena.encircle` (`exit_front` player, `enemy_rear` enemies), producing a real move before
skill/hit/damage at seed 1. No synthetic event is used for the current frames.

## Verification ledger

Focused movement reconciliation test: `test_battle_sim.gd` 1/1, exit 0. BattleAssembler/replay
focused suites are also green. Full focused log:
`E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\logs\qbb1_battle_sim_scalar.log`.

Focused presentation suite after Art Direction V1 composition sync: 14/14, 767 assertions, exit 0.
Focused defeat-feedback suite after terminal overlay sync: 13/13, 568 assertions, exit 0.
Focused replay suite: 5/5, 153 assertions, exit 0.
Focused battle simulation suite: 65/65, 491 assertions, exit 0.
Focused battle log suite: 36/36, 891 assertions, exit 0.
Focused shot runner suite: 101/101, 331 assertions, exit 0.
Focused logs (all under the approved output root): `logs/qbb1_temple_battle_sim_focused.log`,
`logs/qbb1_temple_battle_log_focused.log`, `logs/qbb1_temple_presentation_focused.log`, and
`logs/qbb1_temple_shot_runner_focused.log`.

Recovery2 then-current full GUT: `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\logs\qbb1_recovery2_artv1_full_gut_final.log`, exit 0,
79 scripts, 2631/2631 tests, 31862 assertions, 156.52s. SHA256 `92C234FFF40ABED5E9EF896F44A370895F65F4989433AFC343187DF9F3ACC0C4`. The log contains expected negative-test
`push_error` receipts only; no signal 11, FATAL, out-of-bounds, SCRIPT ERROR, or Parse Error.
The prior scalar-migration and recovery1 logs are superseded by this recovery2 log. The verified
final-log SHA256 is `92C234FFF40ABED5E9EF896F44A370895F65F4989433AFC343187DF9F3ACC0C4`.

### Recovery7 layout parity

Recovery7 is a presentation-only geometry correction on the existing report/replay projection. The
Field is now a contiguous 516x260 native board (target global bounds approximately x=62..578,
y=48..308); Arena retains the board height instead of reserving a separate log band. The 9x7
display rhythm contains 63 visible cells: 28 authored TacticalMapSpec cells and 35 deterministic
blocked-rubble cells which are not addressable topology cells. Compact roster strips and the
three-line log are overlays inside Field; active log target is 156x36 (terminal defeat receipt may
use 156x48). Actors use fixed 34x48 marker slots with report-derived feet anchors and no overlap.

Move has no board-spanning connector: it shows only the report-driven origin ghost, three local
footprint pips, and destination halo. Skill/hit remains a separate short arc plus impact glyph and
HP cue. Initial has neither transient cue. No combat/content/report/replay semantics, state, RNG or
save behavior changed in this recovery.

Focused presentation: 16/16 tests, 808 assertions, exit 0 (`logs/recovery7_presentation2.log`).
Focused defeat feedback: 13/13 tests, 568 assertions, exit 0 (`logs/recovery7_defeat.log`). Static
checks for changed GDScript: check_gd 2/0, check_rng 0, check_lab_boundary 0; Godot import exit 0;
git diff --check exit 0. Full GUT was intentionally deferred pending coordinator visual audit.

Native 640x360 engineering frames (not human acceptance):

- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\recovery7\temple_initial.png` — SHA256 `591C8F1129FF389F5DFD724DCE4506901E8E453EF625E3041A195E8543EFD87E`; clean board, actors and overlays.
- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\recovery7\temple_move.png` — SHA256 `2FD7B9DB30C21582431C8902C2402E7FE9CF288B5F6B7924AD334487BA2AD89D`; origin/destination and local pips differ from initial.
- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\recovery7\temple_skill.png` — SHA256 `4855E9FF14BC589CA859B900A9A9A267996926621CC7E3202CA6ED98B2DE766D`; short attack/impact cue and HP delta.
- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\recovery7\temple_terminal.png` — SHA256 `8552719EFB578F82A9AB88BCA9868307EA026EE0F2EFE2C110BF20BD4DC50223`; down/result/log/return state.

Shot log: `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\logs\recovery7_shot_runner.log`,
SHA256 `2ACABA3893734ABF9E3A9DC5EE5F717BB9AC9126FF3A77E0FA305E9CCAC9E840`. All four frames are
640x360. Severe scan for signal 11, FATAL, out-of-bounds, SCRIPT ERROR, Parse Error and freed-node
failures is clean. The remaining limitation is that these are deterministic shot-runner frames,
not a continuous player route; the engineering art kit is not polished presentation and
HUMAN_ACCEPTANCE remains NOT_RUN.

Recovery7 interim static/import gates: `check_gd` 13/0, `check_rng` 0, `check_lab_boundary` 0, content lint 0,
Godot import exit 0,
`check_status_freshness --threshold 0` 0 stale, and `git diff --check` exit 0. `check_docs` is
red only because coordinator-owned README aggregate reports still says 123 while measured reports
are 124; README remains untouched.

Commands executed:

```text
py tools/check_gd.py <changed .gd paths>
py tools/check_rng.py <changed .gd paths>
py tools/check_lab_boundary.py <changed .gd paths>
godot --headless --path godot --import --quit
godot --headless --path godot -s res://addons/gut/gut_cmdln.gd -gdir=res://tests/unit -gexit
py tools/check_docs.py
py tools/check_status_freshness.py --threshold 0
git diff --check
```

Content and probe commands also passed: `py tools/check_content.py`; the seed-1 probe used
`sim_runner.gd --sim temple_thunder_guard --seed 1 --runs 1 --keep-events --full` and wrote
`E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\manifests\temple_thunder_guard_probe_seed1.json`.
Native frames used `shot_runner.gd --screen battle --encounter temple_thunder_guard --seed 1
--native --beat N` for the initial, move, skill, and terminal beats.

At that interim point, `check_docs` reported the coordinator-owned README aggregate count (123 vs measured 124).
The final coordinator verification below corrects only those two aggregate-count claims; README first-screen media remains untouched. Full native visual evidence is
engineering evidence only; continuous playable production capture and HUMAN_ACCEPTANCE remain
NOT_RUN until an independent exact-head audit.

## Native engineering frames

The existing `shot_runner` retains its default 1280x720 display-scaled output; the explicit
`--native` flag selects 640x360 without changing the default path. The older scaled frames are copied under
`E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\` and retained as superseded
engineering evidence:

- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\duel_move.png` — SHA256 `D5571A579A3A2922D775256B862F3709A45A32B30EDE5DAAE79C64BFE6875B5F`
- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\bamboo_active.png` — SHA256 `FE414EAB988DDD42EFEDB9D026EA308C17250552C3FC0047E1097B9AC4699815`
- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\encircle_active.png` — SHA256 `A8677CAD7AEF651C93087AC4492891FB27B2D91B8B39D0F9500421340EB4F966`
- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\duel_terminal.png` — SHA256 `36548471AC5BCD95C133F633CF47B69DF01C5789B73A81C1BFC374C31B0223F4`

The current board is derived from authored zone width/height cells, with ownership tint, explicit
exit/reinforcement labels, contact-edge lines, and marker placement from replay `position_updates`.
The move log renders exact from/to zone and cell coordinates. New native engineering frames are
listed below; they are not continuous real-input gameplay, polished presentation, or human
acceptance. Actor art remains simplified engineering art.

- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\recovery1\temple_initial.png` — SHA256 `1487C74F09F40B227FB0E829A3D3C3913057823F4870D273864B354153515191`
- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\recovery1\temple_move.png` — SHA256 `9B41A7FEA125CCDDE1828E5D9CD94DF61C4DA833D609DB046CE1B1372FD74005`
- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\recovery1\temple_skill.png` — SHA256 `94888E1F4A7DA3002D02EE78EBD48FBDEAE09E4C620F4F95FD29622E5DC0521A`
- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\recovery1\temple_terminal.png` — SHA256 `63A4765D848DBAF41E13986BE0203D0AB0EA124B4EF4406BF03477FC275FEC09`

### Recovery2 native 640x360 visual receipt

The Art Direction V1 composition uses an Arena field target of `x=40..600, y=54..282`
(`560x228` logical pixels) with compact top strips and a small bottom log. The encircle
projection computes a `33px` cell size, so every authored cell exceeds the 24px visual target
where topology permits. The default log is a compact 48–52px window showing three recent lines.
These are engineering frames from the
real seed-1 BattleReport, not synthetic replay events:

- `frames/recovery2/temple_initial.png` — SHA256 `722B7F7F551E2CBE82B00ED60244582637DFEB52F27A93587BC907BF68B478A9`; exit-front marker is visibly separated from the rear enemy cells and the contact/ownership grid is readable.
- `frames/recovery2/temple_move.png` — SHA256 `49E5A2A1C3D0F7D8DD50BC78E894AB350666F4FC449BEE1CA16A17D69D253375`; the player marker crosses into the pocket cell and a gold path/destination highlight is visible.
- `frames/recovery2/temple_skill.png` — SHA256 `F1CE0A88068E203FD2C477AE88BAD9B31E452FDE76D4639C41B4DDFA1C790812`; sourced skill/target cue, impact line and HP/status change are visible without resimulation.
- `frames/recovery2/temple_terminal.png` — SHA256 `D0DB4816D8DB8A1DD0EF9E0D2D74A581792E497BDEC3A797FE2301046A744688`; terminal down/result banner and fixed return/pause controls remain visible.

The board uses the V1 composition bounds rather than a fictional 9x9: authored encircle zones
fit this rectangular projection while preserving native footer/log bounds. Multi-actor rails
use compact top strips; simplified engineering sprites remain a visual-quality gap.

The existing `duel_rival` kill report remains a valid static Qinghe rival board but is not the
movement carrier. Earlier probes across the authored matrix found no natural move; the bounded
`temple_thunder_guard` content change is the smallest existing-trigger carrier and is isolated to
that encounter. The seed-1 probe produced 17 decision annotations, a move
`exit_front[0,0]→player_pocket[0,0]`, subsequent skill/hit/damage, and a terminal loss. Final-state
positions reconcile with the move and no canonical cell overlap occurs.

## Boundaries and negative cases

- No new IDs/tags, combat balance, save fields, global RNG, scene-tree dependency in combat, or
  player real-time movement was introduced.
- Same setup/seed replay remains deterministic; playback does not mutate the supplied report or
  canonical state.
- Existing pre-battle deployment/loadout and other UI panels are explicitly outside this batch.

### Recovery3 Technical Art Integration

The V1 art-kit SVGs were consumed as code-native shape constraints only; no SVG or generated bitmap
was copied into runtime assets. The board now uses fixed dark-stone cell panels with stronger borders,
deterministic parity variation, origin ghost and three footprints on move, and code-native impact glyphs.
The `temple_thunder_guard` carrier maps its existing `npc.qinghe.temple_thunder_guard` identity to the
admitted `jingang_zunzhe` sprite kit and `npc.qinghe.temple_bearer` to the admitted `bailian_veteran`
kit; this is projection art only and does not borrow `rival_sheet` or alter content identity.

Focused presentation is now 15/15, 784 assertions, exit 0. Focused defeat feedback remains 13/13,
568 assertions, exit 0. Changed-file static gates remain green (`check_gd` 2/0, RNG 0, boundary 0).
Fresh full GUT is 79 scripts, 2632/2632 tests, 31872 assertions, exit 0 (142.668s). The exact
receipt is `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\logs\qbb1_recovery3_artkit_full_gut_final.log`
with SHA256 `E11D5E08D36CDBC661A9366994A8AF5B61E73C8AFD0DF746EB8DB70D6EB4CB0B`; the severe-error
scan for signal 11, FATAL, out-of-bounds, SCRIPT ERROR, Parse Error and freed-node failures was clean.
Recovery3 native 640x360 frames are under the approved output root:

- `frames/recovery3/temple_initial.png` — SHA256 `A2D00C6A308B60067EF63608B6AD239A9F3A475555130E51DCE5BF6425E69C58`; actors are now readable sprites and cells use dark stone borders.
- `frames/recovery3/temple_move.png` — SHA256 `B6C1FCCC5AE6F07689B4BC3FB05F309C38C80A0CDACD6E28D4C55441737D454D`; movement path/footprint and destination cue are report-driven.
- `frames/recovery3/temple_skill.png` — SHA256 `5378A8FFC81ADD4A366126B258BECAC16E4446175FD5311ABB94E33605972D07`; sourced skill/impact cue is shown at beat 4.
- `frames/recovery3/temple_terminal.png` — SHA256 `CFD4E1D8D3E43E8AF75F486A059F9709E7D978531869AE86FED7E0FCE826A800`; down/result state and return controls remain visible.

These remain engineering frames, not continuous player capture or human acceptance. A separate reviewed
stone-cell atlas, reusable 9-slice frame, and semantic icon kit would still improve the concept-level finish.

### Recovery4 Art-Gate Layout

Recovery4 keeps the report/replay and combat content unchanged. The encircle projection now uses a
9x7 ruined-temple display grid: real authored cells occupy `exit_front`, `enemy_rear`, `enemy_left`,
`player_pocket`, and `enemy_right`; surrounding blocked rubble cells are display-only and are not
returned as topology cells. The board remains the dominant canvas; the log is a 176x48 corner dock
with at most three recent lines. Actors use the existing admitted sprite kits, while movement keeps
the report-driven origin/destination and local stepped path. Skill beats add a deterministic actor-to-
target arc and impact cue; no state or RNG is touched.

Native 640x360 recovery4 frames (engineering evidence only):

- `frames/recovery4/temple_initial.png` — SHA256 `4BF3502070861A042A144A0A56E3FB12C96B955A95FD3E6D2BD3B4091C732D0D`
- `frames/recovery4/temple_move.png` — SHA256 `C97D937942747684C5AF6DDAF68D46553041E39CA0DF78349C5671352704C222`
- `frames/recovery4/temple_skill.png` — SHA256 `576897DC4CBAE2727D603DF482A7AE6882768E964D1F929E4E2A2183EB536F12`
- `frames/recovery4/temple_terminal.png` — SHA256 `F488D2F3CC05D7B4E44EF2BDCEC6F88DA84730044145D1EE21616673B5A741BA`

The four frames are 640x360. Shot log:
`E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\logs\recovery4_shot_runner.log`
with SHA256 `3646D957064F770382D039D7D85E92F498C821EAEC6FEF524F7CDBD71EFAB764`; its severe-error
scan for signal 11, FATAL, out-of-bounds, SCRIPT ERROR, Parse Error and freed-node failures is clean.
The remaining limitation is art fidelity: the existing admitted sprites and procedural stone treatment
are an engineering projection, not final polished presentation art; HUMAN_ACCEPTANCE remains NOT_RUN.

### Recovery6 Approved Mockup Runtime Projection

Recovery6 implements the approved recovery5 composition without importing its prototype as a runtime
asset. The runtime keeps a contiguous 9x7 display grid, retains all real TacticalMapSpec cells and
uses blocked rubble only as non-addressable decoration. The log is a compact 156x48 dock; controls
remain outside the board. Snapshot cues are exclusive: initial has no transient cue, move has only
origin ghost/footprints/destination, and skill/hit has only a short actor-to-target arc plus static
impact/status feedback. Runtime positions and cues remain report/replay-derived.

Focused presentation is 16/16, 800 assertions, exit 0; focused defeat feedback is 13/13, 568
assertions, exit 0. Recovery6 native 640x360 frames:

- `frames/recovery6/temple_initial.png` — SHA256 `87CECDD72AD5DFD13F19F7F3EC28574DD9F946E1F7A81AF2F2D780B44EAC1A99`
- `frames/recovery6/temple_move.png` — SHA256 `345C361EAE9DEFAB08CDD419ACEF9E6534A121426D19627AE1BD8428ADEAEC9C`
- `frames/recovery6/temple_skill.png` — SHA256 `35D510E208D8FB46FE6D7C6E2945CF26895E27A2D6330E717CCF6F272F897A01`
- `frames/recovery6/temple_terminal.png` — SHA256 `301FD50887A15BF9FBD7C9D98F6126F4A8F873CCEC19CE6D4BAE256D861B7C1D`

Shot log: `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\logs\recovery6_shot_runner.log`,
SHA256 `AD12B8BE3A252DB5C0E454D0C0B2D33C7EFEFF54E1CB9738BF8E0510BA43B15F`; severe scan clean.
This remains engineering visual evidence only; full GUT and Human Acceptance were not run/claimed.

### Recovery8 visible UI cleanup

Recovery8 preserves recovery7 board geometry, actor marker size and cue exclusivity while cleaning
visible chrome. Player and enemy roster strips render above Field cells with no left sliver. The
factual provenance node is retained but visually suppressed so the title is a single clean line.
The in-board log is a readable dark overlay in all four states at approximately 156x36; terminal
expands only to 156x48. Terminal observations are folded into this same compact dock; the legacy
wide bottom-left panel is retained only as an alpha-zero compatibility node and does not render a
second text surface.

Blocked cells remain non-addressable topology decoration and now use restrained dark rubble with
consistent two-pixel borders and deterministic crack strokes. No combat/report/replay/content/state
or RNG semantics changed.

Focused presentation: 16/16 tests, 824 assertions, exit 0 (`logs/recovery8_presentation.log`).
Focused defeat feedback: 13/13 tests, 568 assertions, exit 0 (`logs/recovery8_defeat.log`).
Changed-GDScript gates: check_gd 2/0, check_rng 0, check_lab_boundary 0; Godot import exit 0;
git diff --check exit 0. Full GUT remains deferred pending visual audit.

Recovery8 native 640x360 frames:

- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\recovery8\temple_initial.png` — SHA256 `80541F096525E902C17B9BEBAAF00E447B219F4725E58B19819D0141116E2B8D`
- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\recovery8\temple_move.png` — SHA256 `422A6D350138C3B9C822E734BBC294350B79F4FE2F5762D80FFA6F07A6E66D09`
- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\recovery8\temple_skill.png` — SHA256 `E53723D6F1D5A6559C09F3B5904060C879E1AE2640E7C31977818D8F83E039B1`
- `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\frames\recovery8\temple_terminal.png` — SHA256 `922AF2FE0C9FFFAE79D94B13CD7B2C267CA5CFD2AD7BCFDB92641235947EA955`

Shot log: `E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\logs\recovery8_shot_runner.log`,
SHA256 `2F178D690D706DB1CEB31A421CD38370C95CA238E79A422B58A08F196A84429B`; severe scan for
signal 11, FATAL, out-of-bounds, SCRIPT ERROR, Parse Error and freed-node failures is clean.
Frames remain engineering evidence only; the art kit is not polished presentation and
HUMAN_ACCEPTANCE remains NOT_RUN.

## Final coordinator verification

After recovery8 visual audit, the exact dirty worktree passed the complete nine-gate repository
sequence except for the expected README aggregate count drift. The coordinator changed only the two
README report-count claims from 123 to the measured 124; `check_docs` then passed with zero
inconsistencies. README first-screen media was not changed.

The final full GUT receipt is
`E:\Documents\Dev\Jianghu-outputs\QINGHE-BATTLE-BOARD-1\logs\final_verification\full_gut.log`:
79 scripts, 2633/2633 tests, 31919 assertions, exit 0, 114.669s, SHA256
`B4567C540A9577043488D91E94294E61C8757F2293F3F72B7C9B762A19417D0E`.
Import, `check_gd`, `check_rng`, `check_lab_boundary`, `check_content`, `check_project`, all checker
self-tests (270/270), `check_status_freshness --threshold 0`, `check_docs`, and `git diff --check`
passed. The only `freed` text in the full-GUT log is the benign test name
`test_old_screen_is_freed_on_switch`; there is no signal 11, FATAL, out-of-bounds, SCRIPT ERROR, or
Parse Error.

Git delivery is deliberately not claimed here: both required remote fetch attempts failed with
`Recv failure: Connection was reset`, so no stage, commit, push, or PR update was performed. Native
frames remain engineering evidence only and HUMAN_ACCEPTANCE remains NOT_RUN.
