extends GutTest
## 既有战报的 CJK 像素字体兼容门（ADR-0006；普通 UI 已由 ADR-0051 分区）。
## 下列字形、像素参数、系统回落负向例与 2:1 网格仍完整保留；新 UI 字体另测。
## 覆盖四件事：
##   1) **缺字门**：全仓库 data/ 下每个 display_name 的每个字符，字体都有字形——缺一个 = 界面上一个豆腐块。
##      这是本门的主职：内容作者随手写个生僻字（如「氿」「玦」），CI 立刻红，而不是等 W1 录像时才发现。
##   2) **像素锐利不变量**：抗锯齿/hinting/亚像素定位全关、过采样钉 1.0——任一被"顺手"打开 = 像素字糊掉，
##      但不会报错（静默画质劣化，正是 check_project.py 存在的同一类理由）。
##   3) **禁系统回落**：allow_system_fallback 必须 false。开着它，缺字会静默换成系统中文字体（本机微软雅黑），
##      于是**本机全绿、别人机器全豆腐**，且 (1) 的缺字门被架空 → 这条是 (1) 可信度的前提。
##   4) **等宽 2:1 网格**：汉字 12×12 / 拉丁 6×12 / 行高 12 —— 640×360 下恰 30 行 × 106 拉丁位。
##      文本战报（W0-b）的列对齐直接建在这个不变量上，换字体/字号即破。
##
## **本门有牙的证据**（防假绿）：test_gate_can_actually_fail 断言生僻字 𠮷(U+20BB7) has_char == false。
## 若 has_char 恒真（例如系统回落被打开），该断言先炸 —— 一道永远不会红的门等于没有门。
##
## **不管的事**：字形好不好看、排版对不对、实际渲染出的像素长什么样（headless 无法截图验证）——
## has_char 只证明"有字形"，不证明"渲染正确"。观感验收归 W1（色块+飘字证伪点）。
##
## **扫描面 = 会被真正渲染出来的三处中文**（W0-b 补齐后两处 —— W0-a 落地时门只扫 data/，于是菜单
## `.tscn` 里的「行者江湖 / 新游戏 / 退出」从没被检查过，渲染对了纯属那些字都常用）：
##   ① `data/**/*.json` 的 `display_name`（内容侧；ids_and_tags：中文只进 display_name）；
##   ② `labs/skeleton_lab/**/*.tscn` 节点的 `text` 属性（UI 侧固定文案）；
##   ③ `SkeletonBattleLog.all_display_text()`（战报渲染器的 const 文案表）。
## **为什么不扫 .gd 源码**：里面全是中文注释，注释不渲染 —— 扫它会把"注释里写了个生僻字"报成缺字门红，
## 是假阳性。代价 = 内联在函数体里的中文字面量会漏网，故 skeleton_lab/CLAUDE.md 立了规矩：
## **中文 UI 文案只准放 .tscn 的 text 或 const 文案表**，不准内联。
##
## **§5 输入面自证**（G4）：扫描线 ③ 的入口 `all_display_text()` 曾是**一行手维护的字面量表清单** ——
## 新增一张中文 const 表却忘了往那一行登记，那张表的字就静默逃出缺字门（门不红、界面出豆腐块）。
## 11 棒内新增 4 张表全靠人记得改那一行。§5 用反射把这件事变成断言：门恒绿不再等于输入面完整。

const FONT_PATH := "res://assets/fonts/fusion-pixel-12px-monospaced-zh_hans.ttf"
const THEME_PATH := "res://assets/themes/pixel_theme.tres"
const FONT_SIZE := 12
## 扫这些目录下的全部 *.json 取 display_name（ids_and_tags：中文只进 display_name，故只需扫它）。
const DATA_DIRS := ["res://data", "res://labs"]
## 扫这些目录下的全部 *.tscn 取节点 text 属性（UI 固定文案）。
const SCENE_DIRS := ["res://labs/skeleton_lab"]
## `.tscn` 里的 `text = "..."`。`^` 行首锚定（(?m)）避免误抓 `bbcode_text` 等同后缀属性；
## 不锚 `$` —— 文案可含换行（`[^"\\]` 本就吃换行），锚死会让多行文案静默漏扫（= 假绿）。
const TSCN_TEXT_RE := "(?m)^text = \"((?:[^\"\\\\]|\\\\.)*)\""
## 字体自报名（导入的是 zh_hans 变体；换成 ja/ko 变体 → 汉字选形变日/韩式，静默改观感）。
const FONT_NAME := "Fusion Pixel 12px Mono zh_hans"

