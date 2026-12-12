# 四款参考融合：人物动作源

先读 [ART_DIRECTION.md](ART_DIRECTION.md)，再查看 [原生动画](preview/DIRECTIONAL_CYCLES_NATIVE_1x.png)、[逐帧总表](preview/ALL_FRAMES_NATIVE_1x.png) 与 [三背景轮廓检查](preview/THREE_BACKGROUNDS_NATIVE_1x.png)。PNG动画为APNG，需支持APNG的浏览器/查看器；不支持时查看八张timeline静态帧。

源文件是 `build_directional.py` 的整数像素绘图配方与 `source/` 的独立SVG；`frames/`为透明原生PNG。源条带只有本批idle/walk，不能代替现有完整生产atlas。`BINDINGS.json`保留既有atlas坐标，但新图没有沿用旧资源的内容hash或准入身份。

重新生成：`python -B -X utf8 build_directional.py`。封包后只能在副本生成；原包可用 `--check` 只读逐字节复现。使用Pillow，预览文字使用仓库Fusion Pixel中文字体（字体本体不复制进本包）。

本批只做可编辑原生源素材，没有修改游戏、模拟、存档、场景布局或runtime manifest。工程基线A54 HEAD `317a810f15dffd1a1e9f713fc30f674a9d537bc5`，tree `2e54844b6430fabdb45b703608609cf8da9c5691`，开工实测clean。

作者自检与独立REFUTE、原生视觉意见分开记录；不能从帧数、哈希或工程测试推断人类审美认可。A52/A55旧封包保持原样。
