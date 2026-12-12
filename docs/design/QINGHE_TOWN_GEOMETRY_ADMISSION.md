# 清河镇步行几何的来源与消费者准入

2026-09-11，A168。范围为现有 PR #30 的单一清河镇步行几何。依据 ADR-0015 与 skeleton CONTRACT；本记录不扩大地图、素材或玩法权限。本记录限定候选的来源与消费者；独立审查、当前运行证据与最终采用/交付状态由[本批最终记录](D:/Documents/Dev/Jianghu-outputs/qinghe-a168-pr30-cleanup-20260911/FINAL.json)分别记录，未通过前禁止合并。

## 来源、权利与采用边界

可复核源为 `D:/Documents/Dev/living-town` 的提交 `dff3656a0b46b0f108f60abb6fa5ab7b1b5068b7`，tree `64fc6b08bf9c92add51f4eeb589464610297cb6c`。源提交的 author/committer 均记录为 Codex <codex@openai.com>（2026-08-20T18:24:16+08:00），LICENSE 版权人为 Yang Peng；两者分别登记，不推定生成模型或未恢复 PNG 的作者。本轮实际读取 MapTileLab 的 scene、renderer、model、labs README 与 LICENSE；逐文件完整 Git blob、SHA256 和字节数见[来源核验](D:/Documents/Dev/Jianghu-outputs/qinghe-a168-pr30-cleanup-20260911/SOURCE_ADMISSION_R2.json)。来源的 MIT 文本针对代码，字体、图像与扩展有各自条款；本次没有将任何源代码、测试、坐标、图像或资产复制入 Jianghu，不据此为既有 Jianghu 美术补造许可。

2026-08-28 的[portability packet](D:/Documents/Dev/Jianghu-design-outputs/QINGHE-DENSE-TOWN-PORTABILITY-20260828/README.md)六个成员已按原 SHA256SUMS 逐一核对。它仅提供历史概念采用与拒绝记录，原 640×360 投影范围不升级为本次 1536×896 几何验收。旧 world/local PNG 本轮未恢复、未实看，也不作为本次准入证据。

采用的是来源中“当前世界 tile 与本地地点同时可读”“明确门槛”“进入后揭示当前建筑屋顶”的观念。来源 README 明确没有多楼层地点；楼梯、双层及相应碰撞/焦点切换来自 Jianghu 自身现有合同与独立布局，不归因于该来源。全部以 Jianghu 原有显示文案、单向 DTO/intent 与新编的固定几何实现。拒绝来源的 hex/generated world/local map、A*、资源/风险/loot/caravan 状态及整批移植；来源的演示和测试不证明 Jianghu 行为。

## 明确消费者与完整布局

消费者为 `SkeletonQingheTownScreen` 与 `QingheTownLayout`。完整布局文件为 `godot/labs/skeleton_lab/screens/qinghe_town/qinghe_town_layout.gd`，Git blob `c9970f6e958a1ce6ebc199bb030dd2d632d647de`，10392 字节，SHA256 `059e9104632c2b45dd7f9cf5a9df1c17d984230162c3b61b9d1f1cffd87b8013`。它与原 PR30 的布局逐字节相同；没有从来源图片推算碰撞或坐标。移动验证实现及其单独 SHA256 见来源核验。

地图固定 96×56 格、每格 16 像素，总计 1536×896；viewport 为 640×360。起点格(2,28)，连续相机路线通往(75,36)，路口(52,28)，既有切磋位置(66,29)。九个 ROAD_RECTS、全部墙格、partition、八名室内 NPC 与六个室外装饰锚点均以完整布局文件为准；装饰没有交互资格。几何不是新 ID registry 或通用生成器。

| 建筑 | footprint(x,y,w,h)，单位格 | 门格 | 楼梯格 | 楼层 |
|---|---|---|---|---|
| 云裳布庄 | (8,5,13,14) | (14,18) | (19,7) | 1、2 |
| 回春堂 | (27,5,13,14) | (33,18) | 无 | 1 |
| 东门茶棚 | (46,4,15,15) | (53,18) | 无 | 1 |
| 四海客栈 | (10,36,15,15) | (17,36) | (23,48) | 1、2 |
| 驿站 | (34,36,15,14) | (41,36) | 无 | 1 |
| 六扇门 | (68,36,16,15) | (75,36) | 无 | 1 |

八名室内投影沿用原有词汇：刘芸娘、林晚、阿禾、沈说书、梁四海、宋嫂、赵驿丞与陆青；身份与显示文案仍由现有合同/表控制，不新增 canon。相机按瞬态坐标显示连续街区，CanvasLayer HUD 保持原生屏幕位置；当前地点/楼层只读同一 projection，进入和上下楼同步更新碰撞、可见与焦点集合。

## 验证与停止条件

问题是：这份独立固定布局能否落实上述两尺度可读性，同时守住原有 simulation 和素材边界？必须核对六门可达、八个楼层平面 BFS、两组楼梯正反向、同层 NPC、连续相机路线、非法/异地/活动 projection 拒绝、穿墙和越界事务回滚、Main/save/reducer/RNG 不变，以及真实 Godot 原生多帧工程证据。A168新增的小数端点二次舍入、超大坐标转整数回绕及活动 projection 三组反例属于既有移动验证的修复。

任何来源不可读、完整布局摘要不符、独立复核失败、当前运行证据缺失或上述回归失败，都禁止采用/合并。不能用旧 D1 的 PASS 补足本次缺口。现有美术仍为工程候选；来源像素采用、时代/材质质量、生活日程、完整 caravan 返回、定向暴力、polished presentation 与 Human Acceptance 不由本准入升级。
