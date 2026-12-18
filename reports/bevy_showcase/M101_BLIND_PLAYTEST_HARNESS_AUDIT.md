# M101 Independent Human Blind Playtest Harness & Anti-Spoofing Audit
# (M101 独立真人盲测框架、评分引擎与防伪造零粉饰审计报告)

- **Harness & Validator Status (框架与校验器状态)**: **`PASS`** (`100%` live, deterministic, stdlib-only)
- **Human Playtest Release Gate (真人盲测放行门状态 — 零粉饰)**: **`AWAITING_EXTERNAL_HUMANS`** (`0 / 3` verified independent human sessions)
- **Report-70 Gap Addressed (闭环缺口)**: High Gap #1 — `DUAL_TRUTH_QA_CRITICS` (M100 baseline `58.0%` depth; Law 1 Zero-Greenwashing)
- **Zero-Greenwashing Counters (零粉饰核心计数)**: `independent_human_sessions: 0` | `synthetic_dryruns_verified: 1` | `rejected_sessions: 0`
- **Anti-Spoofing Negative Controls (防伪造反例自检)**: **`5 / 5` PASS**
- **Live Telemetry Intake Pipeline (`client_telemetry_v1`)**: `telemetry_intake_ready: true` (`3 / 3` intake negative controls PASS; recorder `tools/record_human_playtest.py`)
- **Build Anchor & Deterministic Audit Hash (构建锚点与确定性摘要)**: commit `94c6c57ff75b` | hash `4fdf2e7bb6573002`

> **Zero-Greenwashing Honesty Statement (零粉饰诚实声明 — Report-70 Law 1):**  
> `independent_human_sessions` is honestly **`0`** because zero external blind human volunteers have been recorded into `reports/playtests/` yet (directory absent — awaiting external human recordings). The synthetic harness dry-run (`E:\tmp\jianghu\m101_synthetic_playtest.json`) verifies end-to-end schema validation, rubric scoring, and anti-spoofing defenses ONLY and is strictly excluded from human session counts.

---

## 1. Human Cohort Ergonomics Rollup (`independent_human` ONLY)
## (独立真人盲测队列体验汇总 — 严禁混入合成样例)

| Metric (指标) | Measured Value (实测值) | Release Gate Floor (放行门槛) | Status |
|---|---:|---:|:---:|
| Verified Independent Human Sessions (有效独立真人场次) | `0` | `>= 3` | **`AWAITING_HUMANS`** |
| Synthetic Harness Dry-Runs Verified (合成自检已验证) | `1` | `>= 1` (never counts as human) | **`PASS`** |
| Rejected / Spoofed Sessions Caught (拦截非法/伪造场次) | `0` | `== 0` in archive | **`PASS`** |
| Human Cohort SUS Mean / Median (真人 SUS 均值/中位数) | `N/A (0 human sessions)` / `N/A (0 human sessions)` | `>= 68.0` | **`AWAITING_HUMANS`** |
| Human Cohort Tail-Risk Worst SUS (最弱场次 SUS 尾险) | `N/A (0 human sessions)` | `>= 68.0` | **`AWAITING_HUMANS`** |
| Human Ergonomics Composite Mean (综合体验评分均值) | `N/A (0 human sessions)` | `>= 75.0` | **`AWAITING_HUMANS`** |
| Human Friction Defect Counts `P0 / P1 / P2` (真人缺陷计数) | `0 / 0 / 0` | `P0 == 0`, `0` repeated P1 hotspots | **`AWAITING_HUMANS`** |
| Human 31-Region Song Coverage (大宋31域覆盖) | `0/31` (`0.0%`; Core `0/13`, Outer `0/18`) | Core `>= 1` & Outer `>= 1` | **`AWAITING_HUMANS`** |

---

## 2. Synthetic Harness Dry-Run Self-Test (Excluded from Human Gate)
## (确定性合成样例全链路自检 — 严禁计入真人场次)

| Session ID | Participant Kind | Counts as Human? | Duration | Regions (Core/Outer) | View Modes | Tasks | SUS | P0/P1/P2 | Rubric Score (Dry-Run) |
|---|---|:---:|---:|:---:|:---:|:---:|---:|:---:|---:|
| `m101_synthetic_harness_dryrun_001` | `synthetic_harness_dryrun` | **NO (`0`)** | `2700s` | `6/31` (`3C/3O`) | `3/3` | `11/11` | `75.0` | `0/0/2` | `81.50` |

---

## 3. Anti-Tautology & Anti-Spoofing Negative Control Matrix
## (防重言式与防伪造反例验证矩阵)

| Control ID | Adversarial Probe (EN / ZH) | Verdict | Evidence Detail (实测拦截证据) |
|:---:|---|:---:|---|
| `NC-1` | Synthetic dry-run never increments `independent_human_sessions` (合成自检样例绝不计入独立真人会话数) | **PASS** | counts_toward_human_gate=False (verified) |
| `NC-2` | Bot/AI agent `tester_id` spoofing `independent_human` is REJECTED (机器人/AI代理冒充独立真人被严格拒绝) | **PASS** | [Anti-Greenwashing] `independent_human` session REJECTED: forbidden token `ai` in tester_id `ai_agent_codex_01` (禁止使用机器人/代理/开发者自测ID冒充独立真人). |
| `NC-3` | Dev-self ID / missing `blind_unassisted` attestation is REJECTED (开发者自测ID或缺失无协助盲测声明被拒绝) | **PASS** | caught 2 violation(s): [Anti-Greenwashing] `independent_human` session REJECTED: `blind_unassisted` must strictly be `true` (独立真人盲测必须声明无协助盲测). |
| `NC-4` | Out-of-range Song region IDs (`0` and `32`) FAIL validation (越界大宋区域编号（0 与 32）校验失败) | **PASS** | rejected region_id=0 and region_id=32 |
| `NC-5` | Negative/non-monotonic timestamps & missing view-mode coverage FAIL (负数/非单调时间戳与视角覆盖不全校验失败) | **PASS** | caught 4 violation(s) (timestamp + missing archviz_dev) |

### 3.1 Live Telemetry Intake Negative Controls (`client_telemetry_v1` — M108)

| Control ID | Adversarial Telemetry Probe | Verdict | Evidence Detail |
|:---:|---|:---:|---|
| `NC-T1` | Headless or short (`< 600s` / `< 1800` frames) `client_telemetry_v1` promotion REJECTED | **PASS** | blocked headless (1 err) and short/low-frame (2 err) |
| `NC-T2` | Inverted `p50 > p95` frame time or forged `participant_kind` FAILS validation | **PASS** | rejected inverted p50>p95 and forged participant_kind=independent_human |
| `NC-T3` | Raw `client_telemetry_v1` ingestion verifies schema & keeps human gate at `0` | **PASS** | ingested 6/31 regions (default_locale=zh); eligible_for_human_promotion=False |

---

## Next Action to Close Remaining Human Gate
- Launch the live Bevy client interactively (Chinese default UI: `等距实战 [F10]` / `建筑检视 [F10]` / `选项 [O]` / `舆图大观 [M]`) with `--record-playtest E:\tmp\jianghu\raw_<id>.json`, run `python tools/record_human_playtest.py --interactive --telemetry E:\tmp\jianghu\raw_<id>.json --out reports/playtests/<session_id>.json` following [`docs/BLIND_PLAYTEST_PROTOCOL.md`](../../docs/BLIND_PLAYTEST_PROTOCOL.md) for `>= 3` external unassisted human volunteers, and re-run `python tools/blind_playtest_harness.py --audit`.
