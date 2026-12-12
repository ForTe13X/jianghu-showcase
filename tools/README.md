# tools/

Python 工具（不用 GDScript 写工具——不依赖 Godot 运行时、CI 快一个量级、与未来 agent server 语言统一）。

- `coordination_room.py`：多 session 的原子租约/状态/广播控制面。默认把 SQLite room 放在 Git common dir，
  因而所有 worktree 共享、但运行态不会入库；一个 lease 整包领取 path/contract/branch/worktree/PR 与
  framebuffer/full GUT/capture 等资源，任一重叠即整包拒绝。TTL、续租、释放、协调者撤销、状态和广播共用
  单调事件序列。契约与命令见 `docs/coordination_room.md`；stdlib 单测：
  `python -m unittest tools.tests.test_coordination_room`。

已有工具：
- `check_gd.py`：GDScript 编译门（每文件 `godot --check-only`；`--import` 实测抓不到语法错误，勿当门用）。无参数全量扫描，传 .gd 路径查单文件；默认先跑一次 `--import` 刷新全局类缓存（否则新增/改名 class_name 会误报），`--no-import` 跳过；已删除 / `.gdignore` / `addons/` 文件打 SKIP 不算失败；exit 0 = 绿。
- `check_rng.py`：全局随机守卫（CLAUDE.md 硬约束 #2 / ADR-0002 §3）。扫 `godot/core|labs|tests` 里的全局 RNG 调用（`randi/randf/randi_range/randf_range/randfn/randomize`、数组 `.shuffle()`）——随机只许走 RngService 命名流。逐行剥离注释+字符串再匹配（否则本仓库文档里的"禁用 randi()"会自我误报）；只抓无接收者的全局调用（`_rng.randi_range(` 实例方法放行）；`shuffle_sorted_keys(` 不误伤。白名单 = `core/rng_service.gd`+`core/rng_stream.gd`+addons/+.gdignore。无参全量、传路径单文件（hook 用）；exit 0 = 0 违规。
- `hooks/post_gd_check.py`：Claude Code PostToolUse hook（.claude/settings.json 挂载）。Edit/Write 命中 .gd 后自动跑 **check_rng（毫秒级）+ check_gd（约 4.5s）**两道单文件门，任一失败 exit 2 阻断并把错误喂回 Claude。
- `hooks/stop_gut_check.py`：Claude Code Stop hook。会话停止前，若有未提交 .gd 改动则跑 GUT 单测（红→exit 2 阻断停止，"测试红=未完成"机制化）；干净树 0.2s 跳过；带 stop_hook_active 防循环。
  **两个 hook 的坑（已修）**：Windows 默认 GBK 解码子进程 UTF-8 输出会让 reader 线程崩溃吞掉输出——subprocess 必须显式 `encoding="utf-8"`。
- `check_content.py`：内容 linter（C1 落地；前 4 条规则 **R1 ID 重复 / R2 引用存在 / R3 tag 注册 / R4 权重>0**）。schema 驱动（每 schema 的 `lint` 段声明 id/ref/tag/weight 字段，含路径语法 `slots[].skill_id`），内容按目录归型（`data/skills`→skill_def…）。与 GDScript loader 互补：loader 做单对象归一化，本门做跨文件引用/词库注册校验。无参全量、exit 0=绿。R2 引用类别当前无内容（mindlaw/light/npc 未成型）时记 SKIP 不误报。单测 `tools/tests/test_check_content.py`（stdlib unittest，`python -m unittest tools.tests.test_check_content`）。中期随内容成型接更多规则（ID 文法/词库成员/effect.status 引用）。**未挂 hook**（内容是 .json，PostToolUse 现只拦 .gd）——改内容后手动跑，见 STATUS「下次建议」。

计划中的工具（随 BACKLOG 落地）：
- `golden_diff.py`：golden replay 基线比对 + 显式 bless 命令（防随手覆盖基线）。
- `sweep_report.py`：--sim 原始 JSON → 聚合 report.md（断言通过标注）。
