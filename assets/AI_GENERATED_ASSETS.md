# AI 生成美术资产准入清单

本清单是 `DEMO-V1-PRESENTATION-1` 的逐件 provenance 与使用边界，不是对画面内容的 canon
授权，也不是“没有第三方相似风险”的法律保证。运行时只能消费下表列出的派生 PNG；raw 图保留作
可重放来源，不直接进 Godot scene。

## 1. 来源与权利边界

- 生成渠道：用户自有 ChatGPT Pro 会话中的 OpenAI 图像生成；旧管线原始记录在
  `codex/board-art-pb@04de5f1:docs/design/BATTLE_ART_PIPELINE.md`。
- 原始提示词边界：原创东方武侠 / HD-2D 美学；不得复制任何现有游戏的具体角色、场景、logo、
  商标或受保护表达。三张底图均无文字、logo 或水印。
- OpenAI 官方 Terms of Use（访问 2026-08-13）：在适用法律允许范围内，用户与 OpenAI 之间由用户
  拥有 Output；同一条款同时说明 Output 可能不唯一，用户负责使用与权利审查：
  <https://openai.com/policies/terms-of-use/>。
- 本项目准入结论：允许在本仓 demo 与后续产品投影中使用；对外发行前仍须由 owner 复核当时条款、
  画面相似性与平台/商店要求。不得把本清单转述成广泛、永久或排他的第三方版权担保。

## 2. 逐件不可变清单

所有 SHA-256 都是文件内容 digest。`raw blob` / `runtime blob` 是 Git object ID；可变 branch alias 不作
来源。三个 runtime 产物均为 1280×720 RGB PNG，目标窗口 640×360 时按 2×源使用。

| profile | canonical consumer | raw source commit / blob | raw bytes / SHA-256 | runtime source commit / blob | runtime bytes / SHA-256 |
|---|---|---|---|---|---|
| `qinghe_town` | `tile.qinghe.town` 的派生 vignette 背景 | `8e855552711bff40582a0f3f59218064a2a929e1` / `a2efa712220c451fb9c879f517b35405fb3de367` | 2,757,359 / `2dce75e8d36469d891a10879e0b306ed61ee06aa7a7b9015ce3956a24581e288` | `d5391e82e09466386f13b2ea9b44661763e08f87` / `23847f66eb98687c8d3d3af5d26bb38afb434154` | 1,682,647 / `d7f241aea7929a50a75c0fb863644f2c9e9847d9c5606fad3741d5dc0e49085e` |
| `bamboo_path` | `tile.qinghe.bamboo_road` 的派生 vignette 背景 | `6092be7ba1ca23f09420e95b1af52db653dba26f` / `63f6aa383f9fb2b9f8aab6bbbf7a43b4b501666f` | 2,674,470 / `604158d90caff3ae6668ca3cc3aac8c163d3c09c5cdd7e4e71961a2cc4d5295b` | `d5391e82e09466386f13b2ea9b44661763e08f87` / `ea5fd397db72a574609cf506d3331ab24d29cc62` | 1,690,283 / `193d9f6d8fc484871343f908efd139c2395a09d25e3da92b52da5c1fd10769f7` |
| `ruined_temple` | `tile.qinghe.ruined_temple` 的派生 vignette 背景 | `6092be7ba1ca23f09420e95b1af52db653dba26f` / `86e14960013f69c9c948fd75f62808d65b12f2fa` | 2,650,695 / `1084d8f31161e286aca4b66adf1d421fa95e03fe4d9adc6f56d5c1a4f90a60e3` | `d5391e82e09466386f13b2ea9b44661763e08f87` / `d612044db87f56076061f09ecfc49df36de27348` | 1,620,101 / `7f2ec88f64a043a82e618d48fe721fe54ade2f98f0b5ffa629c6031abdf091de` |

仓库入口：

- raw：`art/backdrops/raw/{qinghe_town,bamboo_path,ruined_temple}.png`
- runtime：`godot/labs/skeleton_lab/assets/backdrops/{qinghe_town,bamboo_path,ruined_temple}.png`
- 确定性派生工具：source commit `d5391e82e09466386f13b2ea9b44661763e08f87`，
  `tools/slice_backdrops.py` blob `82515dec32b7f7a4ae6406d224b32eb84a2d6a70`，SHA-256
  `c4d78c6501e81480d2e8f4e29446cc5fe4be3f6b0dc6d1745de222c2b0e81edf`。

## 3. 重放与验证

最后验证输入 commit 为 `04de5f1e5651381f4d65ac32b7fb31bfaf0bbe44`，验证目标基线为
`e819f2531f05537462f49c653f96606126ec1ba9`。在 detached source worktree 上以 Python 3.14.3、
Pillow 12.1.1 运行 `python tools/slice_backdrops.py`，三张 runtime 输出与上表 SHA-256 逐字一致；
脚本执行后 source worktree 仍 clean，证明同输入的派生可重放。

