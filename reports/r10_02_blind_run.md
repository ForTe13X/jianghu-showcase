# R10-02 fresh-context blind run

## Verdict

**INVALID / blocked by evidence infrastructure.** The Godot window titled `Jianghu (DEBUG)` launched and remained responsive, but both window-only recordings and every representative frame were uniformly blank/dark. This evidence cannot distinguish a capture-path failure from a display/render failure. Therefore this run is **not** counted as either a product failure or a completion.

Status summary:

- **ACHIEVED:** launched a visible Godot game process; discovered and targeted the exact title `Jianghu (DEBUG)`; used ordinary keyboard input only; recorded only that titled window; stopped within the 15-minute player window; closed all Godot/ffmpeg processes launched by this run.
- **CONTRADICTED:** the requested observable outcome, “press New Game and complete Qinghe,” was not reached in the available evidence. No visible button, route, battle, defeat, or completion state appeared.
- **UNVERIFIED:** all gameplay conclusions, including the in-game goal, build choices, battle outcome, defeat cause, and prompted next action.

## Player instruction card

> 启动《行者江湖》，按「新游戏」，尝试完成清河这一段。战斗会自己进行；你的决定发生在出行与战前。只用游戏窗口里看见的按钮、键盘焦点和滚动；边玩边说目标。看到明确完成态或15分钟停。不要读 README、源码、报告、控制台，不要求助。

No README, source, tests, reports, docs, console output, terminal logs, `shot_runner`, state injection, or seed selection was used. No help was requested.

## Timing and capture

- Local timezone: Asia/Shanghai (`UTC+08:00`).
- Blind-run clock started: `2026-08-04T17:18:23.6279980+08:00`.
- First game window started: `2026-08-04 17:19:42+08:00`.
- Final player evidence frame: `2026-08-04T17:33:43.6798599+08:00`.
- Player-window elapsed time: approximately `14m 01.7s` (inside the 15-minute cap).
- Shutdown/recorder finalization completed: approximately `2026-08-04 17:34:18+08:00`.
- End-state process check: no `ffmpeg` process and no Godot process started during this run remained.

The recording is split into two continuous window-only segments because one compatibility-rendering restart was attempted after the first segment stayed blank. The restart did not inject state or choose a seed.

| Artifact | Resolution | Nominal fps | Observed average fps | Duration | SHA-256 |
|---|---:|---:|---:|---:|---|
| `reports/raw/r10_02/r10_02_blind_20260804_172012.mp4` | 1280×720 | 30 | 29.744 | 358.933 s | `3B3087631510C219840701A67D4705EBCB17A0614C7B90136BB75974FAEE4705` |
| `reports/raw/r10_02/r10_02_blind_20260804_172625_gl.mp4` | 1280×720 | 30 | 29.698 | 453.667 s | `35D7CE45DDCC89508B77F9A9B0D2842506A97178BE250634D632FE5E3EA55C2C` |

Total recorded window footage: `812.600 s` (`13m 32.6s`).

## Timestamp frames

Six representative frames were retained. Their identical hashes are direct evidence that the captured game image did not change at the sampled times.

| Time | Frame | Observation | SHA-256 |
|---|---|---|---|
| 17:20:37 | `reports/raw/r10_02/frame_20260804_172037_start.png` | Initial capture: uniform dark frame | `D145B009F16080B65DD4804422AD054A3E121F6ADC02D51235A9B4517B08B530` |
| 17:23:23 | `reports/raw/r10_02/frame_20260804_172323_after_enter.png` | After Tab/Enter attempts: unchanged | `D145B009F16080B65DD4804422AD054A3E121F6ADC02D51235A9B4517B08B530` |
| 17:27:01 | `reports/raw/r10_02/frame_20260804_172701_gl_restart.png` | After compatibility restart: unchanged | `D145B009F16080B65DD4804422AD054A3E121F6ADC02D51235A9B4517B08B530` |
| 17:29:26 | `reports/raw/r10_02/frame_20260804_172926_focus_paths.png` | After focus-path checks: unchanged | `D145B009F16080B65DD4804422AD054A3E121F6ADC02D51235A9B4517B08B530` |
| 17:32:02 | `reports/raw/r10_02/frame_20260804_173202_late_check.png` | Late timed check: unchanged | `D145B009F16080B65DD4804422AD054A3E121F6ADC02D51235A9B4517B08B530` |
| 17:33:43 | `reports/raw/r10_02/frame_20260804_173343_end.png` | End frame: unchanged | `D145B009F16080B65DD4804422AD054A3E121F6ADC02D51235A9B4517B08B530` |

