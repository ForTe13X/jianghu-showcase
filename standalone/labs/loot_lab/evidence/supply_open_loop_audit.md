# Loot supply audit — 当前主干复验（2026-09-11，A167）

本次复验基于实际 main `a962c45bc6a37e3a3fe7cac21ef67d1bb1a1169b`（tree `05009e883334513da79db78f9876f4631639dbbf`）
与原 PR #16 `50145a8b042a56d80dcf297d4149f513aeb5a6d3` 的隔离合并候选，Godot 4.6.2.stable.official.71f334935。
这是审计工具的技术证据；不是闭环玩法、视觉、源素材采用或 Human Acceptance。
原始复验记录位于 `D:/Documents/Dev/Jianghu-outputs/qinghe-a167-pr16-cleanup-20260911/`，
见 `CLI_RESULT.json`、`GATES_RESULT.json` 和 `tests/`。最终提交与实际合并结果以 PR #16 的回读为准。


- 保留五张表、31 项物品的 per-attempt open-loop 审计，默认 attempts=1000、seed=1。
  当前两次 CLI 输出与修复前合法默认输出逐字节相同：**19968 bytes**，
  SHA256 `2d849969501484f94aa74311b1e0a542bcb2698fdae874679ec334f857091813`。不由此推断长期稀缺、无限供应、净利润或完整经济闭环。
- CLI 在 `to_int()` 前检查有符号 int64 十进制范围，然后保留 seed 的 JSON-safe 边界；attempts 在 CLI
  和两个公开 API 均须为正 JSON-safe 整数。原解析探针确认超范围 attempts 可被转换为 INT64_MAX；
  原 seed 的 JSON-safe 后验检查仍会拒绝相同探针，未声称重现 seed 误通过。
- 整个目录在首次采样前完成纯预检。单表入口复用同一校验：输出 roll_count、总权重及最坏 item 总量
  须在 JSON-safe 范围；派生计数先减/除再加/乘，避免检查本身溢出；单项权重复用既有 `LtLootTableDef.WEIGHT_MAX`。
- loot 专项 **15/15、167 assertions**，包括合法零填充、seed 两端、超长/溢出参数、派生计数超界、
  满额权重与超界权重，以及前表有效而后表错误的立即拒绝。真实 CLI 十个错误用例均不生成文件，三个合法边界用例成功。
- 这些是 lossless audit 的数值边界，不是运行时间配额；在范围内的巨大合法采样数仍可能耗时，应主动选择有限实验规模。
  没有修改掉落算法、随机服务、掉表、库存结算或产品契约。

## 历史记录边界

以下原文完整保留，描述原基线 `8432dcc` 的证据。旧代码 SHA、测试数量和旧“当前主干”定位不作为本次候选事实；
上述默认输出通过新复验再次确认，其 open-loop 限定继续成立。

---

# LOOT-SUPPLY-AUDIT-1: authored open-loop supply evidence

> Baseline: `main@8432dcc7f810424f32289caa3ba20c23e484a1bc`.
> This report measures one independent loot-table attempt. It changes no loot
> rule, content value, inventory, economy, product loop, or save shape.

## Verdict

The new lab-local runner makes all five authored loot tables observable through
one deterministic DTO: exact authored weights, roll count, guaranteed items,
recovery/illegal classifications, finite sample counts, and the `loot` RNG
cursor. It is a reusable evidence primitive for a future product-loop audit.

This is deliberately **not** a scarcity or economics verdict. A loot-table roll
does not include travel, combat, survival, regeneration, inventory settlement,
consumption, fencing, coin, or player policy. Those costs and choices belong to
the existing skeleton-owned closed loop and must not be reconstructed here.

## Reusable entry points

- `load_authored_catalogs()` loads the complete 5-table / 31-item catalog and
  fails on malformed content, duplicate IDs, or scope drift.
- `audit_table(table, items, attempts, seed)` exposes one table's authored facts,
  finite observations, and lossless RNG cursor evidence.
- `collect_audit(tables, items, attempts, seed)` sorts catalog IDs, audits each
  table from a fresh same-seed `RngService`, and performs an exact internal rerun.