消费前必须同时验证：

1. raw 与 runtime digest 都匹配本表；任一漂移即 quarantine，不自动接受“看起来一样”的替换图；
2. runtime PNG 是 RGB、1280×720；Godot 导入成功且没有图片解码错误；
3. `TileDisplayFacts` 只选择 profile，不让图片反推 canonical terrain、POI、人口或遭遇；
4. unknown / rough 可见度不得因背景图泄露隐藏 POI、敌人、掉落或随机遭遇；
5. 截图与录屏须绑定产品 commit、StateHash 与真实 UI 路径；synthetic fixture 必须显式标注。

## 4. 明确不授权

- 不授权 local map、碰撞、局部寻路、NPC 日程、商铺开闭、资源节点或可破坏障碍物机制；
- 不把装饰性行人/竹影/香火动画写入 reducer、save 或 WorldState；
- 不凭图片新增 tile / POI / NPC / faction / biome ID；
- 不从 Lore draft/proposal 猜出玩家可见事实；只有已准入的 player-safe projection 能驱动画面；
- 不整分支合并 `codex/board-art-pb`，后续 portrait/sprite/banner/audio 各自追加逐件记录与 digest。

## 5. 战斗角色、姿态与横幅（presentation stride 12）

下列文件从经审计的 detached source `04de5f1e5651381f4d65ac32b7fb31bfaf0bbe44` 逐件复制；
没有整分支 merge，也没有复制 `.import`。权利边界、生成渠道与发布前复核要求与 §1 相同。
肖像只作缺少 sprite 时的 graceful fallback；姿态名是 presentation cue，不是 canonical 战斗状态。

| kind | files | source Git blobs | runtime SHA-256（按 files 顺序） |
|---|---|---|---|
| portraits | `bailian_crossbow`, `bailian_thug`, `bailian_veteran`, `chen_yu`, `jingang_zunzhe` | `f03243ac`, `638c3dc1`, `04a57360`, `6f33f8bf`, `5bb88c90` | `ccb10f5a`, `8fabd427`, `d9dd644f`, `20d58836`, `ee94baef` |
| `bailian_crossbow` sprites | idle / attack / down / hit | `d1466373`, `c92ca92d`, `e762434f`, `39f0876b` | `f190e159`, `59e25bfb`, `d5b19793`, `3df9850f` |
| `bailian_thug` sprites | idle / attack / down / hit | `658fc6b2`, `1b80b555`, `60f90173`, `3454aa1a` | `35cea1c4`, `c671e318`, `7942616f`, `7c93c59c` |
| `bailian_veteran` sprites | idle / attack / down / hit | `daaabe17`, `38403c30`, `01d5915d`, `89b9da88` | `c398ba77`, `fdff7968`, `24f8dca2`, `04d69626` |
| `chen_yu` sprites | idle / attack / down / hit | `26666a22`, `5d96cf71`, `62a2b106`, `dbfbb814` | `ff5803fc`, `45b8a368`, `8653b8f4`, `e495d9c6` |
| `jingang_zunzhe` sprites | idle / attack / down / hit | `d843e525`, `7e730288`, `ca3ac103`, `49d6f8f4` | `c1e6d826`, `f208383f`, `bd02848a`, `7576396c` |
| banners | `victory`, `defeat` | `57f6a224`, `1ba38f6d` | `efa06b3b`, `a682bbc6` |

表内 SHA-256 为 64 位 digest 的前 8 位，完整 digest 可用
`Get-FileHash -Algorithm SHA256 godot/labs/skeleton_lab/assets/{portraits,sprites,banners}/*.png`
重算；source Git blob 前缀在该 commit 内唯一。准入测试必须确认：未知角色退化为色卡而非借用错误外观；
`move` 事件没有格坐标时只播抽象提示；只有严格 BattleReport 的真实 `death`/终态结算才允许倒地姿态。

竹林道遭遇与 `topology.arena.narrow_alley` 可复用 `bamboo_path.png` 作**氛围底图**；这不是
TacticalMapSpec 几何、掩体、碰撞或可破坏障碍物。三份 `pareto_boss_*` 遭遇明确映射到
`ruined_temple.png`，避免仅凭共用 `standoff` topology 把 boss 画进竹林；其它已知 topology 只能走
审计过的 fallback。映射只在 `SkeletonBattleScreen` 表现层，严格回放
仍以同一份 BattleReport 为唯一事件/血量/结果来源。`test_skeleton_battle_presentation.gd` 对产品场景、
关键资产完整 SHA-256、未知角色 fallback、结果揭示时机与 640×360 Back 同时落钉。