## §5 用的反射面。preload 而非 load：路径写错/文件被挪走 = **编译期**就红（check_gd 门直接拦下），
## 而不是等运行时 null 判。取常量表要经 `_battle_log_consts()`，理由见那里。
const BATTLE_LOG_SCRIPT := preload("res://labs/skeleton_lab/battle_log.gd")

## §5 的**显式白名单**：含非 ASCII 字符、却确实不会被渲染出来的常量名 → **理由**。
## 形如 `{"SOME_CONST": "为什么它不会出现在屏幕上"}`。
##
## **写理由的门槛**：必须说清"它为什么不会出现在屏幕上"（例：只做日志、只做正则、只做开发期标识）。
## **"看起来不像文案"不算理由** —— 那等于把这道自动门退回人工判断，正是 G4 要消灭的东西。
## 想不出理由 = 它就是文案 = 该去 `battle_log.gd` 的 `all_display_text()` 里登记，而不是往这里加一行。
##
## **当前为空**：battle_log.gd 的 12 张含中文的 const 表全部已登记（见 §5 报告）。留着这个机制是因为
## 将来必然出现"非 ASCII 但不渲染"的常量（例如带 `→` 的调试格式串），到那时排除是显式的、有署名理由的。
const NON_RENDERED_CONST_WHITELIST := {}


func _font() -> FontFile:
	return load(FONT_PATH) as FontFile


# ---------- 1) 缺字门 ----------

func test_font_covers_every_display_name_char() -> void:
	var font := _font()
	assert_not_null(font, "字体加载失败：%s" % FONT_PATH)
	var names := _all_rendered_text()
	# 扫描器自检：扫到 0 个也会"全绿"，故三条扫描线各钉一个必然存在的样本。任一扫描器够不到目标
	# （路径改名、DirAccess 失败、正则失效），此处先炸，而不是缺字门静默变成恒真。
	var texts: Array[String] = []
	for e in names:
		texts.append(e["text"])
	assert_has(texts, "陈羽", "① data/ 扫描器没扫到已知 seed display_name「陈羽」—— 是扫描器坏了，不是内容干净")
	assert_has(texts, "行者江湖", "② .tscn 扫描器没扫到当前菜单标题 —— 正则或路径失效")
	assert_has(texts, "内力不足", "③ 渲染器文案表没扫到 —— all_display_text() 失效")

	var missing: Dictionary = {}  # char -> [出处]
	for entry in names:
		var text: String = entry["text"]
		for i in text.length():
			var c := text[i]
			# Newline/tab/carriage return are layout controls, not rendered glyphs.
			# R10-08 introduced legitimate multiline templates and exposed that the
			# old gate incorrectly asked the font to contain U+000A.
			if c in ["\n", "\r", "\t"]:
				continue
			if font.has_char(c.unicode_at(0)):
				continue
			if not missing.has(c):
				missing[c] = []
			var where: String = "%s（%s）" % [text, entry["file"]]
			if not (missing[c] as Array).has(where):
				(missing[c] as Array).append(where)

	if not missing.is_empty():
		var lines: Array[String] = []
		for c in missing:
			lines.append("  '%s' (U+%04X) ← %s" % [c, c.unicode_at(0), ", ".join(missing[c])])
		lines.sort()
		fail_test("字体缺 %d 个字形（界面上会是豆腐块）：\n%s" % [missing.size(), "\n".join(lines)])
	else:
		pass_test("%d 个 display_name 的全部字形均覆盖" % names.size())


## 防假绿：门必须有能力判红。生僻字 𠮷(U+20BB7) 不在本字体内 —— 若此断言炸，说明 has_char 恒真
## （多半是 allow_system_fallback 被打开、由系统字体兜了底），此时缺字门已被架空。
func test_gate_can_actually_fail() -> void:
	assert_false(_font().has_char(0x20BB7), "has_char 疑似恒真 → 缺字门已失效（查 allow_system_fallback）")


# ---------- 2) 像素锐利不变量 ----------

func test_import_params_keep_pixels_crisp() -> void:
	var font := _font()
	assert_eq(font.antialiasing, TextServer.FONT_ANTIALIASING_NONE, "抗锯齿须关（像素字形边缘必须硬）")
	assert_eq(font.hinting, TextServer.HINTING_NONE, "hinting 须关（字形已按 12px 网格对齐，再 hint 会挪像素）")
	assert_eq(font.subpixel_positioning, TextServer.SUBPIXEL_POSITIONING_DISABLED, "亚像素定位须关（字形须落在整数像素上）")
	assert_false(font.multichannel_signed_distance_field, "MSDF 须关（它是矢量缩放方案，与像素字对立）")
	assert_eq(font.oversampling, 1.0, "过采样须钉 1.0（否则 2x 窗口下按 24px 栅格化 = 不再是像素字）")