Additional intermediate screenshots and ffmpeg plumbing logs remain under `reports/raw/r10_02/` as raw support artifacts. The logs were not read during the blind run.

## Player narrative

### First confusion

At `17:20:37`, the exact titled game window captured as an almost uniform dark surface. A direct window-bounds screenshot also exposed only a dark area with a tiny clipped edge artifact; no title screen, `新游戏` button, text, or focus highlight could be read.

### First wrong mental model

I initially assumed the UI was merely clipped by the small approximately 640×360 native window. I tried the ordinary window/game keys Alt+Space → `x`, Alt+Enter, and F11. None produced a visible change, so the “only a resize/cropping problem” model was rejected.

### Route and actions

1. Launched the Godot project and targeted the exact window title `Jianghu (DEBUG)`.
2. Began title-scoped `gdigrab` recording and captured the first blank frame.
3. Tried visible-focus navigation with `Tab`, `Shift+Tab`, arrow keys, `Enter`, and `PageDown`, pausing after each small group to check the game window.
4. Performed one clean restart with Godot's compatibility rendering option because the first session stayed blank; began a second title-scoped recording.
5. On the fresh restarted session, tried default `Enter` first, then limited Tab/arrow focus paths. All sampled frames remained byte-identical.
6. Stopped sending inputs, waited to the cap window while periodically checking the frame, captured the end frame, and closed the game and recorders.

### Outcome

- **INVALID:** capture evidence remained blank throughout, so the run cannot support gameplay evaluation.
- **NOT A PRODUCT FAILURE:** the evidence cannot establish whether the blankness was in the game presentation or only in the capture/evidence path.
- **NOT COMPLETE:** no explicit Qinghe completion state was observed.
- Help requests: **none**.

## Required comprehension answers

| Question | Answer from this run | Status | Evidence |
|---|---|---|---|
| What is the goal? | The instruction card says to start a new game and attempt to complete Qinghe. The game window never visibly confirmed this objective. | **UNVERIFIED in game** | All six representative frames are identical blank captures. |
| Build tradeoff 1 | No pre-battle/build option became visible, so no first tradeoff can be named honestly. | **UNVERIFIED** | No readable choice or stat appeared. |
| Build tradeoff 2 | No second build tradeoff can be named honestly. | **UNVERIFIED** | No readable choice or stat appeared. |
| One defeat cause | No battle or defeat state was visible; therefore no in-game defeat cause can be attributed. The run-level blocker was blank evidence, not a demonstrated combat defeat. | **UNVERIFIED** | No battle frames or defeat message were captured. |
| What is the next action? | The card implies pressing `新游戏`, but no such button or focus target became visible, so the next actionable in-game step could not be verified. | **UNVERIFIED** | Default Enter and limited focus-path inputs produced no visible change. |

## Blocker

The sole blocker is the inability to obtain non-blank, player-readable evidence from the exact titled game window. A valid rerun requires a visible and recordable title screen before the 15-minute player clock begins. No claim about product behavior should be derived from this invalid run.

## Integrator diagnosis after the invalid run

The ambiguity above was resolved without retroactively turning this run into gameplay evidence:

- Desktop/window enumeration found two Codex-owned topmost `单击以执行` overlay windows above `Jianghu (DEBUG)` on the primary display.
- The GDI title capture encoded an unchanged dark surface; Desktop Duplication on that display captured the overlay/terminal layer instead of the target client. Capturing output 1 proved the other monitor path worked but, correctly, showed only that monitor's desktop.
- Launching the same real `main.tscn` through Godot's built-in Movie Maker produced `reports/raw/r10_02/main_startup.avi`; its frame at t=2 s visibly contains the complete menu and all four buttons.

Therefore the original R10-02 result remains **INVALID**, but the blocker is now attributed to the OS/Codex capture stack rather than Jianghu startup rendering. R10-02b reruns with the visible real game and engine-native viewport recording; no `shot_runner`, state injection, or seed selection is introduced.
