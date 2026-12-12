# 清河统一美术方向图 v1

## 当前适用边界（A195，2026-09-13）

A195完整采用原PR65十路径的历史美术入口与参考内容；输入main `ad9c35b7a7f3be4bc04a777654e9fc28b93353c6` / tree `bbaf4f1f76c6f591c217d313b68fe66a5033eddd`。A194已实际合并PR95并关闭原64。两手册同步既有PR87 `69ceefbfbb6c9591723312e84be0a2b74ceb4583` 的后续标准及A165 HOLD/sourcefalse；原A70被修订段落另存历史，原方向PNG/prompt逐字节保留。本范围已由PR96实际采用，独立审查与交付详情见当前EXEC_PLAN及A195 DELIVERED.json。

两手册此前未在main，本轮只选择87的这两个文档路径；历史A64/A60采用描述属于当时候选谱系，不能推断其运行时由本批进入main。当前layout ledger、精确消费者、完整source/rights/catalog、空production pin与A1停止线保持。A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不可混同；旧六地形Ready、A69源限定采用和输出目录不激活新租约。原生640×360 PNG普通多帧、视觉/Human仍NOT_RUN；本轮无Godot/像素生产或运行时改动。

## 原始A70记录（2026-09-07，全文保留）

# 清河统一美术方向图 v1

![清河街巷、茶棚与角色动作方向](qinghe-unified-direction-v1.png)

依据用户提供的四款参考，探索统一的场景材质、人物气质与动作辨识。配套执行规则见 [四款参考的统一美术方向](../../../docs/design/FOUR_GAME_ART_SYNTHESIS.md)。

A70 将原始方向图、提示词与手册一并纳入版本入口；图片和提示词保留原始字节。当前采用范围、待制作交付与消费者对应见 [美术交付入口](../../../docs/design/QINGHE_ART_DELIVERY_STATUS_A70.md)。下方观察保留为方向图当时的审查记录，不代表新一次运行时或整体品质验收。

## 生成与来源

- 工具：OpenAI 内置 `image_gen`；原创生成，无输入图片。
- 完整提示词：[PROMPT.txt](PROMPT.txt)。
- 本地原始输出：`C:/Users/admin/.codex/generated_images/01a073d6-3227-70a1-9c1b-6751b2a3e418/exec-ca91ea90-5e05-4dff-91e7-8da780c9a4f1.png`。
- 工作区文件：`qinghe-unified-direction-v1.png`，PNG RGB，1672×941，2,302,699 字节。
- SHA256：`670e0b5e879c9b10078277b7ec84ce206efa5abf08e2c28a8bac790b8fda8f6b`。
- 工作区图与生成源逐字节一致；未裁切、缩放或重新编码。
- 四款官方页面用于参考研究，链接及设计转化见指导文档；没有把参考截图或原作资产拼贴到图中。

## 看到了什么

街道、屋瓦、木构、茶器和衣装形成了统一材质关系；冷灰石路与暖木茶棚有区分。青玉衣色的旅人与布衣经营者有不同轮廓。主要步行区域连续，人物脚底和建筑落地关系可见。下方姿势研究和场景保持人物身份与颜色一致。

根代理和独立美术复核都实际查看了原图。此次可以采纳材质搭配、街巷疏密、人物服色与场景层次作为美术讨论参考；没有对游戏整体品质作通过判定。

## 仍需在资产和实机中解决

- 下方四姿势的手臂变化清楚，但支撑脚、肩腰和重心变化仍偏小；下一轮动作原画应加强这些区别。
- 石板缝与瓦片纹理较密，需在真实玩家尺度复查人物和入口是否仍突出。
- 金色弧线没有与受击者和真实接触点配对，尚不能证明命中反馈或动画节奏。
- 图是高分辨率概念板；没有验证 48×48 精灵帧、枢轴、像素网格或 640×360 玩家尺度，不直接切片进运行时。
- 茶棚与街道是空间气氛探索，未复刻现有清河地图坐标、建筑入口和家具占格。已有 A61 家具占格 HOLD 保持。
- 提示词要求六个色块，实际生成七个；色块仅是视觉研究，正式色彩规则以指导文档为准。

本图没有运行时界面、交互、存档或正常自动战斗证据。整体美术达标仍未建立，Human acceptance NOT_RUN。

## 本次实际查看的官方原图

- [龙胤人物与纸墨界面](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/3202030/b3ebfd03257392b8e2deb2eb58956c3e5b0c25b6/ss_b3ebfd03257392b8e2deb2eb58956c3e5b0c25b6.1920x1080.jpg)：人物立绘与信息层级。
- [逸剑码头](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/1876890/ss_b80857eaa572f17c0137005b4a8112408844df72.1920x1080.jpg)：水岸、石阶与街道的空间层次，按经营用途聚集的道具。
- [EXE 战斗](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/1798020/ss_32afc82e6f0cd0490cf0bc05e65c6fb1f952616a.1920x1080.jpg)：战格、脚影、弹体方向与接触形状。
- [侠客人物](https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/650760/ss_319c2f84c6f6acb4ada86cd5ed8e1173e96d4f9b.1920x1080.jpg)：发式、肩线、衣装、表情与持物的角色区别。

以上原图由独立美术复核实际解码查看；它们是研究证据链接，未下载进本资产包。