func test_system_font_fallback_is_off() -> void:
	var font := _font()
	assert_false(font.allow_system_fallback, "系统字体回落须关：否则缺字静默换字体 → 本机全绿别人全豆腐，且缺字门被架空")
	assert_eq(font.fallbacks, [] as Array[Font], "不挂 fallback 字体（同上：缺字必须暴露）")


func test_font_is_the_zh_hans_variant() -> void:
	assert_eq(_font().get_font_name(), FONT_NAME, "字体变体不对（ja/ko 变体会把汉字选形变成日/韩式）")


# ---------- 3) 等宽 2:1 网格 ----------

func test_monospaced_grid_is_2to1() -> void:
	var font := _font()
	var cjk := font.get_string_size("陈", HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_SIZE)
	var latin := font.get_string_size("A", HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_SIZE)
	assert_eq(cjk.x, 12.0, "汉字宽须 12px")
	assert_eq(latin.x, 6.0, "拉丁宽须 6px（= 汉字半宽，网格对齐的根据）")
	assert_eq(font.get_height(FONT_SIZE), 12.0, "行高须 12px（640x360 下恰 30 行）")


func test_all_latin_glyphs_are_same_width() -> void:
	var font := _font()
	# 等宽的实质：i 和 m 一样宽。比例变体会在此炸。
	for s in ["i", "m", "W", "1", ".", "@"]:
		var w := font.get_string_size(s, HORIZONTAL_ALIGNMENT_LEFT, -1, FONT_SIZE).x
		assert_eq(w, 6.0, "'%s' 宽 %s，等宽变体应恒为 6px" % [s, w])


# ---------- 4) 既有 Theme 与真正战报消费者的显式绑定 ----------

func test_legacy_theme_pins_this_font_and_size() -> void:
	var theme: Theme = load(THEME_PATH) as Theme
	assert_not_null(theme, "既有像素 Theme 加载失败：%s" % THEME_PATH)
	assert_eq(theme.default_font_size, FONT_SIZE, "默认字号须钉 %d（像素字非整数倍缩放即糊）" % FONT_SIZE)
	assert_not_null(theme.default_font, "Theme 未设 default_font")
	assert_eq((theme.default_font as FontFile).get_font_name(), FONT_NAME, "Theme 的 default_font 不是本字体")
	# ADR-0051 允许普通 UI 更换默认 Theme；既有回放须显式保留裁图/布局及战报字格。
	# 检查真正 PackedScene 的本地 Theme 和两个 BBCode 消费者，不查询未入树节点的继承字体缓存。
	var packed := load("res://labs/skeleton_lab/screens/battle_screen.tscn") as PackedScene
	assert_not_null(packed)
	if packed == null:
		return
	var screen: Node = autofree(packed.instantiate())
	assert_eq((screen as Control).theme, theme, "既有回放场景须显式绑定旧 Theme，保留房间裁图及标题栏几何")
	for node_name in ["%Log", "%ReportDetail"]:
		var report := screen.get_node(node_name) as RichTextLabel
		assert_true(report.has_theme_font_override("normal_font"), "%s 必须显式保留战报字体" % node_name)
		assert_eq(report.get_theme_font("normal_font"), theme.default_font)
		assert_eq(report.get_theme_font_size("normal_font_size"), FONT_SIZE)


# ---------- 5) 输入面自证：const 文案表必须自动进缺字门（G4）----------

