# ADR-0006：CJK 像素字体 = Fusion Pixel 12px 等宽 zh_hans（OFL-1.1），字号钉 12

状态：accepted · 2026-07-16

## 决策

- **字体**：Fusion Pixel Font `12px monospaced zh_hans`（TakWolf，**OFL-1.1**），落 `godot/assets/fonts/fusion-pixel-12px-monospaced-zh_hans.ttf`（6.7 MiB，release `2026.07.01`）。OFL 全文与三份上游许可随字体同目录提交（OFL 义务，见后果）。
- **全局 Theme**：`godot/assets/themes/pixel_theme.tres`（`default_font` = 上述字体，`default_font_size = 12`），由 `project.godot` 的 `gui/theme/custom` 指向 → 全部 Control 默认继承。**字号钉死 12**（及整数倍）。
- **导入参数钉死**（`*.ttf.import`，逐条反默认值）：`antialiasing=0`（默认 1）· `hinting=0`（默认 1）· `subpixel_positioning=0`（默认 4）· `oversampling=1.0`（默认 0.0=自动）· `allow_system_fallback=false`（默认 true）· `multichannel_signed_distance_field=false`。
- **守门**：`godot/tests/unit/test_font_coverage.gd`（GUT，8 断言）——缺字门 + 上述导入参数 + 2:1 网格 + Theme 单一权威。改本 ADR 的任何基准 = 改该测试。

## 理由

- **必须自带字体**：Godot 4.6.2 默认字体 = Open Sans SemiBold，**中文字形数为零**（实测 `has_char("陈"/"血"/"刀")` 全 false）。硬约束 #4 定「中文只进 display_name」，故只要显示 display_name 就必然踩豆腐块 → 字体是 W0 文本战报的硬前置，不是装饰。
  - **⚠️ 立论方式注（2026-07-29，X5 审计；决策与结论均不变，本条不重写原文——ADR 记的是当时的依据）**：括号里那 3 次 `has_char` 撑不起「**中文字形数为零**」这个覆盖整个 CJK 区的**计数**断言。它撑得起的是「**默认字体至少缺这三个常用汉字**」——而这已经足够支撑本决策：其中「陈」正是 seed display_name「陈羽」的字，即**当前内容就已经踩空**，加上硬约束 #4，「显示 display_name 必然出豆腐块」是演绎不是归纳，**结论仍然成立**。
  - **但立论形状是错的，而且工具就在手边没用**：同一份 ADR 的守门测试 `test_font_coverage.gd` 在别处用的是**枚举**不是抽样（`test_font_covers_all_printable_ascii` 逐个扫 U+0020–U+007E 全部 95 个码位，正是为了把 §5 的「纯 ASCII 无需登记」豁免**证出来**）。真要下「字形数为零」这种数，照那个写法遍历 U+4E00–U+9FFF 即可，改个区间的事。**别处已经把这句转述得更硬**（`docs/BACKLOG.md` 两处写成「实测 0 个中文字形」，连 n 都丢了）——那就是抽样被当成全称之后的下一步。
  - ⚠️ **纪律**：**未声明的保守边界会腐烂成错误边界。** 「抽三个样得一个全称」在这里**碰巧**为真，所以没人查；但同一句探针若被将来换字体的人复用，就会拿 3 次 `has_char` 去背书一个覆盖率结论——那时它已经是错的，而中间没有任何一环需要说谎。**覆盖率断言归枚举门（`test_font_coverage.gd`），ADR 只留决策所需的那句。**
- **Zpix 出局（非授权可用）**：不是 OFL。个人/教育免费，**单个商业产品 USD $1,000 / ¥7,000**；且条款明文「禁止对本字体进行修改、反编译、转换、拆分等反向操作」→ 连子集化都被禁。虽然 CHARTER 当前立场是「自用非分发」，但里程碑要给朋友试玩、待议里还有录 demo 管线，踩线成本远高于换一个 OFL 字体。
- **方舟像素（Ark Pixel）出局（覆盖不足）**：OFL-1.1 干净，但上游自述「该字体目前处于积极开发阶段，**仍然缺少大量汉字**」——缺字正是我们要解决的问题本身。
- **Fusion Pixel 授权自洽**：它是缝合字体，7 个上游 = 方舟像素 / 美績点陣體 / 精品點陣體 7×7 / 精品點陣體 9×9 / 俐方體 11 號 / Galmuri（**均 OFL-1.1**）+ 美咲フォント（unlicensed，OFL 兼容）→ 合并后 OFL-1.1 站得住。**无保留字体名**（版权声明 `Copyright (c) 2022, TakWolf` 后不跟 "with Reserved Font Name"）→ 将来子集化既不必改名也不受限。
- **12px 而非 8px/10px**：12px 是 CJK 像素字可读下限（8px 汉字在 640×360 上勉强能认）；640×360 ÷ 12 = **恰 30 行**。
- **等宽而非比例**：实测 汉字 12×12 / 拉丁 6×12 / 行高 12 = **精确 2:1 网格**（`i` 与 `m` 同宽 6px）。W0-b 的文本战报本质是表格（回合/单位/伤害/rule_fire），列对齐由此免费成立；像素游戏等宽 CJK 亦是标准做法。代价：散文可读性略逊比例变体。

## 后果

- **字号只能是 12 的整数倍**：像素字非整数倍缩放即糊。W0-b/W1 的版面建在 30 行 × 106 拉丁位的网格上；换字体或字号 = 动本 ADR + 重排全部版面。
- **导入参数是「静默画质项」**：改错不报错，只是字糊——与 `check_project.py` 守 640×360 是同一类理由，故写成断言而非注释。尤其 `allow_system_fallback` 若被打开，缺字会静默回落到系统中文字体（本机微软雅黑）→ **本机全绿、别人机器全豆腐**，且缺字门被架空 → 它是缺字门可信度的前提，不是画质偏好。
- **OFL 义务**（已履行）：`OFL.txt` + `LICENSES/{ark-pixel,cubic-11,galmuri}` 随字体提交；不得单独售卖字体本身；衍生版须仍用 OFL，不得改用其他许可。登记见 `assets/LICENSES.md`。
- **6.7 MiB 入库，未做子集化**：全字库（含 21k+ 字形）而非按 display_name 裁剪。理由 = 子集化要在每次新增中文内容时重生成，维护成本 > 6.7 MiB 的收益；无 RFN 故将来随时可做（记入 skeleton STATUS 的「下次建议」）。
- **与 ADR-0001「不用 .tres」的关系**：ADR-0001 禁的是**存档与内容数据**用 .tres（理由：反序列化不可信 Resource 可执行内嵌脚本）。本 Theme 是仓库自持的引擎资源，与 `.gd` 同信任级，且 Theme 无 JSON 等价物（`gui/theme/custom` 只收 Theme 资源）→ 不属该禁令射程。内容数据仍一律 JSON。
- **缺字门改变内容工作流**：新增含生僻字的 display_name 会让 GUT 立刻红（点名字符 + 码位 + 出处），而不是等 W1 录像时才发现。要么换字，要么换字体（= 动本 ADR）。
