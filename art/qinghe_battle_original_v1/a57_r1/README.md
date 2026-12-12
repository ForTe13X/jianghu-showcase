# 陈羽／阿禾：普通攻击、受击、倒地原创源

**R1修订版。** V1因南/北普攻出手不够明确被独立视觉评审HOLD，原封包保留。R1只修两人南/北普通攻击的16帧：拳/掌与前臂显露在身体轮廓之外，南向出手有更明确重心变化，阿禾托盘收于非攻击侧。其他80张原生帧与SVG、hit/down与东西攻击源条带/时钟均保持V1字节一致。`R1_CORRECTION.json`记录逐文件差异；技术通过不自动解除原生视觉HOLD。

本批96个现有绑定，承接A56四向站立/行走身份；每个角色每动作四方向、各四帧，48×48/pivot[24,44]。陈羽用短直拳，阿禾用近距掌击，均是无技能ID的基础攻击，不是新武学。现有帽、围裙和剑鞘保留；托盘在战斗时收于身体附近，仅为持物姿态，没有新武器、投掷物、掉落实体或外部FX。

## 先看原生源

- [普通攻击逐帧](preview/basic_attack_ALL_FRAMES_NATIVE_1x.png)
- [受击逐帧](preview/hit_ALL_FRAMES_NATIVE_1x.png)
- [倒地逐帧](preview/down_ALL_FRAMES_NATIVE_1x.png)
- [身份对照](preview/IDENTITY_COMPARISON_NATIVE_1x.png)
- [源时钟预览](preview/BASIC_ACTION_SOURCE_NATIVE_1x.png)：APNG单次播放4秒，结束保留末帧；不支持APNG时看十二张timeline图。

## 这不是正常游戏播放时钟

现有manifest为attack12fps/hit10fps/down1fps，全部loop=false。本包24条APNG精确写入1/12、1/10、1/1秒有理数时间，单次播放；没有把1/12秒舍成83ms。总览使用1/60秒单位，各源动作结束后保持末帧。

独立读取当前consumer发现：普通攻击先选事件序号模4的帧，然后在0.12秒Tween内按progress推四帧；受击与倒地直接使用_next_beat模4对应帧。hit另有0.04+0.10秒卡片Tween，而down没有0→3过渡Tween。当前运行时没有“down必为末帧”的约定。本批所有hit源帧均保持明显防御/后仰反应，所有down源帧均已经倒地，仅有贴地姿态差异，任意ordinal都不呈现站立/起身前缀。

这些结论来自精确源码与独立反例；本批未运行Godot，不声称已观察真实节奏、流畅度、输入反馈或实机动作。源预览不能成为实际事件时钟的证据。

## 可编辑与来源

`build_actions.py`以整数多边形、线段、矩形直接画原创像素，`directional_base.py`是A56原配方的字节一致副本，只复用调色板、SVG导出/文字工具和原站立姿态的代码生成。绘图没有读取任何输入位图，不修改旧PNG/SVG，不使用第三方游戏人物像素、ImageGen或付费服务。`source/`96份SVG与`sheets/`24份SVG只含整数矩形像素行；`frames/`96份PNG为透明48×48。

字体为已有Fusion Pixel12px中文（TakWolf，SIL OFL1.1），只用于预览标签，许可证附FONT_OFL.txt。绑定来自当前runtime manifest的原位置，但新图有自己的hash，未继承旧素材授权/准入身份。

封包前可运行`python -B -X utf8 build_actions.py`；封包后仅可在副本生成，或在原包运行`--check`只读逐字节复现。author检查与独立导出/原生视觉评审分开；未完成独立评审不能采用。

基线：A54 `codex/qinghe-battle-fx-lifetime-a54` HEAD317a810f15dffd1a1e9f713fc30f674a9d537bc5/tree2e54844b6430fabdb45b703608609cf8da9c5691。本批不改生产图集/manifest、模拟、RNG、存档、布局或Git。下阶段仍需沈说书及七类技能身体/FX、完整资产准入与真实游戏整合；完整美术与Human未验收。
