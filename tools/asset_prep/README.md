# 离线资产准备与校准渲染

依据 [2026-10-19 可行性评估](E:/Jianghu/design_review/pixelartistry_feasibility_20261019/README.md)，先实现自有模型的共同尺度四视图规划与文件来源检查。此目录是独立 Python 工具；不导入游戏，不改变运行资产、世界、存档或 RNG。

新写的准备工具使用本目录 [MIT 许可](LICENSE)。镜头规划与记录检查只依赖 Python 标准库；第二阶段渲染适配器在 Blender 自带 Python 中运行。这个许可不覆盖外部输入、其他制作软件或模型权重。此阶段不下载、不装载生成权重。

另有独立、可选的 [Klein4B 离线图像前端](KLEIN_FRONTEND.md)：使用显式模型／后端记录与缓存目录，单张参考编辑保持原宽高比，只产出待审视觉候选。它不扩大既有 procedural-stage 来源检查器的模型拒绝边界；权重、环境及实际推理证据均在仓库外记录。

## 四视图规划

从仓库根运行，Python 3.10+：

```powershell
python -m tools.asset_prep.camera_plan --asset-id stone_lamp --source E:/Jianghu/art_source/stone_lamp.blend --bounds -1 -1 0 1 1 3 --out E:/Jianghu/art_candidates/stone_lamp/camera_plan.json
```

示例路径需换成真实文件；输出父目录必须已存在。包围盒为示例数值，**不是已检查的模型数据**。源模型应已按 Z 向上、正面朝 -Y 放置；工具不会猜朝向、读取网格或修改源文件。

规划固定为 1024²、水平 FOV20° 的透视正／左／背／右镜头。相机采用 Blender/NeRF 的 camera-to-world：相机 -Z 为前，+Y 为上。模型统一居中并缩放一次，以透视投影检查全部包围盒角点；四视图保留相同比例，不分别裁框。计划记录源文件与本工具 SHA256、原始包围盒、统一变换、相机矩阵及投影范围。旧输出禁止覆盖。