- `audit_catalog(...)` is an exact alias for resource-pool consumers.

CLI:

```text
godot --headless --path godot \
  -s res://labs/loot_lab/sim/loot_supply_audit_runner.gd -- \
  --loot-supply-audit --out <abs.json> [--attempts N] [--seed N]
```

The JSON has no timestamp, elapsed time, or source path. RNG cursors are decimal
strings, not JSON numbers, so signed int64 values remain exact beyond `2^53`.
Seeds stay numeric for convenient replay and are therefore rejected outside the
JSON-safe integer range `[-9007199254740991, 9007199254740991]`.

## Frozen candidate evidence

Default run: `attempts=1000`, `seed=1`, with a fresh same seed for every table.
That design makes every table replayable, but the five samples are **not
statistically independent**; do not aggregate them into cross-table confidence.

| Table | Weight | Random / guaranteed / total items | Recovery items | Illegal items | Attempts with recovery / illegal |
|---|---:|---:|---:|---:|---:|
| `loot.qinghe.bamboo_common` | 82 | 1000 / 1000 / 2000 | 486 | 131 | 486 / 131 |
| `loot.qinghe.blackwind_stash` | 81 | 2000 / 1000 / 3000 | 0 | 163 | 0 / 158 |
| `loot.qinghe.escort_scrap` | 76 | 1000 / 1000 / 2000 | 0 | 0 | 0 / 0 |
| `loot.qinghe.market_common` | 102 | 1000 / 1000 / 2000 | 721 | 0 | 721 / 0 |
| `loot.qinghe.temple_relic` | 50 | 1000 / 0 / 1000 | 378 | 86 | 378 / 86 |

`weight_basis_points_floor` in the DTO is each entry's share of **one random
draw**. It is not per-attempt occurrence probability when `roll_count > 1`.
Authored entry order is retained when rolling; sorting entries first would change
the deterministic seed-to-item mapping.

| Evidence | Result |
|---|---|
| Runner SHA-256 | `c9f302bf705ece28121aefe48a62e06236e48b577e7f377b38ce17fee31e7599` |
| Test SHA-256 | `d5896d31d925ab5083029d270092821ec109cd4e3478e6e9b0e239c86f9c8755` |
| Deterministic JSON SHA-256 | `2d849969501484f94aa74311b1e0a542bcb2698fdae874679ec334f857091813` |
| JSON size | `19968` bytes |
| Independent CLI twin run | exit 0; byte-identical |
| Focused GUT | `9/9` tests; `83` assertions; 0 failing |
| GDScript check-only | runner + focused test exit 0 |
| RNG boundary | only `loot` changes; cursors are valid decimal strings |
| Full GUT | `2519/2519` tests; `29855` assertions; 0 failing |

## What this evidence does not prove

- It does not prove finite or infinite supply.
- It does not prove long-term scarcity, net yield, or profit.
- It does not model resource-pool regeneration or multi-day availability.
- It does not grant items through `LtLootLedger` or settle inventory/markets.
- It does not price travel, combat damage, medicine, satiety, arrest, or time.
- It does not compare player policies or recommend loot-table tuning.

The observed counts are exact facts for this finite seed/window, not estimates
of product-loop value. Guaranteed items are counted separately from random draws.

## Owner integration boundary

For future closed-loop economics, consume this runner's exact authored facts or
call the existing loot primitives from the authoritative skeleton `--loopsim`.
Keep one game state, one named-RNG chain, and the real action/settlement order.
Do not combine separate loot, combat, and crime simulations after the fact: that
would lose policy choices, cursor order, survival cost, and state transitions and
would create a second truth source.

The safe follow-up sequence is:

1. choose the product policy and time horizon in the skeleton loop;
2. roll through the existing `LtLootSystem` and grant through `LtLootLedger`;
3. include travel/combat/survival/consumption and any future market settlement;
4. compare deterministic policy runs on the same state/RNG discipline;
5. only then decide whether scarcity or net-yield tuning is justified.
