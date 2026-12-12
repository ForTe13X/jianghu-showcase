# SE2-PORT-VIS：M6a 玩家路径视觉交付回执

日期：2026-08-12

基线：`dd10baeabc04e6e54db69b868ce66123704e1b4a`

验证 source：`bf83c76d98c3e7b8ec247b5493722fdca0562c7d`

source tree：`b89c86e2d8a1d4db12dcc14fe43ad81ef9205118`

工具：Godot `4.6.2.stable.official.71f334935`；Python `3.14.3`；ffmpeg `8.1.2`

## 结论

M6a 现在有一套可提交、可重放、从玩家视角读取的产品参照：四张 640×360 原始 framebuffer 与一支
30 帧、4 fps、1280×720（2× 最近邻）的 GIF。GIF 在**同一进程**挂载真实 `SkeletonMain`，先展示
地点/气血/温饱，再给 production Button 真实焦点并发送一次 `ui_accept`；随后 Main 从 authoritative
state/catalog 重报价，九腿一次 Reducer apply，成功后持久化、重建世界屏并由 `SaveManager.load_latest`
重载出同一 StateHash。它不是逐张拼出“像是成交”的故事板。

结构化结果：

- intent 恰一次：`liquidate + item.consumable.duyao_fen`；
- `coin 0→1`、owned `1→0`、wanted points `0→20`、当前地 law heat `0→500`；
- receipt crime instance `crime#000001`；
- pre StateHash `03f9f537f699120f67c5a38079f2236821958ef9274c9fb52417f4211e72abf1`；
- post / reload StateHash 都为 `e0c897bf192dd99bc5632214edc4207d96bbbc955888bb5b0f316f2cdf608d0f`；
- 非空 RNG cursors 逐位未变；producer 继续 idle 到 engine frame 90，渲染/延迟释放没有改 state。

## 媒体与 digest

| 产物 | bytes | SHA-256 | 画面职责 |
|---|---:|---|---|
| `reports/demo/m6a_liquidation.gif` | 106882 | `99aebbdd7fab1a632722d439b78adffab554a7a6eab360f3da9212181bda2793` | 顶部建立 → 聚焦决策 → 真实提交 → 回顶 → 回执 |
| `reports/shots/se2_m6a_enabled.png` | 12804 | `951155c7472e2a1dfebdf6d3e085a3258d69406992dfe0278925d0945941e504` | enabled，完整收益/罪值/热度与 Back |
| `reports/shots/se2_m6a_hp0.png` | 12791 | `798265e787ec75da286c1d749b3720f5874bdc0fa90fed69a568c74214a2ac8d` | HP0 gate 的“力竭，无法出手”文案 |
| `reports/shots/se2_m6a_equipped.png` | 14011 | `c6208b90ee2cc219c5d10986306c041b22ddd579dfb44a66d8210fbff28628f5` | 装备末件与“身上占用，无余件”同屏 |
| `reports/shots/se2_m6a_receipt.png` | 13710 | `f06946ccb21e0d5123581b2a2cd84669845a4af62f7787d5552a497b3346e07c` | 行囊 0、钱 1、committed receipt 与 Back |

source producer SHA-256：`0c50956fba66a3d348fa6b5ceea0dee8b8791684e4d62063e57546148d8d4afb`；
GIF driver SHA-256：`9eaea8ede9d33a8437f4f723a0d9cbf48f4ba652de2977dbb136866a6f0258c0`；
driver test SHA-256：`e9d3b65d753be88697cfae1633ef077ef13ee4e94a9f43a17bde2bf9bc3992cc`。

`python tools/make_demo_gif.py --demo m6a_liquidation --verify` 用两个 fresh frame/save 目录重放：
30 张帧逐字节 digest `e4ea5a48b76d7ecec08a0fd76be3b58e8e6c1100e5b36be9404db1024ee291d5`，
结构摘要相同，两个 ffmpeg 输出 GIF 逐字节相同。driver 对非零 exit、30 秒超时、native crash marker、
缺帧/错序、空 PNG、非 640×360、aftermath 漂移、reload hash 漂移、任一重放帧变化都 fail closed。

## 精确复验

```powershell
python -m unittest tools.tests.test_make_demo_gif
python tools/make_demo_gif.py --demo m6a_liquidation --verify
godot --path godot -s res://labs/skeleton_lab/sim/m6a_visual_probe.gd -- --case enabled --out "$PWD/reports/shots/se2_m6a_enabled.png"
godot --path godot -s res://labs/skeleton_lab/sim/m6a_visual_probe.gd -- --case hp0 --out "$PWD/reports/shots/se2_m6a_hp0.png"
godot --path godot -s res://labs/skeleton_lab/sim/m6a_visual_probe.gd -- --case equipped --out "$PWD/reports/shots/se2_m6a_equipped.png"
godot --path godot -s res://labs/skeleton_lab/sim/m6a_visual_probe.gd -- --case receipt --out "$PWD/reports/shots/se2_m6a_receipt.png"
```

四个 snapshot 命令均 exit 0、目标行完整落在 Scroll viewport、Back 可见且 framebuffer 为 640×360。
聚合验证还包括：

- `check_gd`：138 files / 0 failures；`check_rng`：136 / 0；`check_lab_boundary`：69 / 0；
- `check_content`：232 / 0；`check_project`：10 / 0；`check_docs`：0 drift；
- `check_status_freshness --threshold 0`：6 labs / 0 stale；相关 Python 门与 producer 共 278 tests green；
- Godot import exit 0；full GUT `2504/2504`、`29471` assertions、`150.254s`，exit 0。

ignored local full-GUT log SHA-256 为
`7003c0aea515bcaaa87811de57d0612656fc7cb4411286ea24b398c417b8ed87`；它只作本地完整性锚，
可复验面是上面的 immutable source + 精确命令，不冒充 CI attachment。

README lines 1–24 的 pre/post SHA-256 均为
`9916392cd714801054623a8c6c216345b88e40075667ce4e569523770f275280`；既有 `battle.gif`、
`pursuit.gif`、`world_decisions.gif` 相对基线零 diff。

## 诚实边界与 UX 风险

- 四态/GIF 的地点、初始持有与 HP 前提经 canonical Reducer/ledger helper 注入；它们证明 production
  投影、gate、input/executor/persist/redraw/reload，**不证明**从新档取得违禁物并走到黑市的完整世界线。
- 按下后 WorldScreen 正常重建并回顶；GIF 明确保留该 beat，随后才由 producer 为证据镜头滚到 receipt。
  这不声称产品会自动滚动。玩家可能漏看成交反馈是当前 P2 UX 风险，需真人门决定是否值得改。
- HP0 静态图钉“力竭，无法出手”的玩家可见原因；因数值行不在同一 scrolled frame，它不单独冒充
  “HP 数字也在这一帧”的证据。
- 原始 640×360 PNG 是同机视觉参照，不是跨 GPU/font golden；三名真人 10–15 分钟理解门尚未执行。
- 本棒未改 `.tscn`、scene node、玩法数值、ID/tag/schema/data、Lore、market/crime runtime；未触碰 README
  首屏 protected demo 或既有三支 GIF。

下一检查点：先让三名真人沿真实入口试玩并记录是否漏看 receipt；只有该问题稳定复现，再独立比较自动滚动、
顶部短反馈或保持现状。不要为让演示更顺而先改产品 scene。