## **判据（完全机械，无"看起来像不像文案"）**：反射枚举 `SkeletonBattleLog` 的**全部**常量，
## 递归收集其中每一个字符串（Dictionary 的**键与值**、Array/PackedStringArray 的元素、标量 String），
## 凡**含非 ASCII 字符**的字符串，必须出现在 `all_display_text()` 的返回集合里。
##
## **为什么判据是"含非 ASCII"而不是"Dictionary 且值全为 String"**：
##   · 本门的职责是**字形覆盖**（豆腐块），风险面恰好就是非 ASCII 字符 —— 纯 ASCII 串由 §5b 证明必有字形，
##     登记它没有任何收益，却会让 `KIND_*` / `KIND_COLOR` / `INDENT_*` 这类英文常量全部被迫进白名单；
##     一道天天要人加白名单的门，会被训练成"红了就加一行"，等于没有门。
##   · "值全为 String"漏三个洞，本判据都堵上：① 混合类型的表（`{"a": "中文", "b": 3}`）整张被跳过；
##     ② 嵌套容器（Dictionary 套 Dictionary / Array）里的中文；③ **键**侧的中文（`all_display_text()`
##     只吐值，中文键必然逃逸）。递归 + 键值同扫 = 判据严格强于"值全为 String"。
##
## **它挡的是什么**：往 battle_log.gd 加一张中文 const 表、却忘了写进 `all_display_text()` 那一行 →
## 本用例点名报红。**不改 battle_log.gd 也守得住** —— 这正是 G4 的意义：登记不再依赖人的记性。
func test_every_non_ascii_const_is_registered_in_all_display_text() -> void:
	var consts := _battle_log_consts()
	# 反射面自检：反射一旦够不到目标（Godot 改行为、文件被挪走、脚本没编译），本门会静默恒真 ——
	# 与缺字门主用例里那三条"扫描器自检"同一个理由，先在这里炸，而不是让门变成永远不红的摆设。
	assert_gt(consts.size(), 10, "get_script_constant_map() 只枚举到 %d 个常量 → 反射面失效，本门已恒真" % consts.size())
	for must in ["UI", "BUILD_NAME", "WANTED_TIER_TEXT", "EQUIP_SLOT_TEXT", "WORLD_ENCOUNTER_NAME"]:
		assert_true(consts.has(must), "反射没枚举到已知常量 %s → 反射面失效，不是 battle_log 干净" % must)

	var registered: Dictionary = {}
	for t in SkeletonBattleLog.all_display_text():
		registered[t] = true
	assert_gt(registered.size(), 0, "all_display_text() 返回空 → 缺字门第 ③ 条扫描线已失效")

	var scanned := 0
	var unregistered: Dictionary = {}   # const 名 -> [没被登记的字符串]
	for cname in consts:
		if NON_RENDERED_CONST_WHITELIST.has(cname):
			continue
		var strings := _non_ascii_strings(consts[cname])
		if strings.is_empty():
			continue
		scanned += 1
		for s in strings:
			if registered.has(s):
				continue
			if not unregistered.has(cname):
				unregistered[cname] = [] as Array[String]
			if not (unregistered[cname] as Array).has(s):
				(unregistered[cname] as Array).append(s)

	if not unregistered.is_empty():
		# 失败信息直接指导修复：点名哪张表、哪些字符串、以及唯一正确的修法。
		var names: Array = unregistered.keys()
		names.sort()
		var lines: Array[String] = []
		for cname in names:
			lines.append("  SkeletonBattleLog.%s 未登记 %d 条：%s" % [
				cname, (unregistered[cname] as Array).size(), ", ".join(unregistered[cname]),
			])
		fail_test(("%d 张中文 const 表逃出了缺字门（表里的字不会被检查 → 生僻字变豆腐块且没有测试会红）：\n%s\n"
			+ "修法：把这些常量名加进 battle_log.gd `all_display_text()` 的那张表清单；"
			+ "若它确实不会被渲染，则加进本文件的 NON_RENDERED_CONST_WHITELIST 并写明理由。")
			% [unregistered.size(), "\n".join(lines)])
	else:
		pass_test("%d 张含非 ASCII 的 const 表全部已进 all_display_text()（共 %d 条已登记文案）" % [scanned, registered.size()])


## §5b：上一条**结构性豁免纯 ASCII 常量**（`KIND_*` 语义枚举 / `KIND_COLOR` 颜色码 / `INDENT_*` 缩进空白 /
## 英文 id）。豁免的理由必须**可证**而不是"看着不像中文"：本字体覆盖全部可打印 ASCII，故纯 ASCII 串
## 不可能是豆腐块。这里把那个前提证出来 —— 它若不成立，§5 的豁免面立刻失效并在此报红。
func test_font_covers_all_printable_ascii() -> void:
	var font := _font()
	var missing: Array[String] = []
	for cp in range(0x20, 0x7F):
		if not font.has_char(cp):
			missing.append("U+%04X '%s'" % [cp, String.chr(cp)])
	assert_true(missing.is_empty(), "字体缺 %d 个可打印 ASCII 字形（%s）→ §5 的\"纯 ASCII 无需登记\"豁免不再成立" % [
		missing.size(), ", ".join(missing)])