相机约定参考 [Pixal3D 多视图输入](https://github.com/TencentARC/Pixal3D/blob/f7cf38429b0bd264f1995f0f8743a88b1c728b94/inference_mv.py)与[实际 Comfy 条件节点](https://github.com/Comfy-Org/ComfyUI/blob/b1a247c9cf9dbfda4b2c0a0c1d50950667eeaa0c/comfy_extras/nodes_trellis2.py)。这里独立实现几何规划，未复制其推理代码或装载依赖。生成模型输入的透视镜头与游戏方正、正交的 2.5D 镜头分别验收。

`PLANNED_NOT_RENDERED` 只表示生成了规划 JSON。它不证明包围盒与真实网格一致、不存在背面缺陷，也不证明已经得到四张图或通过 Pixal 推理。下列 Blender 适配器已实现从副本实测包围盒并渲染校准四视图；游戏目标视角、门与碰撞交互另行验收。

### Blender 四视图适配器（第二阶段）

`blender_views.py` 在调用者独占管理的全新后台 Blender 进程中执行；普通 Python 导入／输入测试不需要 `bpy`。示例名称和路径必须换成计划所指向文件里的真实场景／网格：

```powershell
blender --background --factory-startup --disable-autoexec --python-exit-code 1 --python tools/asset_prep/blender_views.py -- --plan E:/Jianghu/art_candidates/stone_lamp/camera_plan.json --scene BakedLamp --meshes LampMesh --out E:/Jianghu/art_candidates/stone_lamp/views_v1
```

适配器重新校验源文件／规划器哈希与完整共同尺度计划，附加指定场景，只选显式列出的可见静态网格，从评估后世界顶点实测包围盒（绝对容差`0.0001`来源单位）。新渲染场景使用相同归一化矩阵及四个 FOV20 镜头，1024²透明 RGBA、固定中性世界与两盏面光。材质限活动输出实际使用的已打包静态图片、UV、切线法线与 Principled PBR；外部图、活动对象／Generated坐标、组节点、动画、实例、约束和修改器需另做显式适配，不静默猜测。未连接的旧节点不影响准入。

原 `.blend`、门、锚点与游戏文件不保存／改写。已有输出拒绝覆盖；开始实际 Blender 阶段后的失败和部分结果保留在新目录。`receipt.json`记录实测包围盒、矩阵、渲染设置、图片哈希、运行 Blender 与制作器身份及输入闭合。`RENDERED_FOUR_VIEWS_NOT_REVIEWED`只表示四次渲染完成、PNG头符合尺寸与RGBA要求；不是完整图片解码、画面质量、模型推理、Godot准入或许可审阅，进程关闭仍由调用者监督。游戏方正2.5D镜头另行检查。[Blender评估网格API](https://docs.blender.org/api/current/bpy.types.BlendDataMeshes.html)

### 实际小舍试验（2026-10-20）

[监督执行与完整PNG解码](E:/Jianghu/validation/permissive_camera_render_20261020_v1/actual_keeper_v1/receipt.json)已关闭通过：Blender5.2.2 EEVEE载入固定烘焙源，五个显式网格／124,340三角面，实测包围盒与计划最大差值0。四张1024² RGBA为同一模型的[正](E:/Jianghu/design_review/pixelartistry_feasibility_20261019/keeper_calibrated_views_v1/front.png)／[左](E:/Jianghu/design_review/pixelartistry_feasibility_20261019/keeper_calibrated_views_v1/left.png)／[背](E:/Jianghu/design_review/pixelartistry_feasibility_20261019/keeper_calibrated_views_v1/back.png)／[右](E:/Jianghu/design_review/pixelartistry_feasibility_20261019/keeper_calibrated_views_v1/right.png)，均完整解码、透明边缘无裁切；原件与制作输入哈希不变。Root[逐张查看](E:/Jianghu/validation/permissive_camera_render_20261020_v1/root_four_view_visual_review_v1.json)，记录侧墙色带与背墙单调等待改进项。两条`use_nodes`弃用提示保留在stderr，没有静音或声称零诊断。

这次证明适配器对该烘焙源可执行，不是源程序材质与GLB匹配侧背面对照、材质A/B、模型推理、游戏192×176尺寸、Godot准入、性能或最终美术验收。原旧比较checkpoint缺少记录场景的[实际失败](E:/Jianghu/design_review/field_granary_model_20261019_v1/mcp_matched_multiview_20261020_v1/ACTUAL_APPEND_FAILURE_V1.json)另行保留，不能借这四张图宣称已修复它。

## 来源与许可记录检查

`asset_manifest.py` 校验一个制作步骤的源文件、制作器、JSON 配置和输出文件的 SHA256／字节数，以及分别对应输入和代码的人工权利审阅记录。具体格式与调用见 [MANIFEST.md](MANIFEST.md)。它拒绝未知权利、错误文件记录、路径越界、重复字段及本阶段的模型组件。

检查器不会解读许可证、检查审阅人的授权或从文件内容推断完整依赖。`PASS_OFFLINE_MANIFEST_GATES_ONLY` 仅表示记录与真实文件相符，不能作为商业许可、已执行制作、美术质量或游戏准入证明。生成一份镜头 JSON 时，`closed` 可以描述该 JSON 文件已产出，不能将它描述成已渲染四视图。

## 许可替换次序

1. 自有几何／程序化材质和 Blender 渲染、烘焙先行。Blender 软件的 GPL 与自有输出的权利分开处理，见[官方说明](https://docs.blender.org/manual/en/4.0/getting_started/about/license.html)。
2. 图像前端首试 Apache-2.0 的 FLUX.2 Klein 4B；Qwen-Image-Edit-2511 可作较重的参考编辑比较。它们是独立后续试验，不是已安装的依赖；完整固定版本与条款见[替代研究](E:/Jianghu/design_review/pixelartistry_feasibility_20261019/PERMISSIVE_GENERATION_REPLACEMENTS_V1.md)。
3. 网格生成另行选择与验收。若优先严格宽松许可，可比较 TripoSR 的单图草模路径；它不等价于 Pixal 多视图／PBR。DINOv3 是免版税自定义许可，NAF 为 Apache-2.0，详见[编码器核查](E:/Jianghu/design_review/pixelartistry_feasibility_20261019/PIXAL_ENCODER_LICENSE_RESOLUTION_V1.md)。不同底模／编码器通常需要不同工作流，不能将现有 9B LoRA 直接接到 4B 模型后声称可用。

当前 UltraTex 的受限 9B 底模及 Qwen-Image 2.1 ResearchLicense 均未进入本工具。Pixal 的 DINOv3 第三方许可需要单独保留；本目录没有将它重标为 MIT。

## 验证

```text
python -m unittest tools.tests.test_asset_camera_plan tools.tests.test_asset_manifest -v
python -m unittest tools.tests.test_asset_blender_views -v
```

这是离线数学与 CLI 检查，含非对称／平面／偏移包围盒、透视深度、共同尺度、无效输入、源文件记录与旧输出保护。Blender 渲染、材质烘焙、生成推理、显存／速度、Godot 接入及视觉验收均未由这些测试执行。
