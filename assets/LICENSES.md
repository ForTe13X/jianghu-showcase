# 资产授权登记

> 每引入一份外部资产（字体/图/音频/素材包/AI 生成物）立即登记——零成本习惯，事后补极痛苦。

| 资产 | 来源 | 许可证 | 商用 | 引入日期 | 备注 |
|---|---|---|---|---|---|
| GUT 9.6.0 | github.com/bitwes/Gut | MIT | ✓ | 2026-07-03 | 单元测试框架（开发依赖，addons 不随游戏导出）。锁 9.6.0：9.7.0 起用 4.7-only API（AccessibilityServer），与钉死的 4.6.2 不兼容，见 ADR-0001 |
| Fusion Pixel Font 12px 等宽 zh_hans | github.com/TakWolf/fusion-pixel-font，release `2026.07.01` | **OFL-1.1** | ✓ | 2026-07-16 | 保留用于显式旧战报列，原文件与导入设置不变，见 **ADR-0006**。当前交互界面改用下述字体。落 `godot/assets/fonts/`（6.7 MiB）。**无保留字体名** → 可自由子集化且不必改名。`OFL.txt` + `LICENSES/{ark-pixel,cubic-11,galmuri}` 保留 |
| Noto Sans SC / Noto Serif SC variable | [Google Fonts upstream](https://github.com/google/fonts/tree/47d54ca1ebb14fd864695f1d39dc734f39017c33/ofl)，两家族目录 `notosanssc` / `notoserifsc` | **OFL-1.1** | ✓ | 2026-10-19 | 原字库未修改，完整来源与文件哈希见 `godot/assets/fonts/noto/README.md`；两份原始 OFL 随字体提交。Sans正文、Serif短标题，使用 Godot 字重资源；禁止隐式系统回落。概念图像素未作运行字体或素材 |
| 清河镇 / 竹林道 / 破庙场景底图（raw + 1280×720 派生图） | 用户自有 ChatGPT Pro 图像生成会话；逐件来源、hash、映射与非声明见 `AI_GENERATED_ASSETS.md` | OpenAI Terms of Use 的 Output 条款（访问 2026-08-13）；项目自用授权，发布前复核 | **发布前复核** | 2026-08-13 | 只准作为 `TileDisplayFacts` 的派生视觉层，不构成 canon、地形机制、NPC 人口/日程或可交互 local map；输出可能不唯一，且最终使用与第三方权利审查仍由项目负责 |
| 战斗肖像 / 全身姿态 / 胜败横幅 | 同上；从 `04de5f1` 逐件移植，完整分组、blob、digest 见 `AI_GENERATED_ASSETS.md` §5 | OpenAI Terms of Use 的 Output 条款（访问 2026-08-13）；项目自用授权，发布前复核 | **发布前复核** | 2026-08-13 | 只准作 BattleReport 的 derived presentation；姿态不构成 canonical 战斗状态，未知角色不得借用错误外观 |
| 程序合成 UI / 战斗提示音 | 本仓 `SkeletonPresentationAudio` 以确定性方波包络原创生成；无外部音频采样 | Project code license / owner-authored | ✓ | 2026-08-13 | 零 RNG、零持久化；只作确认、出行、回执、命中、胜负的瞬态反馈 |
| 守路人小舍 3D 外观模型与程序烘焙 PBR 贴图 | 项目原创 Blender 程序建模与材质；来源、文件 SHA-256 和保留证据见 `art/keeper_hut_model_v1/README.md` | Owner-authored project asset；未另授 MIT / CC0 | ✓ | 2026-10-21 | 仅清河东郊既有小舍的表现层。FLUX.2-klein-4B 图像只作材质方向参考，未采样、投射或打包其像素；模型权重不随包。Blender / 准备工具 / 模型权重的软件许可不等于资产许可。原 PixelLab 图片及其其他消费者和授权不变；碰撞、交互、世界状态独立。运行验证与最终美术验收另记 |
| 东郊连续 3D 环境、顶点色与地表烘焙 | 项目原创 Blender 程序建模、顶点色及噪声烘焙；来源与文件哈希见 `art/eastern_fields_model_v1/README.md` | Owner-authored project asset；未另授 MIT / CC0 | ✓ | 2026-10-21 | 田地、驿院、河道、桥与树木的共享表现层；概念图只作规划，未采样／投射其像素。内嵌 JPEG 为原创地表 PNG 的导出派生图。小舍预览不进入此 GLB，沿用原模型及独立权利记录。软件许可不等于资产许可；世界事实、碰撞及交互另由来源接口拥有 |

### Fusion Pixel 的上游（缝合字体，授权链已核）

它由 7 个上游合并而成，故其 OFL-1.1 是否成立取决于上游是否兼容——已逐个核对：方舟像素 / 美績点陣體 / 精品點陣體 7×7 / 精品點陣體 9×9 / 俐方體 11 號 / Galmuri 均为 **OFL-1.1**；美咲フォント（8px 日文汉字）为 unlicensed 但 OFL 兼容。上游许可原件随字体提交于 `godot/assets/fonts/LICENSES/`。

### 评估过但未采用（留档，避免重复调研）

| 候选 | 否决理由 |
|---|---|
| **Zpix / 最像素** | **非 OFL**：个人/教育免费，单个商业产品 USD $1,000（¥7,000）；且条款明文禁止「修改、反编译、转换、拆分等反向操作」→ 连子集化都被禁 |
| **Ark Pixel / 方舟像素** | OFL-1.1 干净，但上游自述「仍然缺少大量汉字」——缺字正是要解决的问题本身（它已作为 Fusion Pixel 的上游被间接采用） |