## 白名单只准缩，不准烂：条目指向的常量必须还存在（否则排除面在无人察觉时悄悄扩大），且必须写了理由。
func test_non_rendered_whitelist_stays_honest() -> void:
	var consts := _battle_log_consts()
	for cname in NON_RENDERED_CONST_WHITELIST:
		assert_true(consts.has(cname), "白名单条目 %s 已不是 SkeletonBattleLog 的常量 —— 删掉它，别让排除面留着空洞" % cname)
		assert_false(String(NON_RENDERED_CONST_WHITELIST[cname]).strip_edges().is_empty(),
			"白名单条目 %s 没写理由 —— 无理由的排除 = 人工维护，正是本节要消灭的" % cname)
	pass_test("白名单 %d 条，全部有效且有署名理由" % NON_RENDERED_CONST_WHITELIST.size())


## 递归收集一个常量里**含非 ASCII 字符**的字符串：Dictionary 的键与值、Array/PackedStringArray 的元素、
## 标量 String 全收（嵌套多深都下得去）。非字符串叶子（int/bool/Color/…）天然无字形风险，直接落空。
func _non_ascii_strings(v: Variant) -> Array[String]:
	var out: Array[String] = []
	match typeof(v):
		TYPE_STRING, TYPE_STRING_NAME:
			var s := String(v)
			if _has_non_ascii(s):
				out.append(s)
		TYPE_DICTIONARY:
			for k in (v as Dictionary):
				out.append_array(_non_ascii_strings(k))
				out.append_array(_non_ascii_strings((v as Dictionary)[k]))
		TYPE_ARRAY:
			for e in (v as Array):
				out.append_array(_non_ascii_strings(e))
		TYPE_PACKED_STRING_ARRAY:
			for e in (v as PackedStringArray):
				out.append_array(_non_ascii_strings(e))
	return out


## `SkeletonBattleLog` 的全部常量 → {名: 值}。
## **为什么绕一个 Script 局部变量**：`BATTLE_LOG_SCRIPT.get_script_constant_map()` 直写会被 GDScript
## 分析器当成"在类 SkeletonBattleLog 上调非 static 方法"而**编译期拒绝**（class_name 让 preload 的结果
## 在静态分析里解析成那个类本身，而不是一个 Script 对象）。存进 `Script` 类型的变量即拿回 Script 这一面。
func _battle_log_consts() -> Dictionary:
	var script: Script = BATTLE_LOG_SCRIPT
	return script.get_script_constant_map()


func _has_non_ascii(s: String) -> bool:
	for i in s.length():
		if s.unicode_at(i) > 0x7F:
			return true
	return false


# ---------- 扫描器 ----------

## → [{text, file}]：全部**会被渲染出来**的中文文案（三处，见文件头）。
func _all_rendered_text() -> Array[Dictionary]:
	var out: Array[Dictionary] = []
	# ① 内容侧：data JSON 的 display_name。
	for root in DATA_DIRS:
		for path in _files(root, ".json"):
			var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(path))
			if parsed == null:
				continue
			_walk(parsed, path, out)
	# ② UI 侧：.tscn 节点的 text 属性。
	var re := RegEx.create_from_string(TSCN_TEXT_RE)
	assert_not_null(re, "TSCN_TEXT_RE 编译失败")
	for root in SCENE_DIRS:
		for path in _files(root, ".tscn"):
			for m in re.search_all(FileAccess.get_file_as_string(path)):
				# .tscn 用 \n 转义换行 —— 还原成真换行，否则字面量 'n' 被当字符检查（无害但失真）。
				var t: String = m.get_string(1).replace("\\n", "\n").replace("\\\"", "\"")
				if not t.is_empty():
					out.append({"text": t, "file": path.get_file()})
	# ③ 战报渲染器的 const 文案表。
	for t in SkeletonBattleLog.all_display_text():
		if not t.is_empty():
			out.append({"text": t, "file": "battle_log.gd"})
	return out


func _walk(v: Variant, path: String, out: Array[Dictionary]) -> void:
	match typeof(v):
		TYPE_DICTIONARY:
			for k in (v as Dictionary):
				if k == "display_name" and typeof(v[k]) == TYPE_STRING and not (v[k] as String).is_empty():
					out.append({"text": v[k], "file": path.get_file()})
				else:
					_walk(v[k], path, out)
		TYPE_ARRAY:
			for e in (v as Array):
				_walk(e, path, out)


func _files(dir: String, ext: String) -> Array[String]:
	var out: Array[String] = []
	var da := DirAccess.open(dir)
	if da == null:
		return out
	da.list_dir_begin()
	var fn := da.get_next()
	while fn != "":
		var p := dir.path_join(fn)
		if da.current_is_dir():
			out.append_array(_files(p, ext))
		elif fn.ends_with(ext):
			out.append(p)
		fn = da.get_next()
	da.list_dir_end()
	return out
