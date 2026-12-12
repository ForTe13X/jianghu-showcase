# 清河美术当前交付入口 A72

## 当前适用边界（A196，2026-09-13）

A196独立整合原PR66自身七文档/一提交；输入main `ad905cd3eef2532964b2a42afc0c630782277ae8` / tree `8e912ce1ddbc5b53bca51d71c7cecb56527a40e4`。PR96已于2026-09-13T02:20:49Z采用原65，原65于02:23:00Z关闭。保留原A72入口38行及A71/A72源与审查pin；两份现行手册正文和A165限制不回退，原66三处手册新文另存日期历史。实际采用和原66处置以A196 DELIVERED.json为准，不预先声称合并。

A71/A72限定源采用与旧40×40六HUD Ready仅属2026-09-07历史；本轮不安装源图、重跑封包或发制作租约，不以hash完整性继承视觉/权利批准。当前layout、精确消费者、完整source/rights/catalog、A165 HOLD/sourcefalse、空production pin/A1保持；A38.2冻结合同/detached validator已在main，50/57与分离22/100及未来72/157不混同。PR51原640×360 PNG普通多帧、视觉/Human仍NOT_RUN，PR52依赖未入main的51详情API。

## 原A72全文（2026-09-07历史；非当前租约）

# 清河美术当前交付入口 A72

2026-09-07。基线A70 `0df163aea680b19c0ffab330ecff48924d204337` / tree `99732ee4dc89bda025df368f0d38cde5f3f1be10`。本入口更新真实交付状态，沿用[方向手册](FOUR_GAME_ART_SYNTHESIS.md)、[执行手册](FOUR_GAME_ART_EXECUTION_CHECKLIST.md)与[A70完整源清单和消费者矩阵](QINGHE_ART_DELIVERY_STATUS_A70.md)。实际派发以[EXEC_PLAN](../EXEC_PLAN.md)顶部为准。

## 当前源交付

| 项目 | 已验证结果 | 范围 |
|---|---|---|
| A69茶棚 | 六原稿派生三张256×256源PNG，像素与独立审查已封存。 | 三个建筑源输入；不是整镇或完整包。 |
| A71六地形 | terrain/road/water/wall/door/interior，32×32RGBA、16×16内容、零RGBA外边。独立源与视觉审查通过；R1降低道路接缝对比，保留其余五图。 | 源限定采用；水/墙/门/室内仍是未放置样本。 |
| A72八生活图标 | 已完成源限定采用。A72 八个原生生活图标及独立 source REFUTE、原始尺度视觉复核已完成源限定采用；该批作者和源审查租约 STOP。 | 同一A17源消费者；不实现生活或buff玩法，不补齐完整目录。 |

A71源根 `D:/Documents/Dev/Jianghu-outputs/qinghe-a71-r1-six-terrain-source-20260907/`；OUTPUT_MANIFEST SHA256 `662a81c6737a3e715bd6049c7bacaac92b64b3a84b40a95bc754ed361c0702ad`，197成员、350566字节。源REFUTE `05f072b05c6a9912617f6686c7e9b06d5430dc2bd2aabfe9b02ce4c9d2ce7db3`；视觉 `df01633d720a30b749bbc2440415dd163f8fdb99c529b38870a1081b380a2d94`。采用记录在 `D:/Documents/Dev/Jianghu-outputs/qinghe-a71-coordinator-20260907/FINAL_ADOPTION.json`；所有A71执行租约STOP。保留V1与修订历史，不重开六地形制作。

### A72 八图的精确范围

顺序为clothing、food、rest、travel、buy、sell、hp_recovery、buff；每图32×32RGBA，所有可见像素位于`[8,8,16,16]`，外部零RGBA，内部可以留透明孔洞。源输入交给当前完整Town源装配器，再由 `A17_QINGHE_TOWN_RUNTIME_ART_INTEGRATOR` 消费，将来用于Town/Journal现有生活动作。买卖、恢复与增益需在原始尺度区分，不能只用色差蒙混。

源根 `D:/Documents/Dev/Jianghu-outputs/qinghe-a72-r1-eight-life-icon-source-20260907`，OUTPUT_MANIFEST SHA256 `5ac7aeafdcac26c5d9e9c93ab8eeab20f76b14ef46c95ed320442a41be591204`，458成员、1852270字节。独立源REFUTE manifest `8d69b5144b296dc786f6a914f83bc8d3c931ab8800a885970503b0d61e24d128`；原始尺度视觉审查 manifest `4a715b4ad9581fcde6586d792fa6df6760547f06a5f785687cbebb07c747f903`。R1只修改恢复瓶徽记内23个原生像素，将菱形包围标记改为清晰的直角十字；其余七张PNG、瓶形透明轮廓、徽记外像素、调色板和导出器保持一致。独立原始尺度复核关闭V1-P2-01。root源限定采用记录 `D:/Documents/Dev/Jianghu-outputs/qinghe-a72-coordinator-20260907/SOURCE_ADOPTION.json`。

旧A16S八张64×64源图均已定位并核对26399字节，只是明确标注的方向/语义参考；本任务不准静默缩小或裁切旧图。源作者需提供原创可复演recipe、精确输入与逐图来源、两次空目录重放和实际反例；独立source REFUTE与原始尺度视觉审查各自验收。历史food/rest/travel局部来源审查不能覆盖其他兄弟图或新图。

## Current / Ready / Following

- Current：A71 R1六张原生地形源已限定采用，独立源与原始尺度视觉审查通过；道路接缝P2已关闭。源manifest `662a81c6737a3e715bd6049c7bacaac92b64b3a84b40a95bc754ed361c0702ad`，197成员。 A72 八个原生生活图标及独立 source REFUTE、原始尺度视觉复核已完成源限定采用；该批作者和源审查租约 STOP。 root单独同步七份共享文档，源与文档审查相互独立；最终发布和STOP以A72 HANDOFF为准。
- Ready：下一有限源任务为六个现行40×40 HUD状态（normal/focus/pressed/disabled/danger/success），24×24内容与既定nine-patch边距不变；旧96×32面板不能直接替代。 必须消费最终封包后重新验证基线/所有者/新目录，说明文字不自动启动任务。
- Following：角色身份/32×48适配与完整方向动画来源、建筑材质一致性和全源权利。旧源存在性/有限几何适配不能充当当前视觉或权利通过。
- Separate：战斗HUD/双方头像、陈羽阿禾身份矩阵及茶棚材质矩阵继续按[A70命名消费者和预期路径](QINGHE_ART_DELIVERY_STATUS_A70.md)单独派发；不计入50/57，暂无新交付。

## 仍需关注的美术与运行时边界

地形R1只是让石面先于细接缝被看到，16px重复几何仍在。明亮矩形地面与旧地面的接合边界、外围旧方格路与旧NPC依然不统一。A69建筑源、A66演员/遮挡/镜头控制保持原样，门口角色重叠和北侧屋顶裁切未解决。源合成图不是实机截图，也不是完整城镇风格验收。

完整50PNG/57bindings的source/rights/catalog仍未闭合，A17 production pin为空、A1 loader未实现。A38.2分离22/100与未来72/157仍独立；局部源采用不释放运行时。整体美术NOT_ESTABLISHED，Human NOT_RUN。 只有完整候选与有序源闭包、独立全源视觉/权利审查、root采用和完整catalog之后，才能另立Town/Journal运行时实现。之后还需真实Town移动→入口→普通NPC→同一自动战斗→后果→返回→保存/冷读档，以及商队生活、音画与Human证据。A64旧测试/实机本批没有重跑；历史A61源图HOLD不变。

## 精确交接

A72源决定为 `D:/Documents/Dev/Jianghu-outputs/qinghe-a72-coordinator-20260907/SOURCE_ADOPTION.json`；七份文档候选、独立REFUTE、Git/WIP复核、最终SHA/tree/PR与执行STOP在同根 `HANDOFF.md`、`FINAL_ADOPTION.json`。只有对应文件封存并核对后才可宣称完成；空PR检查和评审不是CI或批准。源图保留在独立输出目录，此Git变更不安装任何新资源。
