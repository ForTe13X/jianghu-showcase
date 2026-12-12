class_name SkeletonBattleScreen
extends SkeletonScreen
## 战斗屏：播放一份别人已经算好的 BattleReport，绝不现场模拟。
## 文本战报走 SkeletonBattleLog；战盘动画只消费 fail-close、版本化的 SkeletonBattleReplay。
## `enter` 的 context 认三个键：`setup`（`EncounterSetup.to_dict()`，画方块/查名用）· `report`
## （`SkeletonMain.battle_context` 已算好的那一份）· `return_screen`（按「返回」去哪，默认菜单）；
## 外加 `--shot --beat N` 才注入的 `beat`。
##
## **D-10：本屏不再持有任何结算入口** —— 此前它自己 `BattleSim.resolve` 一遍，而 Main 为了落 hp/战绩
## 与追捕回写**也** resolve 同一场（两份 report 实测逐位相同）→ 每场非追捕世界战斗白烧一次全量结算
## （boss 路径 ≈ 2×35 ms 同步压在按钮回调里）。现在 report 随 context 下推，**全 lab 只剩
## `SkeletonMain.battle_context` 那一处 resolve**，于是 ADR-0005 #9「渲染 = 播放 BattleReport，不是现场
## 模拟」第一次是字面事实，而不是一条要靠人遵守的纪律。
##
## **context 不带 seed 是刻意的**：屏不 resolve 就不需要种子；不给它种子，就没人能顺手把「屏自己再算
## 一次」加回来而不被 `_render` 的「没 report 就演不出来」挡住（门见 test_skeleton_main）。
##
## **本屏很薄**：把行喂给 RichTextLabel + 把固定形状 beat 播成卡片/血条/飘字。报告验证、HP ledger
## 与事件配对全在纯函数 `SkeletonBattleReplay`。只调**内容查名**（`BattleAssembler.load_libs`/
## `load_arena`），绝不碰结算内核（见 CLAUDE.md 的两类入口）。
##
## **W1 回放二选一**：`enter()` context 不带 `beat` 键 → 真时序播放（`Timer` 逐个应用 beat，飘字浮动淡出，
## 供正常游戏用）；带 `beat: int` → 一次性把 `beats[0..beat]` 的**持久状态**（目前只有死亡变灰）应用完，
## 再摆上第 `beat` 个 beat 的飘字（不淡出）——供 `--shot --beat N` 精确定位到"回放第 N 步"截图，不必猜
## `--frames` 对应几个 beat（shot_runner CONTRACT）。

## 全 lab 共用的**默认战斗种子**：`shot_runner` 的 `--seed` 缺省值 + 几份单测惯用的种子。
## **D-10 起本屏自己不用它**（屏不 resolve，见类注释）—— 常量留在这里是历史落点，搬家会牵动
## 三份不属于本棒 owns 的测试文件；「把它搬到 Main / 一个共用常量处」记在 STATUS「下次建议」。
const BATTLE_SEED: int = 1

## `enter` 没拿到可播放的东西（缺 `setup` 或缺 `report`）时填进战报错误行的诊断串。
## **刻意是 ASCII**：中文文案只准放 `.tscn` 与 `SkeletonBattleLog` 的 const 表两处（缺字门只扫得到那两处），
## 函数体里内联中文会绕过它。同 D-10 之前这一行填 `res://...` 路径的老做法。
const NO_REPORT_HINT := "context missing setup/report -- this screen only plays, never resolves"

## 真时序播放：每个 beat 之间的间隔。仅用于 Timer 驱动路径——`--beat` 快照路径不经过它。
const BEAT_INTERVAL_SEC: float = 0.12
## 飘字浮动淡出耗时（真时序播放）。
const FLOAT_ANIM_SEC: float = 0.5
const FLOAT_RISE_PX: float = 14.0
const PORTRAIT_SIZE := Vector2(28, 30)
## One frame of a battle sprite sheet. Sheets are four of these side by side
## (idle / attack / hit / down); a lone sprite PNG is column 0 of the same shape.
const SPRITE_CELL := Vector2(32, 48)
## Roster cards show a head-and-shoulders crop, not the whole figure: a 32x48 body
## fitted into a 24x30 anchor leaves a head about four pixels tall, and six catchers
## on the rail read as six identical smudges. The crop is cut to the anchor's exact
## size so it is drawn 1:1 and never resampled. Two rows are skipped at the top
## because the sheets leave the crown of the head against the canvas edge.
const BUST_TOP: float = 2.0
const HPBAR_SIZE := Vector2(52, 5)
const HP_LOW_BP: int = 3300
const CARD_GROUP := "unit_card"

const INK := Color("1a1512")
const CHARCOAL := Color("2a221c")
const PAPER := Color("e7dfc8")
const PINE := Color("344d45")
const JADE := Color("5f786a")
const LACQUER := Color("a4443e")
const GOLD := Color("b89b5e")
const DEAD_COLOR := Color(0x3a / 255.0, 0x3a / 255.0, 0x3a / 255.0)
const DEAD_PORTRAIT_MOD := Color(0.42, 0.42, 0.42)
const BACKDROP_DIM := Color(0.58, 0.56, 0.52)
const STONE_BASE := Color("3b3128")
const STONE_EDGE := Color("8c7551")
const STONE_CRACK := Color("261e18")
const STONE_MOSS := Color("46624e")
const BLOCKED_STONE := Color("231c17")
const BOARD_COLUMNS := 9
const BOARD_ROWS := 7
const ACTOR_MARKER_SIZE := Vector2(34.0, 48.0)
const RAIL_WIDTH := 150.0
const RAIL_FONT_SIZE := 12
const LOG_FONT_SIZE := 12
const HEADER_FONT_SIZE := 12
const ZONE_LABEL_FONT_SIZE := 12
## Legacy boards leave their bottom row empty; the log docks along it (gutter + six cells).
const LEGACY_LOG_RECT := Rect2(0.0, 218.0, 312.0, 40.0)
const SPATIAL_ARENA_SCHEMA_VERSION := 2
const SPATIAL_REPORT_SCHEMA_VERSION := 3
const SPATIAL_OBSTACLE_COLORS := {
	"blocked": Color("7b3f38"),
	"costly": Color("9b7b43"),
	"cover": Color("3f6f67"),
	"chokepoint": Color("74547f"),
}
const SPATIAL_CUE_COLORS := {
	"basic_attack": Color("e2d3ad"),
	"fist_sweeping_arc": Color("d99662"),
	"palm_cold_wave": Color("78b9c4"),
	"hidden_knife_flight": Color("c7cad1"),
	"blade_wind_cleave": Color("8fc58a"),
	"blade_pudao_chop": Color("c56f63"),
	"fist_thunder_pulse": Color("e0c65b"),
	"blade_thunder_strike": Color("8faee8"),
}

const PORTRAIT_DIR := "res://labs/skeleton_lab/assets/portraits/"
const SILHOUETTE_INK := Color(0.2, 0.16, 0.13, 0.92)
const SPRITE_DIR := "res://labs/skeleton_lab/assets/sprites/"
const BANNER_DIR := "res://labs/skeleton_lab/assets/banners/"
const BACKDROP_DIR := "res://labs/skeleton_lab/assets/backdrops/"
const CHARACTER_PORTRAIT := {
	"npc.qinghe.chen_yu": "chen_yu",
	"npc.qinghe.boss_jingang": "jingang_zunzhe",
	"npc.qinghe.bailian_thug_a": "bailian_thug",
	"npc.qinghe.bailian_thug_b": "bailian_thug",
	"npc.qinghe.bailian_thug_c": "bailian_thug",
	"npc.qinghe.bailian_veteran": "bailian_veteran",
	"npc.qinghe.bailian_crossbow": "bailian_crossbow",
	# Lettered squad members and balance-probe variants are the same authored identity.
	"npc.qinghe.bailian_thug_bare": "bailian_thug",
	"npc.qinghe.bailian_thug_noqi": "bailian_thug",
	"npc.qinghe.bailian_thug_qi": "bailian_thug",
	"npc.qinghe.bailian_thug_warded": "bailian_thug",
	"npc.qinghe.six_doors_catcher_a": "six_doors_catcher",
	"npc.qinghe.six_doors_catcher_b": "six_doors_catcher",
	"npc.qinghe.six_doors_catcher_c": "six_doors_catcher",
	"npc.qinghe.armor_probe_catcher_a": "six_doors_catcher",
	"npc.qinghe.armor_probe_catcher_b": "six_doors_catcher",
	"npc.qinghe.tie_jia_a": "tie_jia",
	"npc.qinghe.tie_jia_b": "tie_jia",
	"npc.qinghe.escort_ironclad_a": "escort_ironclad",
	"npc.qinghe.escort_ironclad_b": "escort_ironclad",
	"npc.qinghe.escort_looter_a": "escort_looter",
	"npc.qinghe.escort_looter_b": "escort_looter",
	"npc.qinghe.grave_robber_a": "grave_robber",
	"npc.qinghe.grave_robber_b": "grave_robber",
	# Temple carrier uses existing non-rival martial kits: the thunder guard is
	# closest to the admitted armored guardian silhouette; the bearer uses the
	# veteran kit. These are projection skins only and do not rename identities.
	"npc.qinghe.temple_thunder_guard": "jingang_zunzhe",
	"npc.qinghe.temple_bearer": "bailian_veteran",
}
const CHARACTER_SHEET := {
	"npc.qinghe.rival": "res://labs/skeleton_lab/assets/qinghe_town/rival_sheet.png",
}
## **背景选的是「这一仗打在哪儿」，查表顺序也因此是 地点 → 模板 → 拓扑**（A218-S2）。
## 地点表在最前面，因为战斗模板是跨地点复用的：破庙的拾荒者用 `duel_standoff`、废弃镖队的
## 劫掠者用 `duel_rival`、黑风寨的巡逻队用 `skirmish_1v3`。只按模板查的时候，翻倒的镖车旁
## 那一仗画的是镇上的校场，坟岗上那一仗画的是竹林 —— 图看着正常，地方是错的。
##
## 这是一张 **skeleton 侧的策展表**（同世界屏的 `MAP_ICON_COLUMN`），不 import world_tile_lab：
## 键是 `enc.*` 触发器 ID。**新增一格 tile 必须同批在这里登记它的遭遇**，否则那一格的仗会回落到
## 模板/拓扑背景，也就是别处的景。ADR-0017 把这条写成了规矩：没有战斗背景的 biome 不上区域图。
const WORLD_ENCOUNTER_BACKDROP := {
	"enc.qinghe.bamboo_ambush": "bamboo_path",
	"enc.qinghe.blackwind_patrol": "bandit_camp",
	"enc.qinghe.escort_chain_grab": "escort_road",
	"enc.qinghe.escort_ironclad": "escort_road",
	"enc.qinghe.escort_loot_split": "escort_road",
	"enc.qinghe.escort_looter": "escort_road",
	"enc.qinghe.grave_robbers": "burial_hill",
	"enc.qinghe.jingang_trial": "ruined_temple",
	"enc.qinghe.stone_arhat": "cliff_shrine",
	"enc.qinghe.temple_scavenger": "ruined_temple",
	"enc.qinghe.temple_thunder_guard": "ruined_temple",
}
const ENCOUNTER_BACKDROP := {
	"encounter.qinghe.bamboo_ambush": "bamboo_path",
	"encounter.qinghe.duel_rival": "qinghe_yard",
	"encounter.qinghe.pareto_boss_control": "ruined_temple",
	"encounter.qinghe.pareto_boss_elemental": "ruined_temple",
	"encounter.qinghe.pareto_boss_legend": "ruined_temple",
}
const TOPOLOGY_BACKDROP := {
	"topology.arena.standoff": "bamboo_path",
	"topology.arena.narrow_alley": "bamboo_path",
	"topology.arena.encircle": "ruined_temple",
	"topology.arena.qinghe_spatial_lane": "qinghe_yard",
}

## beat kind → 飘字颜色（表现层；kind 是语义，这里是颜色——十六进制无中文，不受缺字门约束）。
const FX_COLOR := {
	"hit": "#f0e6c8",
	"miss": "#9a9a9a",
	"shield": "#7ab0d8",
	"dot": "#b06a9a",
	"stun": "#d8c49c",
	"death": "#6f6f6f",
	"escape": "#9ad8a8",
	"reflect": "#c86a6a",
	"immune": "#e6d264",
	"action": "#b89b5e",
	"move_cue": "#5f786a",
	"result": "#b89b5e",
}

@onready var _log: RichTextLabel = %Log
@onready var _defeat_feedback_panel: PanelContainer = %DefeatFeedbackPanel
@onready var _defeat_feedback: Label = %DefeatFeedback
@onready var _back: Button = %Back
@onready var _report_button: Button = %Report
@onready var _report_dialog: PanelContainer = %ReportDialog
@onready var _report_detail: RichTextLabel = %ReportDetail
@onready var _report_close: Button = %ReportClose
@onready var _player_col: VBoxContainer = %PlayerCol
@onready var _enemy_col: VBoxContainer = %EnemyCol
@onready var _field: Control = %Field
@onready var _field_header: Label = %FieldHeader
@onready var _float_layer: Control = %FloatLayer
@onready var _backdrop: TextureRect = %Backdrop
@onready var _result_banner: TextureRect = get_node("Margin/Box/Arena/Field/ResultBanner")
@onready var _result_text: Label = get_node("Margin/Box/Arena/Field/ResultBanner/ResultText")
@onready var _status_bar: PanelContainer = %StatusBar
@onready var _status_text: Label = %StatusText
@onready var _encounter_header: Label = %EncounterHeader
## 这一仗打在哪一格（`enc.*` 触发器）。纯表现，只喂 `WORLD_ENCOUNTER_BACKDROP`。
var _world_encounter_id: String = ""
@onready var _provenance: Label = %Provenance
@onready var _pause: Button = %Pause
@onready var _turn_text: Label = %TurnText
@onready var _action_text: Label = %ActionText

## 装配好的 EncounterSetup（canonical dict），由 Main 的 `battle_context` 下推 —— **画方块与查名用，
## 不用来跑仗**。空 = 没人下推过（单测直接实例化 / context 被改坏）→ `_render` 出错误行、不播放。
var _setup_dict: Dictionary = {}
## 返回键：按「返回」发 navigate_requested 的目标屏。默认菜单（菜单→战斗）；WT7b 出行触发的战斗设为世界屏
## （打完回世界屏，BACKLOG WT7b 验收）。
var _return_screen: String = SkeletonScreen.MENU
var _presentation_role: String = ""
## `--shot --beat N` 的确定性快照请求；context 无 beat = 正常真时序播放，beat=-1 = 部署前快照。
var _beat_override: int = -1
var _snapshot_requested := false
## Optional presentation pack switch. This affects only disposable screen-local
## sprites; projection has already accepted the report before admission runs.
var _battle_visuals_requested := true

var _report: Dictionary = {}
## Q-1 战利品的中文名列表（Main 下推、已翻好）。空 = 这一场没掉东西 → 战报不加那一行。
var _spoils: Array = []
var _setup: EncounterSetup = null
var _arena: TacticalMapSpec = null
var _replay: Dictionary = {}
var _projection_error := ""
var _spatial_mode := false
var _blocks: Dictionary = {}          # unit_id -> ColorRect (float anchor)
var _portraits: Dictionary = {}       # unit_id -> TextureRect
var _sprite_base: Dictionary = {}     # unit_id -> basename
var _hp_fills: Dictionary = {}        # unit_id -> ColorRect
var _hp_max: Dictionary = {}          # unit_id -> int
var _hp_labels: Dictionary = {}       # unit_id -> Label
var _state_labels: Dictionary = {}    # unit_id -> Label
var _cards: Dictionary = {}           # unit_id -> PanelContainer
var _field_markers: Dictionary = {}   # unit_id -> ColorRect
var _field_sprites: Dictionary = {}   # unit_id -> TextureRect
var _portrait_textures: Dictionary = {} # unit_id -> Texture2D/AtlasTexture
var _names: Dictionary = {}
var _prepared_result: String = ""
var _result_applied := false
var _event_lines: Array[String] = []
## Last replay action line; restored when keyboard focus leaves the header.
var _last_action_text := ""
var _beats: Array[Dictionary] = []
var _next_beat: int = 0
var _beat_timer: Timer = null         # 只在真时序播放路径创建 + add_child，避免快照路径留孤儿 Node
var _paused := false
var _cue_ledger: Array[String] = []
var _topology_layout: Dictionary = {}
var _move_path: Line2D = null
var _move_target: ColorRect = null
var _move_ghost: Panel = null
var _display_positions: Dictionary = {}
var _active_planned_route: Array = []
var _active_executed_route: Array = []
var _active_route_actor := ""
var _active_route_root: Node2D = null
var _obstacle_nodes: Dictionary = {}
var _active_obstacle_badges: Dictionary = {}
var _contact_cue_ledger: Array[Dictionary] = []
var _animation_cue_ledger: Array[Dictionary] = []
var _active_contact_node: Line2D = null
var _battle_visual_catalog: Dictionary = {}
var _battle_visual_active := false
var _battle_character_by_unit: Dictionary = {}
var _battle_facing_by_unit: Dictionary = {}
var _battle_motion_tweens: Dictionary = {}
var _battle_motion_endpoints: Dictionary = {}
var _battle_animation_tokens: Dictionary = {}
var _battle_obstacle_art: Dictionary = {}
var _room_active := false
var _room_layout_ready := false
var _room_root: Node2D = null
var _room_restore: Array[Dictionary] = []


func enter(context: Dictionary) -> void:
	_setup_dict = context.get("setup", {})
	# **报告是下推来的，不是这里算出来的**（D-10）。与 Main 落账/追捕回写用的是同一个 dict 对象，
	# 故「屏上打赢了、存档记了输」在结构上不可能发生 —— 而不是靠「两次 resolve 用了同一个 seed」。
	var pushed: Variant = context.get("report", {})
	_report = pushed if pushed is Dictionary else {}
	_return_screen = String(context.get("return_screen", SkeletonScreen.MENU))
	_presentation_role = String(context.get("presentation_role", ""))
	# 地点（`enc.*`）只用来选背景。镇内战斗与菜单战斗没有世界地点，留空 → 照旧按模板/拓扑查。
	_world_encounter_id = String(context.get("world_encounter_id", ""))
	_beat_override = int(context.get("beat", -1))
	_snapshot_requested = context.has("beat")
	_battle_visuals_requested = bool(context.get("battle_visuals_enabled", true))
	# **Q-1 战利品**：Main 已经翻好的中文名列表（`SkeletonMain._loot_names`）。屏只把它交给渲染器，
	# 不查目录、不认识 `item.*` —— 同 `report` 是下推来的、屏不 resolve 的分工。
	# 没这个键 = 没掉东西（boss/追捕/菜单战斗/`shot_runner` 那条注入路径）→ 战报少一行，其余逐位不变。
	var got: Variant = context.get("spoils", [])
	_spoils = got if got is Array else []


func _ready() -> void:
	# ResultBanner is a Field child overlay; restore the unique-name lookup after
	# SceneTree ownership is established so existing projection tests and callers
	# can continue to address the stable `%ResultBanner`/`%ResultText` names.
	_result_banner.unique_name_in_owner = true
	_result_text.unique_name_in_owner = true
	_back.pressed.connect(_on_back_pressed)
	_pause.pressed.connect(_on_pause_pressed)
	_back.grab_focus()
	# Keyboard/gamepad path to provenance mid-fight: focusing the header swaps the action
	# line for the provenance text; leaving restores the live replay line.
	_encounter_header.focus_mode = Control.FOCUS_ALL
	_encounter_header.focus_entered.connect(_on_header_focus_entered)
	_encounter_header.focus_exited.connect(_on_header_focus_exited)
	for control in [_back, _pause, _report_button]:
		(control as Control).focus_neighbor_top = (control as Control).get_path_to(_encounter_header)
	_encounter_header.focus_neighbor_bottom = _encounter_header.get_path_to(_back)
	_report_button.pressed.connect(_on_report_pressed)
	_report_close.pressed.connect(_close_report)
	_report_detail.gui_input.connect(_on_report_input)
	_report_close.gui_input.connect(_on_report_input)
	_report_button.text = String(SkeletonBattleLog.UI["battle_report"])
	_report_close.text = String(SkeletonBattleLog.UI["battle_report_close"])
	_report_button.disabled = true
	_report_dialog.hide()
	_report_detail.text = ""
	_log.text = String(SkeletonBattleLog.UI["battle_log_ready"])
	if not _setup_dict.is_empty():
		_setup = EncounterSetup.from_dict(_setup_dict)
	if _setup != null and not _report.is_empty() and not _report.has("error"):
		var libs := BattleAssembler.load_libs()
		_arena = BattleAssembler.load_arena(_setup.topology_id)
		_names = SkeletonBattleLog._name_maps(_setup, libs)
	else:
		var diagnostic: Dictionary = _report if _report.has("error") else {"error": NO_REPORT_HINT}
		_log.text = SkeletonBattleLog.to_bbcode(SkeletonBattleLog.render_lines(diagnostic, null, {}, null))
	_log.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	_log.scroll_active = true
	# At the readable 12px size the dock shows ~2 lines; keep the newest event in view.
	_log.scroll_following = true
	_log.add_theme_font_size_override("normal_font_size", LOG_FONT_SIZE)
	_render_encounter_header()
	_provenance.text = String(SkeletonBattleLog.UI[
		"battle_provenance_rival" if _presentation_role == SkeletonMain.BATTLE_ROLE_RIVAL
		else "battle_provenance_generic"])
	# Provenance is audit text, not a HUD row: it rides on the header as a hover tooltip.
	_encounter_header.tooltip_text = _provenance.text
	_encounter_header.mouse_filter = Control.MOUSE_FILTER_PASS
	# Missing battle data keeps the long-standing "renderer only" diagnostic.
	# Once a real report exists, presentation provenance is mandatory and is
	# validated before any defeat panel or replay can be rendered.
	if _setup == null or _report.is_empty() or _report.has("error"):
		return
	if not SkeletonMain.BATTLE_PRESENTATION_ROLES.has(_presentation_role):
		_log.text = "[color=red]%s[/color]" % [SkeletonBattleLog.UI["battle_role_error"]]
		return
	_turn_text.text = "%s · %s" % [SkeletonBattleLog.UI["battle_playback"], SkeletonBattleLog.UI["battle_ready"]]
	_action_text.text = ""
	# Historical formatter-only tests use deliberately partial report fixtures. They still exercise the
	# text/defeat facade, but are not product-playable BattleReports and therefore do not enter replay.
	# Any report carrying the production provenance fields below must pass the strict projector.
	if not _report.has_all(["final_state_hash", "final_state", "objective_result"]):
		_render_defeat_feedback()
		return
	if _arena == null:
		_projection_failed("battle replay topology arena is unavailable")
		return
	_spatial_mode = typeof(_report.get("schema_version")) == TYPE_INT \
		and int(_report["schema_version"]) == SPATIAL_REPORT_SCHEMA_VERSION
	if _spatial_mode and _arena.schema_version != SPATIAL_ARENA_SCHEMA_VERSION:
		_projection_failed("battle replay spatial report requires arena schema v2")
		return
	var projected: Variant = _project_report_for_presentation()
	if projected == null:
		_projection_failed("battle replay projection rejected report")
		return
	_replay = projected
	_load_battle_visual_pack()
	# The hand-authored teahouse room is registered to the original 640x360
	# Field rectangle. Keep its compact header spacing even though the shared
	# Battle layout now gives other encounters more breathing room above Arena.
	if _presentation_role == SkeletonMain.BATTLE_ROLE_QINGHE_RESIDENT_VIOLENCE \
			and QingheTeahouseRoomManifest.supports_arena(_arena, _replay):
		(get_node("Margin") as MarginContainer).add_theme_constant_override("margin_top", 0)
		(get_node("Margin/Box") as VBoxContainer).add_theme_constant_override("separation", 1)
		# The compact row keeps the authored Field at y=51, but the 12px glyphs
		# touch the viewport's top edge. Draw the same title 1px lower without
		# adding a row or changing the focusable header's layout contract.
		_encounter_header.add_theme_color_override("font_color", Color.TRANSPARENT)
		var room_title := Label.new()
		room_title.name = "TeahouseEncounterTitle"
		room_title.position = Vector2(6, 1)
		room_title.size = Vector2(628, 13)
		room_title.text = _encounter_header.text
		room_title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		room_title.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
		room_title.mouse_filter = Control.MOUSE_FILTER_IGNORE
		room_title.add_theme_font_size_override("font_size", 11)
		room_title.z_index = 20
		add_child(room_title)
	if not _spatial_mode:
		# Complete-report observations wait for the applied result.
		_defeat_feedback.text = ""
	var replay_source := _replay["source"] as Dictionary
	_set_backdrop(_world_encounter_id, String(replay_source["encounter_id"]),
		String(replay_source["topology_id"]))
	_set_result_banner(String(_report["result"]))
	_style_chrome()
	_draw_topology()
	_build_cards(_replay["units"])
	if (_replay["units"] as Array).size() > 4:
		# Six-actor boards keep the same rails/arena/log/control topology; the optional
		# defeat-observation appendix yields its vertical slot so the full composition
		# remains inside native 640x360 without hiding required controls.
		_defeat_feedback_panel.visible = false
		_defeat_feedback_panel.custom_minimum_size = Vector2.ZERO
		_encounter_header.add_theme_font_size_override("font_size", HEADER_FONT_SIZE)
		_turn_text.add_theme_font_size_override("font_size", HEADER_FONT_SIZE)
		_action_text.add_theme_font_size_override("font_size", HEADER_FONT_SIZE)
		_log.custom_minimum_size = Vector2(_log.custom_minimum_size.x, 48)
		_log.position.y = minf(_log.position.y, _field.size.y - 48.0)
	_beats.assign(_replay["beats"])
	# Arena 是 HBoxContainer，方块刚 add_child 那一刻其 global_position 还没经过布局引擎的排布——
	# 同帧读它会读到陈旧值/(0,0)，飘字会摆错位置（跟 duel_rival --beat 快照实测过，未修前飘字全糊在
	# 左上角看不见）。等一帧让容器完成排布，global_position 才是真值。真时序播放（Timer）不受影响
	# （wait_time 远大于一帧），只有 --beat 的同步快照路径踩这个坑。
	await get_tree().process_frame
	_layout_field_markers()
	_room_layout_ready = true
	set_notify_transform(true)
	# Observe the existing layout chain without another frame, Timer or replay step.
	var room_ancestor: Node = _field
	while room_ancestor is Control:
		(room_ancestor as Control).item_rect_changed.connect(_refresh_room_visuals)
		if room_ancestor == self:
			break
		room_ancestor = room_ancestor.get_parent()
	get_viewport().size_changed.connect(_refresh_room_visuals)
	_refresh_room_visuals()
	if _snapshot_requested:
		if _beat_override >= 0:
			_apply_beats_up_to(_beat_override)
	else:
		_start_playback()


## Keep the RefCounted projection source out of `_ready`'s coroutine frame. A live
## battle can be replaced before the layout-frame await resumes; retaining the
## source in a local across that await leaks the EncounterSetup script resource.
func _project_report_for_presentation() -> Variant:
	if _spatial_mode:
		return SkeletonBattleReplay.project(_report, _arena)
	return SkeletonBattleReplay.project(_report, _setup)


func _projection_failed(message: String) -> void:
	_projection_error = message
	_replay.clear()
	_beats.clear()
	_log.text = SkeletonBattleLog.to_bbcode(SkeletonBattleLog.render_lines(
		{"error": message}, null, {}, null))


## Admit the independent battle pack only after strict replay projection and an
## exact report/arena topology match. Failure leaves every existing fallback
## intact and does not interfere with report playback.
func _load_battle_visual_pack() -> void:
	_battle_visual_active = false
	_battle_visual_catalog.clear()
	if not _battle_visuals_requested or not _spatial_mode or _arena == null:
		return
	var source_v: Variant = _replay.get("source")
	if typeof(source_v) != TYPE_DICTIONARY \
			or String((source_v as Dictionary).get("topology_id", "")) != _arena.id:
		return
	var loaded := QingheBattleVisualManifest.load_default()
	if not bool(loaded.get("admitted", false)):
		return
	var catalog_v: Variant = loaded.get("catalog")
	if typeof(catalog_v) != TYPE_DICTIONARY:
		return
	_battle_visual_catalog = (catalog_v as Dictionary).duplicate(true)
	_battle_visual_active = true


## New room resources are admitted as one optional visual unit after the real
## layout settles. The existing obstacle slot keeps its traversal panel/badge.
func _refresh_room_visuals() -> void:
	if not _room_layout_ready or not is_inside_tree():
		return
	var supported := _battle_visuals_requested and _battle_visual_active and _spatial_mode \
		and not _replay.is_empty() and _projection_error.is_empty() \
		and SkeletonMain.BATTLE_PRESENTATION_ROLES.has(_presentation_role) \
		and QingheTeahouseRoomManifest.supports_arena(_arena, _replay) \
		and QingheTeahouseRoomManifest.supports_geometry(self, _field, _topology_layout)
	if not supported:
		_clear_room_visuals()
		return
	if _room_active:
		return
	# Do not clear baseline fills until all ten imported textures and four actual
	# legacy slots exist. A bad resource cannot leave a partially installed room.
	var kit := QingheTeahouseRoomManifest.load_default()
	if not kit["admitted"]:
		return
	for key in ["tea_counter", "teahouse_partition_upper", "teahouse_partition_lower", "east_tea_table"]:
		if not is_instance_valid(_battle_obstacle_art.get(key)) \
				or (_battle_obstacle_art[key] as Node).is_queued_for_deletion():
			return
	_room_root = QingheTeahouseRoomManifest.RoomLayer.new()
	_room_root.name = "TeahouseRoom"
	_field.add_child(_room_root)
	# Effective z0 follows the opaque root backgrounds, before Zone/Cell siblings.
	_field.move_child(_room_root, 0)
	for child in _field.get_children():
		if child is ColorRect and (child.name == "FieldBackdrop" or child.name.begins_with("Zone_")):
			_room_restore.append({"node": child, "color": child.color})
			child.color = Color(child.color, 0.0)
			for cell in child.get_children():
				if cell is Panel and cell.name.begins_with("Cell_"):
					var original: StyleBoxFlat = cell.get_theme_stylebox("panel")
					_room_restore.append({"node": cell, "style": original})
					var quiet := original.duplicate() as StyleBoxFlat
					quiet.bg_color.a = 0.0
					quiet.border_color.a = 0.16
					cell.add_theme_stylebox_override("panel", quiet)
	for entry in kit["files"]:
		var id: String = entry["id"]
		var texture: Texture2D = kit["textures"][id]
		if id.begins_with("furniture."):
			var picture: TextureRect = _battle_obstacle_art[id.trim_prefix("furniture.")]
			var panel := picture.get_parent() as Panel
			var original := panel.get_theme_stylebox("panel") as StyleBoxFlat
			_room_restore.append({"node": panel, "style": original})
			var grounded := original.duplicate() as StyleBoxFlat
			grounded.bg_color.a = 0.0
			# Keep the independent costly/blocked border color and corner shape;
			# only the backplate fill yields to the furniture's contact shadow.
			panel.add_theme_stylebox_override("panel", grounded)
			_room_restore.append({"node": picture, "texture": picture.texture,
				"position": picture.position, "size": picture.size})
			picture.texture = texture
			picture.position = Vector2(-2, -2)
			picture.size = Vector2(50, 50)
		else:
			var picture := TextureRect.new()
			picture.name = id.replace(".", "_")
			if id in ["floor", "perimeter"]:
				var atlas := AtlasTexture.new()
				atlas.atlas = texture
				atlas.region = Rect2(62, 51, 516, 260)
				picture.texture = atlas
			else:
				picture.texture = texture
			var rect: Array = entry["field_rect"]
			picture.position = Vector2(rect[0], rect[1])
			picture.size = Vector2(rect[2], rect[3])
			picture.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
			picture.stretch_mode = TextureRect.STRETCH_KEEP_CENTERED
			picture.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
			picture.mouse_filter = Control.MOUSE_FILTER_IGNORE
			_room_root.add_child(picture)
	_room_active = true
	_room_root.geometry_changed.connect(_refresh_room_visuals)
	# Prime the inherited transform even in a headless/non-drawing viewport so
	# subsequent Field transforms invalidate this observer before stale drawing.
	_room_root.get_global_transform()


func _clear_room_visuals() -> void:
	_room_active = false
	for entry in _room_restore:
		var node: Node = entry["node"]
		if not is_instance_valid(node) or node.is_queued_for_deletion():
			continue
		if entry.has("color"):
			node.color = entry["color"]
		elif entry.has("style"):
			(node as Panel).add_theme_stylebox_override("panel", entry["style"])
		else:
			node.texture = entry["texture"]
			node.position = entry["position"]
			node.size = entry["size"]
	_room_restore.clear()
	if is_instance_valid(_room_root):
		_room_root.get_parent().remove_child(_room_root)
		_room_root.queue_free()
	_room_root = null


func _exit_tree() -> void:
	_room_layout_ready = false
	_room_active = false
	_room_restore.clear()
	_room_root = null


func _notification(what: int) -> void:
	if what == NOTIFICATION_TRANSFORM_CHANGED and _room_layout_ready:
		_refresh_room_visuals()


func _render_encounter_header() -> void:
	var encounter_name := "?" if _setup == null else _setup.display_name
	var key := String(SkeletonBattleLog.BATTLE_ROLE_UI_KEY.get(
		_presentation_role, "battle_role_unknown"))
	_encounter_header.text = String(SkeletonBattleLog.UI[key]) % [encounter_name]


## 把下推来的 report 渲染成文本战报；顺手把归一化后的 setup 存进成员字段供色块/飘字复用。
## 失败一律**返回可读文本而非崩**：战报是表现层，内容坏了要让人看见坏在哪，而不是白屏
## （各 loader 自身已 push_error 记录细节）。
##
## **没有 report 就演不出战报**（D-10 的那条性质，故意做成硬失败而不是「那我自己算一场」）：
## 一旦有人把 `BattleSim.resolve` 加回本屏，这条错误分支就再也走不到 —— 门
## `test_skeleton_main.test_battle_screen_cannot_conjure_a_battle_without_a_report` 会红。
func _render() -> String:
	if not _setup_dict.is_empty():
		_setup = EncounterSetup.from_dict(_setup_dict)
	if _setup == null or _report.is_empty():
		return SkeletonBattleLog.to_bbcode(SkeletonBattleLog.render_lines(
			{"error": NO_REPORT_HINT}, null, {}, null))
	# 查名字用（把 report 里的 ID 翻成中文）——不参与结算。
	var libs: Dictionary = BattleAssembler.load_libs()
	_arena = BattleAssembler.load_arena(_setup.topology_id)
	_names = SkeletonBattleLog._name_maps(_setup, libs)
	var body := SkeletonBattleLog.to_bbcode(SkeletonBattleLog.render_lines(_report, _setup, libs, _arena, _spoils))
	# The header tooltip is mouse-only; the keyboard/gamepad-reachable report repeats it first.
	if _provenance != null and not _provenance.text.is_empty():
		body = "[color=#a89c84]%s[/color]
%s" % [_provenance.text.replace("[", "[lb]"), body]
	return body


## Both playback paths call this after the beat's persistent effects are applied.
## Empty cues carry no readable claim; no future event or final formatter is read.
func _append_applied_event(beat: Dictionary) -> void:
	var cue := String(beat.get("text", "")).strip_edges()
	if cue.is_empty():
		return
	var units: Dictionary = _names.get("units", {})
	var actor := String(beat.get("actor_id", ""))
	var target := String(beat.get("target_id", ""))
	var names: Array[String] = []
	if not actor.is_empty():
		names.append(String(units.get(actor, actor)))
	if not target.is_empty() and target != actor:
		names.append(String(units.get(target, target)))
	var line := cue if names.is_empty() else "%s %s" % [" → ".join(names), cue]
	# Projected display strings are text, never markup or extra log rows.
	line = line.replace("\n", " ").replace("\r", " ").replace("[", "[lb]")
	_event_lines.append(line)
	if _event_lines.size() > 3:
		_event_lines.pop_front()
	_log.text = "\n".join(_event_lines)


func _complete_report() -> void:
	if _result_applied:
		return
	_result_applied = true
	if not _spatial_mode:
		_render_defeat_feedback()
	_report_detail.text = _render()
	if not _defeat_feedback.text.is_empty():
		_report_detail.text += "\n\n" + _defeat_feedback.text
	_report_button.disabled = false


func _on_report_pressed() -> void:
	if not _result_applied or _replay.is_empty() or not _projection_error.is_empty():
		return
	_report_dialog.show()
	_report_detail.scroll_to_line(0)
	_report_close.grab_focus()


func _close_report() -> void:
	_report_dialog.hide()
	_report_button.grab_focus()


func _on_report_input(event: InputEvent) -> void:
	if not _report_dialog.visible or not event is InputEventKey or not event.is_pressed():
		return
	if event.is_action("ui_cancel"):
		_close_report()
		get_viewport().set_input_as_handled()


## R10-13：只从本屏正在播放的**同一份 report**投影一次，再交纯 formatter。context 不接受
## `defeat_observations`，故调用方无法把 A 战的观察与 B 战 report 拼在一起。panel 只负责可见性/落位；
## code 翻译、闭集形状、loss-only 与 max-3 都在 SkeletonBattleLog，事件判据全在 combat facade。
func _render_defeat_feedback() -> void:
	_defeat_feedback_panel.visible = false
	_defeat_feedback.text = ""
	if _report.is_empty() or _report.has("error"):
		return
	var observations: Variant = CbtDefeatAnalysis.project(_report)
	var lines: Array[String] = SkeletonBattleLog.render_defeat_observations(
		String(_report.get("result", "")), observations)
	if lines.is_empty():
		return
	_defeat_feedback.text = "\n".join(lines)
	_defeat_feedback_panel.visible = false


# ---------- 色块 ----------
# Historical source-boundary marker retained for focused tests; the product implementation below is
# now a real replay board rather than bare color blocks.
# ---------- 战盘：背景、阵位卡、血条 ----------

func _set_backdrop(world_encounter_id: String, encounter_id: String, topology_id: String) -> void:
	var base := String(WORLD_ENCOUNTER_BACKDROP.get(world_encounter_id,
		ENCOUNTER_BACKDROP.get(encounter_id, TOPOLOGY_BACKDROP.get(topology_id, ""))))
	var path := BACKDROP_DIR + base + ".png"
	if base.is_empty() or not ResourceLoader.exists(path, "Texture2D"):
		_backdrop.visible = false
		return
	_backdrop.texture = load(path) as Texture2D
	_backdrop.modulate = BACKDROP_DIM
	_backdrop.visible = true


func _set_result_banner(result: String) -> void:
	_prepared_result = result
	var base := "victory" if result == "win" else ("defeat" if result == "lose" else "")
	var path := BANNER_DIR + base + ".png"
	if base.is_empty() or not ResourceLoader.exists(path, "Texture2D"):
		_result_banner.visible = false
		return
	_result_banner.texture = load(path) as Texture2D
	_result_text.text = String(SkeletonBattleLog.RESULT_TEXT.get(result, result))
	_result_text.add_theme_color_override("font_color", GOLD if result == "win" else LACQUER)
	# The report already knows the outcome, but the replay must not spoil it before the final beat.
	_result_banner.visible = false


func _reveal_result(animate: bool) -> void:
	if _result_banner.texture == null:
		return
	_result_banner.visible = true
	if _log != null:
		_log.custom_minimum_size.y = 48.0
		_log.size.y = 48.0
		# The legacy dock sits on the empty bottom row; grow it upward, never out of the board.
		_log.position.y = minf(_log.position.y, _field.size.y - _log.size.y)
	if not _defeat_feedback.text.is_empty():
		# Terminal observations share the same compact in-board dock as the log;
		# never create a second full-width text surface below the battlefield.
		_defeat_feedback_panel.visible = true
		_defeat_feedback_panel.top_level = true
		_defeat_feedback_panel.custom_minimum_size = Vector2.ZERO
		_defeat_feedback_panel.size = Vector2(_field.size.x, 64.0)
		_defeat_feedback_panel.global_position = _field.global_position + Vector2(0.0, _field.size.y - 64.0)
		_defeat_feedback_panel.modulate.a = 0.0
	if animate:
		_result_banner.modulate.a = 0.0
		var tween := create_tween()
		tween.tween_property(_result_banner, "modulate:a", 1.0, 0.18)


func _style_chrome() -> void:
	_status_text.text = String(SkeletonBattleLog.UI["battle_status"]) % [
		_setup.display_name,
		String(SkeletonBattleLog.OBJECTIVE_TEXT.get(_setup.objective, _setup.objective)),
	]
	_status_text.add_theme_color_override("font_color", PAPER)
	_status_bar.add_theme_stylebox_override("panel", _panel_style(GOLD, 3))
	_status_bar.visible = true
	_log.add_theme_stylebox_override("normal", _panel_style(GOLD, 4))
	_log.add_theme_color_override("default_color", PAPER)
	_log.add_theme_font_size_override("normal_font_size", LOG_FONT_SIZE)
	var detail_style := _panel_style(GOLD, 8)
	detail_style.bg_color = INK
	_report_dialog.add_theme_stylebox_override("panel", detail_style)


func _panel_style(border: Color, margin: int) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(CHARCOAL.r, CHARCOAL.g, CHARCOAL.b, 0.62)
	sb.set_border_width_all(1)
	sb.border_color = border
	sb.set_content_margin_all(margin)
	return sb


func _card_style(border: Color) -> StyleBoxFlat:
	return _panel_style(border, 2)


func _build_cards(units: Array) -> void:
	_player_col.custom_minimum_size = Vector2(RAIL_WIDTH, 0)
	_enemy_col.custom_minimum_size = Vector2(RAIL_WIDTH, 0)
	_player_col.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	_enemy_col.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	for c in _player_col.get_children():
		c.queue_free()
	for c in _enemy_col.get_children():
		c.queue_free()
	_blocks.clear()
	_portraits.clear()
	_sprite_base.clear()
	_hp_fills.clear()
	_hp_max.clear()
	_hp_labels.clear()
	_state_labels.clear()
	_field_markers.clear()
	_field_sprites.clear()
	_portrait_textures.clear()
	_cards.clear()
	_display_positions.clear()
	_active_obstacle_badges.clear()
	_contact_cue_ledger.clear()
	_animation_cue_ledger.clear()
	_battle_character_by_unit.clear()
	_battle_facing_by_unit.clear()
	_battle_motion_tweens.clear()
	_battle_motion_endpoints.clear()
	_battle_animation_tokens.clear()
	for marker in _field.get_children():
		if marker == _room_root:
			continue
		if marker.name != "FieldBackdrop" and marker.name != "FieldHeader" and marker.name != "Centerline" and marker.name != "ResultBanner" and marker.name != "Log" and not marker.name.begins_with("Zone_") and not marker.name.begins_with("BlockedCell_") and not marker.name.begins_with("Portal_") and not marker.name.begins_with("Contact_") and not marker.name.begins_with("Obstacle_"):
			marker.queue_free()
	var p_idx := 0
	var e_idx := 0
	var compact_rail := true
	var ultra_compact_rail := units.size() > 4
	for u in units:
		var unit: Dictionary = u
		var id: String = String(unit["unit_id"])
		var side: String = String(unit["side"])
		var col: VBoxContainer = _player_col
		var tag: String
		if side == "player":
			p_idx += 1
			tag = String(SkeletonBattleLog.UI["battle_player_tag"]) % [p_idx]
		else:
			col = _enemy_col
			e_idx += 1
			tag = String(SkeletonBattleLog.UI["battle_enemy_tag"]) % [e_idx]
		_hp_max[id] = int(unit["hp_max"])
		_battle_character_by_unit[id] = String(unit["character_id"])
		_battle_facing_by_unit[id] = QingheBattleVisualConsumer.DEFAULT_FACING
		var display_name := String((_names.get("units", {}) as Dictionary).get(id, String(unit["character_id"])))
		col.add_child(_make_card(id, side, tag, display_name, String(unit["character_id"]),
			int(unit["hp_start"]), int(unit["hp_max"]), compact_rail, ultra_compact_rail))
		_make_field_marker(unit, display_name)
	_sort_field_markers_by_depth()
	_field_header.text = String(SkeletonBattleLog.UI["battle_field_header"])


## Markers share one sibling range; re-order them by feet y so a fighter standing in a
## lower cell always draws over the head of the one above it.
func _sort_field_markers_by_depth() -> void:
	var markers: Array = []
	var slots: Array[int] = []
	for marker_v in _field_markers.values():
		var marker := marker_v as Control
		if is_instance_valid(marker) and marker.get_parent() == _field:
			markers.append(marker)
			slots.append(marker.get_index())
	if markers.size() < 2:
		return
	slots.sort()
	markers.sort_custom(_marker_depth_less)
	for i in range(markers.size()):
		_field.move_child(markers[i] as Control, slots[i])


static func _marker_depth_less(a: Control, b: Control) -> bool:
	if not is_equal_approx(a.position.y, b.position.y):
		return a.position.y < b.position.y
	return a.position.x < b.position.x


func _make_field_marker(unit: Dictionary, display_name: String) -> void:
	var id := String(unit["unit_id"])
	var side := String(unit["side"])
	var position_unit: Dictionary = unit.duplicate(true)
	if not _spatial_mode and _setup != null:
		for setup_unit_v in _setup.units:
			var setup_unit: Dictionary = setup_unit_v
			if String(setup_unit["id"]) == id:
				position_unit["zone"] = String(setup_unit["zone"])
				position_unit["cell"] = (setup_unit["cell"] as Array).duplicate()
				break
	var marker := ColorRect.new()
	marker.name = "Marker_" + id.replace(".", "_")
	marker.color = Color(0.05, 0.06, 0.06, 0.18)
	marker.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	marker.custom_minimum_size = ACTOR_MARKER_SIZE
	marker.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_field.add_child(marker)
	if _spatial_mode:
		marker.visible = false
		marker.position = Vector2(-10000.0, -10000.0)
	else:
		var marker_pos := _topology_position(position_unit)
		marker.position = marker_pos
	var battle_descriptor := _battle_frame_descriptor(id, "idle", 0)
	if not battle_descriptor.is_empty():
		var sprite := TextureRect.new()
		sprite.name = "BattleActorSprite"
		sprite.position = Vector2((ACTOR_MARKER_SIZE.x - 48.0) / 2.0, 0.0)
		sprite.size = Vector2(48.0, 48.0)
		sprite.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		sprite.stretch_mode = TextureRect.STRETCH_KEEP_CENTERED
		sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
		sprite.mouse_filter = Control.MOUSE_FILTER_IGNORE
		sprite.z_index = 1
		marker.add_child(sprite)
		_field_sprites[id] = sprite
		_set_battle_sprite_descriptor(id, battle_descriptor)
	else:
		var texture_v: Variant = _portrait_textures.get(id, null)
		if texture_v is Texture2D or texture_v is AtlasTexture:
			var sprite := TextureRect.new()
			sprite.texture = texture_v
			sprite.set_anchors_preset(Control.PRESET_FULL_RECT)
			sprite.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
			sprite.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
			# Native 1:1 pixels, feet on the cell floor; the head may rise into the cell
			# above, and depth ordering keeps the nearer (lower) fighter in front.
			marker.color = Color(0, 0, 0, 0)
			sprite.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
			sprite.mouse_filter = Control.MOUSE_FILTER_IGNORE
			marker.add_child(sprite)
			_field_sprites[id] = sprite
		else:
			_add_neutral_silhouette(marker, false)
	_field_markers[id] = marker
	_blocks[id] = marker


func _is_battle_actor_bound(unit_id: String) -> bool:
	if not _battle_visual_active or not _battle_character_by_unit.has(unit_id):
		return false
	return not QingheBattleVisualConsumer.actor_for_character_id(
		String(_battle_character_by_unit[unit_id]), _battle_visual_catalog).is_empty()


func _battle_frame_descriptor(unit_id: String, clip_id: String, ordinal: int) -> Dictionary:
	if not _is_battle_actor_bound(unit_id):
		return {}
	return QingheBattleVisualConsumer.frame_descriptor(
		String(_battle_character_by_unit[unit_id]), clip_id,
		String(_battle_facing_by_unit.get(unit_id,
			QingheBattleVisualConsumer.DEFAULT_FACING)), ordinal, _battle_visual_catalog)


func _atlas_texture_from_descriptor(descriptor: Dictionary) -> AtlasTexture:
	var path := String(descriptor.get("atlas_path", ""))
	var region_v: Variant = descriptor.get("region")
	if path.is_empty() or typeof(region_v) != TYPE_ARRAY \
			or (region_v as Array).size() != 4 \
			or not ResourceLoader.exists(path, "Texture2D"):
		return null
	var source := load(path) as Texture2D
	if source == null:
		return null
	var region: Array = region_v
	var atlas := AtlasTexture.new()
	atlas.atlas = source
	atlas.region = Rect2(int(region[0]), int(region[1]), int(region[2]), int(region[3]))
	atlas.filter_clip = true
	return atlas


func _set_battle_sprite_descriptor(unit_id: String, descriptor: Dictionary) -> bool:
	if descriptor.is_empty() or not _field_sprites.has(unit_id):
		return false
	var sprite := _field_sprites[unit_id] as TextureRect
	if sprite.name != "BattleActorSprite":
		return false
	var atlas := _atlas_texture_from_descriptor(descriptor)
	if atlas == null:
		return false
	sprite.texture = atlas
	sprite.position = Vector2((ACTOR_MARKER_SIZE.x - 48.0) / 2.0, 0.0)
	sprite.size = Vector2(48.0, 48.0)
	sprite.scale = Vector2.ONE
	sprite.pivot_offset = Vector2(float(descriptor["pivot"][0]),
		float(descriptor["pivot"][1]))
	sprite.set_meta("character_id", String(descriptor.get("character_id", "")))
	sprite.set_meta("clip_id", String(descriptor.get("clip_id", "")))
	sprite.set_meta("facing", String(descriptor.get("facing", "")))
	sprite.set_meta("frame_ordinal", int(descriptor.get("frame_ordinal", -1)))
	sprite.set_meta("region", (descriptor.get("region", []) as Array).duplicate())
	return true


func _set_battle_actor_clip(unit_id: String, clip_id: String, ordinal: int = 0) -> bool:
	return _set_battle_sprite_descriptor(unit_id,
		_battle_frame_descriptor(unit_id, clip_id, ordinal))


func _next_battle_animation_token(unit_id: String) -> int:
	var token := int(_battle_animation_tokens.get(unit_id, 0)) + 1
	_battle_animation_tokens[unit_id] = token
	return token


func _formation_position(unit: Dictionary, display_name: String) -> Vector2:
	var side := String(unit["side"])
	var cell_v: Variant = unit.get("cell", [0, 0])
	var cell_x := int((cell_v as Array)[0]) if cell_v is Array and (cell_v as Array).size() >= 1 else 0
	var cell_y := int((cell_v as Array)[1]) if cell_v is Array and (cell_v as Array).size() >= 2 else 0
	var order := int(unit.get("wave", 0))
	var x := 18.0 + float((cell_x + order) % 2) * 26.0 if side == "player" else 146.0 - float((cell_x + order) % 2) * 26.0
	var y := 30.0 + float(cell_y % 2) * 48.0
	return Vector2(x, y)


func _topology_position(unit: Dictionary) -> Vector2:
	if _setup == null or _topology_layout.is_empty():
		return _formation_position(unit, String(unit.get("unit_id", "")))
	var zone_id := String(unit.get("zone", ""))
	var cell: Array = unit.get("cell", [0, 0])
	var zone_v: Variant = (_topology_layout.get("zones", {}) as Dictionary).get(zone_id, null)
	if typeof(zone_v) != TYPE_DICTIONARY:
		return _formation_position(unit, String(unit.get("unit_id", "")))
	var cells: Dictionary = zone_v.get("cells", {})
	var cell_size := _topology_cell_size()
	var marker_size := ACTOR_MARKER_SIZE
	var cell_rect: Rect2 = cells.get("%d,%d" % [int(cell[0]), int(cell[1])], Rect2(zone_v["rect"].position, cell_size))
	return Vector2(cell_rect.position.x + (cell_rect.size.x - marker_size.x) / 2.0, cell_rect.end.y - marker_size.y)


func _topology_cell_size() -> Vector2:
	var value: Variant = _topology_layout.get("cell_size", Vector2(18.0, 18.0))
	return value if value is Vector2 else Vector2(float(value), float(value))


static func build_topology_layout(arena: TacticalMapSpec, field_size: Vector2 = Vector2(400, 220)) -> Dictionary:
	if arena == null or arena.zones.is_empty():
		return {}
	if arena.schema_version == SPATIAL_ARENA_SCHEMA_VERSION:
		return _build_spatial_topology_layout(arena, field_size)
	return _build_legacy_topology_layout(arena, field_size)


## Frozen report-v2 board geometry. Spatial report work must not move legacy fixtures.
static func _build_legacy_topology_layout(arena: TacticalMapSpec, field_size: Vector2) -> Dictionary:
	var margin := 4.0
	var header_height := 0.0
	var available_width := maxf(1.0, field_size.x - margin * 2.0)
	var available_height := maxf(1.0, field_size.y - header_height - margin)
	# Square cells sized by height: the 32x48 pixel cast reads at 1:1 and the spare
	# width becomes side gutters for the rosters instead of stretched cells under them.
	var side := maxf(18.0, floor(minf(available_width / float(BOARD_COLUMNS), available_height / float(BOARD_ROWS))))
	var cell_size := Vector2(side, side)
	var board_size := Vector2(cell_size.x * BOARD_COLUMNS, cell_size.y * BOARD_ROWS)
	var board_origin := Vector2((field_size.x - board_size.x) / 2.0, header_height + (available_height - board_size.y) / 2.0)
	var origins := {
		"exit_front": Vector2(4, 0),
		"enemy_rear": Vector2(3, 1),
		"enemy_left": Vector2(0, 3),
		"player_pocket": Vector2(3, 3),
		"enemy_right": Vector2(7, 3),
		# narrow_alley: exit behind the player, enemies pressing from the far mouth.
		"exit_far": Vector2(2, 3),
		"player_stand": Vector2(4, 2),
		"alley_entrance": Vector2(6, 2),
		# standoff: two 3x3 lines facing across a one-column gap.
		"player_line": Vector2(1, 2),
		"enemy_line": Vector2(5, 2),
	}
	var fallback := _legacy_fallback_origins(arena, origins)
	var zones := {}
	for zone in arena.zones:
		var zone_id := String(zone["id"])
		var width := int(zone["width"])
		var height := int(zone["height"])
		var grid_origin: Vector2 = origins.get(zone_id, fallback.get(zone_id, Vector2(0, 0)))
		var rect := Rect2(board_origin + Vector2(grid_origin.x * cell_size.x, grid_origin.y * cell_size.y), Vector2(float(width) * cell_size.x, float(height) * cell_size.y))
		var cells := {}
		for cy in range(height):
			for cx in range(width):
				cells["%d,%d" % [cx, cy]] = Rect2(rect.position + Vector2(float(cx) * cell_size.x, float(cy) * cell_size.y), cell_size)
		zones[zone_id] = {"id": zone_id, "owner": String(zone["owner"]), "width": width, "height": height, "rect": rect, "cells": cells}
	return {"cell_size": cell_size, "zones": zones, "total_columns": BOARD_COLUMNS, "max_rows": BOARD_ROWS,
		"grid_columns": BOARD_COLUMNS, "grid_rows": BOARD_ROWS, "board_origin": board_origin, "board_size": board_size}


## Zones without an authored slot are packed left-to-right (player, neutral,
## enemy) with one-column gaps and centred vertically, so an unknown v1 arena
## never collapses every zone onto grid (0,0).
static func _legacy_fallback_origins(arena: TacticalMapSpec, known: Dictionary) -> Dictionary:
	var pending: Array = []
	for owner in ["player", "neutral", "enemy"]:
		for zone in arena.zones:
			if String(zone["owner"]) == owner and not known.has(String(zone["id"])):
				pending.append(zone)
	for zone in arena.zones:
		if not pending.has(zone) and not known.has(String(zone["id"])):
			pending.append(zone)
	var result := {}
	if pending.is_empty():
		return result
	var span := -1
	for zone in pending:
		span += int(zone["width"]) + 1
	var x := maxi(0, (BOARD_COLUMNS - span) / 2)
	for zone in pending:
		var y := maxi(0, (BOARD_ROWS - int(zone["height"])) / 2)
		result[String(zone["id"])] = Vector2(x, y)
		x += int(zone["width"]) + 1
	return result


## TacticalMapSpec v2 already owns one integer coordinate system through every
## zone's authored origin. The renderer only scales that grid into the field.
static func _build_spatial_topology_layout(arena: TacticalMapSpec, field_size: Vector2) -> Dictionary:
	var min_x := 2147483647
	var min_y := 2147483647
	var max_x := -2147483648
	var max_y := -2147483648
	for zone_v in arena.zones:
		var zone: Dictionary = zone_v
		var origin: Array = zone["origin"]
		min_x = mini(min_x, int(origin[0]))
		min_y = mini(min_y, int(origin[1]))
		max_x = maxi(max_x, int(origin[0]) + int(zone["width"]))
		max_y = maxi(max_y, int(origin[1]) + int(zone["height"]))
	var columns := maxi(1, max_x - min_x)
	var rows := maxi(1, max_y - min_y)
	var margin := 4.0
	var available := Vector2(maxf(1.0, field_size.x - margin * 2.0),
		maxf(1.0, field_size.y - margin))
	var scalar := maxf(1.0, floor(minf(available.x / float(columns), available.y / float(rows))))
	var cell_size := Vector2(scalar, scalar)
	var board_size := Vector2(cell_size.x * columns, cell_size.y * rows)
	var board_origin := Vector2((field_size.x - board_size.x) / 2.0,
		(available.y - board_size.y) / 2.0)
	var zones := {}
	for zone_v in arena.zones:
		var zone: Dictionary = zone_v
		var zone_id := String(zone["id"])
		var width := int(zone["width"])
		var height := int(zone["height"])
		var authored_origin: Array = zone["origin"]
		var grid_origin := Vector2(int(authored_origin[0]) - min_x,
			int(authored_origin[1]) - min_y)
		var rect := Rect2(board_origin + Vector2(grid_origin.x * cell_size.x,
			grid_origin.y * cell_size.y), Vector2(width * cell_size.x, height * cell_size.y))
		var cells := {}
		for cy in range(height):
			for cx in range(width):
				cells["%d,%d" % [cx, cy]] = Rect2(rect.position +
					Vector2(cx * cell_size.x, cy * cell_size.y), cell_size)
		zones[zone_id] = {"id": zone_id, "owner": String(zone["owner"]),
			"width": width, "height": height, "origin": authored_origin.duplicate(),
			"grid_origin": grid_origin, "rect": rect, "cells": cells}
	var portals: Array = []
	for edge_v in arena.contact_edges:
		var edge: Dictionary = edge_v
		for portal_v in edge.get("portals", []):
			var portal: Dictionary = portal_v
			var a_cell: Array = portal["a_cell"]
			var b_cell: Array = portal["b_cell"]
			var a_zone: Dictionary = zones[String(edge["a"])]
			var b_zone: Dictionary = zones[String(edge["b"])]
			portals.append({"a": String(edge["a"]), "b": String(edge["b"]),
				"a_cell": a_cell.duplicate(), "b_cell": b_cell.duplicate(),
				"a_rect": (a_zone["cells"] as Dictionary)["%d,%d" % [a_cell[0], a_cell[1]]],
				"b_rect": (b_zone["cells"] as Dictionary)["%d,%d" % [b_cell[0], b_cell[1]]]})
	return {"cell_size": cell_size, "zones": zones, "total_columns": columns,
		"max_rows": rows, "grid_columns": columns, "grid_rows": rows,
		"board_origin": board_origin, "board_size": board_size,
		"grid_min": Vector2i(min_x, min_y), "portals": portals}


func _draw_topology() -> void:
	if _setup == null or _arena == null:
		return
	var arena := _arena
	_topology_layout = build_topology_layout(arena, _field.size if _field.size.x > 0.0 else Vector2(400, 220))
	# Formation-mode divider and caption would sit on top of authored cells; the
	# encounter banner above the board already names the fight.
	(_field.get_node("Centerline") as CanvasItem).visible = _topology_layout.is_empty()
	_field_header.visible = _topology_layout.is_empty()
	if not _topology_layout.is_empty() and arena.schema_version != SPATIAL_ARENA_SCHEMA_VERSION:
		_log.custom_minimum_size = Vector2(LEGACY_LOG_RECT.size.x, 36.0)
		_log.position = LEGACY_LOG_RECT.position
		_log.size = LEGACY_LOG_RECT.size
	var zones_layout: Dictionary = _topology_layout.get("zones", {})
	var zone_edges := {"player": Color("547f68"), "enemy": Color("9b5148"), "neutral": Color("9d8756")}
	var occupied := {}
	for zone_info_v in zones_layout.values():
		var zone_info: Dictionary = zone_info_v
		for cell_key in (zone_info["cells"] as Dictionary).keys():
			var cell_rect: Rect2 = zone_info["cells"][cell_key]
			occupied["%d,%d" % [roundi((cell_rect.position.x - float(_topology_layout["board_origin"].x)) / _topology_cell_size().x), roundi((cell_rect.position.y - float(_topology_layout["board_origin"].y)) / _topology_cell_size().y)]] = true
	_draw_blocked_cells(occupied)
	for zone in arena.zones:
		var zone_id := String(zone["id"])
		var zone_info: Dictionary = zones_layout[zone_id]
		var panel := ColorRect.new()
		panel.name = "Zone_" + zone_id.replace(".", "_")
		panel.color = Color(STONE_BASE.r, STONE_BASE.g, STONE_BASE.b, 0.55)
		panel.position = zone_info["rect"].position
		panel.size = zone_info["rect"].size
		panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
		_field.add_child(panel)
		var label := Label.new()
		var prefix := String(SkeletonBattleLog.UI["zone_exit_prefix"]) if zone_id == arena.exit_zone else (String(SkeletonBattleLog.UI["zone_reinforce_prefix"]) if zone_id in arena.reinforce_zones else "")
		label.text = prefix + String(SkeletonBattleLog.BATTLE_ZONE_TEXT.get(zone_id, SkeletonBattleLog.BATTLE_ZONE_TEXT["unknown"]))
		# A small ink tag centred on the zone's top edge: readable at 12px, allowed to spill past
		# a one-cell zone, and drawn under the fighters (who are added to the field later).
		label.add_theme_font_size_override("font_size", ZONE_LABEL_FONT_SIZE)
		label.add_theme_color_override("font_color", Color(0.9, 0.82, 0.58, 0.92))
		var tag := StyleBoxFlat.new()
		tag.bg_color = Color(INK.r, INK.g, INK.b, 0.72)
		tag.set_content_margin_all(0)
		tag.content_margin_left = 2
		tag.content_margin_right = 2
		label.add_theme_stylebox_override("normal", tag)
		label.mouse_filter = Control.MOUSE_FILTER_IGNORE
		label.clip_text = false
		panel.add_child(label)
		label.size = label.get_combined_minimum_size()
		# Straddle the zone's top border so a fighter's head in the top cell doesn't bury it;
		# never above the field. z 1 lifts it over this zone's cells (fighters still win).
		label.position = Vector2(roundf((panel.size.x - label.size.x) / 2.0),
			maxf(-roundf(label.size.y / 2.0), -panel.position.y))
		label.z_index = 1
		for cell_key in (zone_info["cells"] as Dictionary):
			var cell := Panel.new()
			cell.name = "Cell_" + zone_id.replace(".", "_") + "_" + String(cell_key).replace(",", "_")
			cell.position = zone_info["cells"][cell_key].position - zone_info["rect"].position
			cell.size = zone_info["cells"][cell_key].size - Vector2(1, 1)
			var edge: Color = zone_edges.get(String(zone["owner"]), STONE_EDGE)
			cell.add_theme_stylebox_override("panel", _cell_style(edge, int(cell_key.get_slice(",", 0)) + int(cell_key.get_slice(",", 1))))
			cell.mouse_filter = Control.MOUSE_FILTER_IGNORE
			panel.add_child(cell)
		_add_zone_semantics(panel, zone_id, zone_info["rect"].size, arena)
	if arena.schema_version == SPATIAL_ARENA_SCHEMA_VERSION:
		for portal_v in _topology_layout.get("portals", []):
			var portal: Dictionary = portal_v
			var link := Line2D.new()
			link.name = "Portal_%s_%s_%d_%d" % [String(portal["a"]).replace(".", "_"),
				String(portal["b"]).replace(".", "_"), int((portal["a_cell"] as Array)[0]),
				int((portal["a_cell"] as Array)[1])]
			link.width = 3.0
			link.default_color = Color("a8d4c0")
			link.z_index = 2
			link.points = PackedVector2Array([(portal["a_rect"] as Rect2).get_center(),
				(portal["b_rect"] as Rect2).get_center()])
			link.set_meta("a_position", {"zone": portal["a"], "cell": portal["a_cell"]})
			link.set_meta("b_position", {"zone": portal["b"], "cell": portal["b_cell"]})
			_field.add_child(link)
		_draw_spatial_obstacles(arena)
		return
	for edge in arena.contact_edges:
		var a_info: Dictionary = zones_layout[String(edge["a"])]
		var b_info: Dictionary = zones_layout[String(edge["b"])]
		var link := Line2D.new()
		link.name = "Contact_" + String(edge["a"]).replace(".", "_") + "_" + String(edge["b"]).replace(".", "_")
		link.width = 2.0
		link.default_color = GOLD
		# Same layer as the fighters and added before them, so contact lines pass behind bodies.
		link.z_index = 0
		link.points = PackedVector2Array([a_info["rect"].get_center(), b_info["rect"].get_center()])
		_field.add_child(link)


func _draw_blocked_cells(occupied: Dictionary) -> void:
	var cell_size := _topology_cell_size()
	var origin: Vector2 = _topology_layout["board_origin"]
	for gy in range(int(_topology_layout.get("grid_rows", BOARD_ROWS))):
		for gx in range(int(_topology_layout.get("grid_columns", BOARD_COLUMNS))):
			if occupied.has("%d,%d" % [gx, gy]):
				continue
			var rubble := Panel.new()
			rubble.name = "BlockedCell_%d_%d" % [gx, gy]
			rubble.position = origin + Vector2(gx * cell_size.x, gy * cell_size.y)
			rubble.size = cell_size - Vector2(1.0, 1.0)
			var style := StyleBoxFlat.new()
			style.bg_color = Color(0.12, 0.13, 0.13, 0.42)
			style.set_border_width_all(2)
			style.border_color = Color("4c4840")
			style.set_corner_radius_all(1)
			rubble.add_theme_stylebox_override("panel", style)
			rubble.mouse_filter = Control.MOUSE_FILTER_IGNORE
			_field.add_child(rubble)
			var crack_a := ColorRect.new()
			crack_a.name = "RubbleCrackA_%d_%d" % [gx, gy]
			crack_a.position = Vector2(4.0, cell_size.y * 0.42)
			crack_a.size = Vector2(maxf(5.0, cell_size.x * 0.42), 1.0)
			crack_a.color = Color(0.34, 0.33, 0.29, 0.55)
			crack_a.mouse_filter = Control.MOUSE_FILTER_IGNORE
			rubble.add_child(crack_a)
			var crack_b := ColorRect.new()
			crack_b.name = "RubbleCrackB_%d_%d" % [gx, gy]
			crack_b.position = Vector2(cell_size.x * 0.54, cell_size.y * 0.64)
			crack_b.size = Vector2(maxf(4.0, cell_size.x * 0.28), 1.0)
			crack_b.color = Color(0.34, 0.33, 0.29, 0.48)
			crack_b.mouse_filter = Control.MOUSE_FILTER_IGNORE
			rubble.add_child(crack_b)


func _draw_spatial_obstacles(arena: TacticalMapSpec) -> void:
	_obstacle_nodes.clear()
	_battle_obstacle_art.clear()
	for obstacle_v in arena.obstacles:
		var obstacle: Dictionary = obstacle_v
		var zone_v: Variant = (_topology_layout["zones"] as Dictionary).get(String(obstacle["zone"]))
		if typeof(zone_v) != TYPE_DICTIONARY:
			continue
		var zone: Dictionary = zone_v
		var cell: Array = obstacle["cell"]
		var cell_rect_v: Variant = (zone["cells"] as Dictionary).get("%d,%d" % [cell[0], cell[1]])
		if not cell_rect_v is Rect2:
			continue
		var cell_rect: Rect2 = cell_rect_v
		var use_kind := String(obstacle["use_kind"])
		var traversal := String(obstacle["traversal"])
		var panel := Panel.new()
		panel.name = "Obstacle_" + String(obstacle["key"])
		panel.position = cell_rect.position + Vector2(2.0, 2.0)
		panel.size = cell_rect.size - Vector2(4.0, 4.0)
		panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
		panel.z_index = 3
		panel.set_meta("obstacle_key", String(obstacle["key"]))
		panel.set_meta("traversal", traversal)
		panel.set_meta("use_kind", use_kind)
		panel.set_meta("position", {"zone": String(obstacle["zone"]), "cell": cell.duplicate()})
		# Traversal and tactical use are independent authored facts. Keep the base
		# cell keyed to blocked/costly, then add a small keyed inset for
		# cover/chokepoint instead of letting one fact visually overwrite the other.
		panel.add_theme_stylebox_override("panel", _obstacle_style(traversal))
		_field.add_child(panel)
		var art := QingheBattleVisualConsumer.obstacle_descriptor(
			arena.id, String(obstacle["key"]), _battle_visual_catalog) \
			if _battle_visual_active else {}
		if not art.is_empty():
			var atlas := _atlas_texture_from_descriptor(art)
			if atlas != null:
				var picture := TextureRect.new()
				picture.name = "ObstacleArt"
				picture.texture = atlas
				picture.position = (panel.size - Vector2(32.0, 32.0)) / 2.0
				picture.size = Vector2(32.0, 32.0)
				picture.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
				picture.stretch_mode = TextureRect.STRETCH_KEEP_CENTERED
				picture.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
				picture.mouse_filter = Control.MOUSE_FILTER_IGNORE
				picture.z_index = 1
				picture.set_meta("topology_id", arena.id)
				picture.set_meta("obstacle_key", String(obstacle["key"]))
				picture.set_meta("arena_position", {"zone": String(obstacle["zone"]),
					"cell": (obstacle["cell"] as Array).duplicate()})
				panel.add_child(picture)
				_battle_obstacle_art[String(obstacle["key"])] = picture
		if not _battle_obstacle_art.has(String(obstacle["key"])):
			var glyph := Label.new()
			glyph.text = "X" if traversal == "blocked" else ("~" if traversal == "costly" else "")
			glyph.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
			glyph.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
			glyph.set_anchors_preset(Control.PRESET_FULL_RECT)
			glyph.add_theme_font_size_override("font_size", 8)
			glyph.add_theme_color_override("font_color", PAPER)
			glyph.mouse_filter = Control.MOUSE_FILTER_IGNORE
			panel.add_child(glyph)
		if use_kind in ["cover", "chokepoint"]:
			var use_badge := Panel.new()
			use_badge.name = "UseKind_" + use_kind
			use_badge.size = Vector2(11.0, 11.0)
			use_badge.position = Vector2(maxf(0.0, panel.size.x - use_badge.size.x), 0.0)
			use_badge.mouse_filter = Control.MOUSE_FILTER_IGNORE
			use_badge.z_index = 1
			use_badge.set_meta("use_kind", use_kind)
			use_badge.add_theme_stylebox_override("panel", _obstacle_style(use_kind))
			panel.add_child(use_badge)
			var use_glyph := Label.new()
			use_glyph.text = "C" if use_kind == "cover" else "K"
			use_glyph.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
			use_glyph.vertical_alignment = VERTICAL_ALIGNMENT_CENTER
			use_glyph.set_anchors_preset(Control.PRESET_FULL_RECT)
			use_glyph.add_theme_font_size_override("font_size", 7)
			use_glyph.add_theme_color_override("font_color", PAPER)
			use_glyph.mouse_filter = Control.MOUSE_FILTER_IGNORE
			use_badge.add_child(use_glyph)
		_obstacle_nodes[String(obstacle["key"])] = panel


func _obstacle_style(shape_key: String) -> StyleBoxFlat:
	var color: Color = SPATIAL_OBSTACLE_COLORS.get(shape_key, STONE_EDGE)
	var style := StyleBoxFlat.new()
	style.bg_color = Color(color.r, color.g, color.b, 0.74)
	style.set_border_width_all(2 if shape_key in ["cover", "chokepoint"] else 1)
	style.border_color = color.lightened(0.24)
	style.set_corner_radius_all(1 if shape_key == "blocked" else 4)
	return style


func _cell_style(edge: Color, parity: int) -> StyleBoxFlat:
	var sb := StyleBoxFlat.new()
	sb.bg_color = Color(STONE_BASE.r + float(parity % 2) * 0.018, STONE_BASE.g + float(parity % 2) * 0.018, STONE_BASE.b + float(parity % 2) * 0.014, 0.8)
	sb.set_border_width_all(1)
	sb.border_color = edge
	sb.set_corner_radius_all(1)
	sb.content_margin_left = 2
	sb.content_margin_top = 2
	return sb


func _add_zone_semantics(panel: ColorRect, zone_id: String, zone_size: Vector2, arena: TacticalMapSpec) -> void:
	var kind := ""
	if zone_id == arena.exit_zone:
		kind = "exit"
	elif zone_id in arena.reinforce_zones:
		kind = "reinforce"
	if kind.is_empty():
		return
	var glyph := Label.new()
	glyph.text = "→" if kind == "exit" else "+"
	glyph.add_theme_font_size_override("font_size", 12)
	glyph.add_theme_color_override("font_color", Color("8fb68f") if kind == "exit" else Color("d08b6f"))
	glyph.position = Vector2(zone_size.x - 16.0, zone_size.y - 18.0)
	glyph.size = Vector2(14, 14)
	glyph.mouse_filter = Control.MOUSE_FILTER_IGNORE
	panel.add_child(glyph)


func _layout_field_markers() -> void:
	var width := _field.size.x
	var height := _field.size.y
	for marker_v in _field_markers.values():
		var marker := marker_v as ColorRect
		marker.position.x = clampf(marker.position.x, 4.0, maxf(4.0, width - marker.size.x - 4.0))
		marker.position.y = clampf(marker.position.y, 22.0, maxf(22.0, height - marker.size.y - 4.0))


func _make_card(id: String, side: String, tag: String, display_name: String, char_id: String,
		hp: int, max_hp: int, compact: bool = false, ultra_compact: bool = false) -> PanelContainer:
	var card := PanelContainer.new()
	card.add_to_group(CARD_GROUP)
	card.add_theme_stylebox_override("panel", _card_style(PINE))
	card.size_flags_horizontal = Control.SIZE_SHRINK_CENTER
	if compact:
		card.size_flags_horizontal = Control.SIZE_FILL
		card.custom_minimum_size = Vector2(RAIL_WIDTH, 0)
	var stack: Container = HBoxContainer.new() if compact else VBoxContainer.new()
	stack.add_theme_constant_override("separation", 3 if compact else 1)
	card.add_child(stack)
	var anchor := ColorRect.new()
	anchor.custom_minimum_size = Vector2(20, 28) if ultra_compact else (Vector2(24, 30) if compact else PORTRAIT_SIZE)
	anchor.color = JADE if side == "player" else LACQUER
	stack.add_child(anchor)
	var info: Container = VBoxContainer.new() if compact else stack
	var metrics: Container = info
	if compact:
		info.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		info.add_theme_constant_override("separation", 0)
		stack.add_child(info)
		# Two readable 12px rows: identity, then HP bar + numbers + state.
		metrics = HBoxContainer.new()
		metrics.add_theme_constant_override("separation", 3)
	var base := String(CHARACTER_PORTRAIT.get(char_id, char_id.get_slice(".", char_id.get_slice_count(".") - 1)))
	var sprite_path := SPRITE_DIR + base + ".png"
	var portrait_path := PORTRAIT_DIR + base + ".png"
	var bust_cell: Vector2 = anchor.custom_minimum_size
	var sheet_path := String(CHARACTER_SHEET.get(char_id, ""))
	if not sheet_path.is_empty() and ResourceLoader.exists(sheet_path, "Texture2D"):
		var sheet := load(sheet_path) as Texture2D
		var full := AtlasTexture.new()
		full.atlas = sheet
		full.region = Rect2(0, 0, SPRITE_CELL.x, SPRITE_CELL.y)
		var picture := TextureRect.new()
		picture.texture = _bust_of(sheet, 0, bust_cell)
		picture.set_anchors_preset(Control.PRESET_FULL_RECT)
		picture.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		picture.stretch_mode = TextureRect.STRETCH_KEEP_CENTERED
		picture.mouse_filter = Control.MOUSE_FILTER_IGNORE
		picture.set_meta("sheet_path", sheet_path)
		picture.set_meta("bust_cell", bust_cell)
		anchor.add_child(picture)
		_portraits[id] = picture
		# The board wants the whole fighter; only the card is cropped.
		_portrait_textures[id] = full
	else:
		sheet_path = ""
	var texture_path := sprite_path if ResourceLoader.exists(sprite_path, "Texture2D") else portrait_path
	if not sheet_path.is_empty():
		pass
	elif ResourceLoader.exists(texture_path, "Texture2D"):
		var full_texture := load(texture_path) as Texture2D
		var picture := TextureRect.new()
		picture.set_anchors_preset(Control.PRESET_FULL_RECT)
		picture.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
		picture.mouse_filter = Control.MOUSE_FILTER_IGNORE
		if texture_path == sprite_path:
			# A pixel sprite: crop the bust. The hand-painted portraits under
			# PORTRAIT_DIR are not on this 32x48 grid, so they stay whole.
			picture.texture = _bust_of(full_texture, 0, bust_cell)
			picture.stretch_mode = TextureRect.STRETCH_KEEP_CENTERED
			picture.set_meta("bust_cell", bust_cell)
		else:
			picture.texture = full_texture
			picture.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
		anchor.add_child(picture)
		_portraits[id] = picture
		_portrait_textures[id] = full_texture
		if texture_path == sprite_path:
			_sprite_base[id] = base
			picture.set_meta("gesture", "idle")
	else:
		# Anonymous units have no admitted identity art. Use a tiny code-native silhouette
		# instead of borrowing another character's portrait or presenting a blank card.
			_add_neutral_silhouette(anchor, compact or ultra_compact)
	var label := Label.new()
	label.text = "%s %s" % [tag, display_name]
	label.tooltip_text = id
	if compact:
		label.clip_text = true
		label.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS
		label.custom_minimum_size = Vector2(12, 0)
		label.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		label.add_theme_font_size_override("font_size", RAIL_FONT_SIZE)
	else:
		label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
		label.custom_minimum_size = Vector2(84, 22)
		label.add_theme_font_size_override("font_size", 9)
	label.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT if compact else HORIZONTAL_ALIGNMENT_CENTER
	label.add_theme_color_override("font_color", PAPER)
	info.add_child(label)
	if compact:
		info.add_child(metrics)
	var bar := Control.new()
	bar.custom_minimum_size = Vector2(20, 4) if compact else HPBAR_SIZE
	if compact:
		bar.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		bar.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	var track := ColorRect.new()
	track.color = INK
	track.set_anchors_preset(Control.PRESET_FULL_RECT)
	bar.add_child(track)
	var fill := ColorRect.new()
	fill.color = JADE
	fill.set_anchors_preset(Control.PRESET_LEFT_WIDE)
	fill.anchor_right = 1.0
	bar.add_child(fill)
	metrics.add_child(bar)
	var hp_label := Label.new()
	hp_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT if compact else HORIZONTAL_ALIGNMENT_CENTER
	hp_label.add_theme_font_size_override("font_size", RAIL_FONT_SIZE if compact else 9)
	hp_label.add_theme_color_override("font_color", PAPER)
	metrics.add_child(hp_label)
	var state_label := Label.new()
	state_label.text = String(SkeletonBattleLog.UI["battle_ready"])
	state_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_LEFT if compact else HORIZONTAL_ALIGNMENT_CENTER
	state_label.add_theme_font_size_override("font_size", RAIL_FONT_SIZE if compact else 8)
	state_label.add_theme_color_override("font_color", JADE)
	metrics.add_child(state_label)
	_blocks[id] = anchor
	_hp_fills[id] = fill
	_hp_labels[id] = hp_label
	_state_labels[id] = state_label
	_cards[id] = card
	_hp_max[id] = max_hp
	_set_hp(id, hp)
	return card


func _add_neutral_silhouette(parent: Control, compact: bool) -> void:
	var silhouette := Control.new()
	silhouette.set_anchors_preset(Control.PRESET_FULL_RECT)
	silhouette.mouse_filter = Control.MOUSE_FILTER_IGNORE
	parent.add_child(silhouette)
	var scale := 0.62 if compact else 1.0
	# Ink-shadow figure: reads as "unknown fighter" on the dark board instead of a white block.
	var head := ColorRect.new()
	head.color = SILHOUETTE_INK
	head.position = Vector2(8, 4) * scale
	head.size = Vector2(10, 9) * scale
	silhouette.add_child(head)
	var body := ColorRect.new()
	body.color = SILHOUETTE_INK
	body.position = Vector2(6, 13) * scale
	body.size = Vector2(14, 12) * scale
	silhouette.add_child(body)
	var sash := ColorRect.new()
	sash.color = GOLD
	sash.position = Vector2(4, 17) * scale
	sash.size = Vector2(18, 2) * scale
	silhouette.add_child(sash)
	var blade := ColorRect.new()
	blade.color = GOLD
	blade.position = Vector2(19, 9) * scale
	blade.size = Vector2(2, 21) * scale
	silhouette.add_child(blade)


func _set_hp(id: String, hp: int) -> void:
	if not _hp_fills.has(id):
		return
	var max_hp := int(_hp_max.get(id, 0))
	var ratio := clampf(float(hp) / float(max_hp), 0.0, 1.0) if max_hp > 0 else 0.0
	var fill: ColorRect = _hp_fills[id]
	fill.anchor_right = ratio
	fill.color = LACQUER if int(ratio * 10000.0) < HP_LOW_BP else JADE
	if _hp_labels.has(id):
		(_hp_labels[id] as Label).text = String(SkeletonBattleLog.UI["battle_hp"]) % [maxi(hp, 0), max_hp]


func _apply_gesture(unit: String, gesture: String) -> void:
	var battle_bound := _is_battle_actor_bound(unit)
	if battle_bound:
		_next_battle_animation_token(unit)
		var clip_id := "idle"
		match gesture:
			"attack":
				clip_id = "basic_attack"
			"hit":
				clip_id = "hit"
			"down":
				clip_id = "down"
		_set_battle_actor_clip(unit, clip_id, _next_beat)
	if not _portraits.has(unit):
		return
	var sheet_picture := _portraits[unit] as TextureRect
	if sheet_picture.has_meta("sheet_path"):
		var current_atlas := sheet_picture.texture as AtlasTexture
		if current_atlas != null:
			var col := 0 if gesture == "idle" else (1 if gesture == "attack" else (2 if gesture == "hit" else 3))
			sheet_picture.texture = _bust_of(current_atlas.atlas, col,
				sheet_picture.get_meta("bust_cell", SPRITE_CELL))
			sheet_picture.set_meta("gesture", gesture)
		return
	if not _sprite_base.has(unit):
		_apply_field_sheet_gesture(unit, gesture)
		return
	var base := String(_sprite_base[unit])
	var suffix := "" if gesture == "idle" else "_" + gesture
	var path := SPRITE_DIR + base + suffix + ".png"
	if not ResourceLoader.exists(path, "Texture2D"):
		path = SPRITE_DIR + base + ".png"
	if ResourceLoader.exists(path, "Texture2D"):
		var picture: TextureRect = _portraits[unit]
		var swapped := load(path) as Texture2D
		picture.texture = _bust_of(swapped, 0, picture.get_meta("bust_cell", SPRITE_CELL)) 			if picture.has_meta("bust_cell") else swapped
		picture.set_meta("gesture", gesture)
		if _field_sprites.has(unit) and not battle_bound:
			var field_picture := _field_sprites[unit] as TextureRect
			field_picture.texture = load(path) as Texture2D
			field_picture.set_meta("gesture", gesture)


## Head-and-shoulders window into one sheet column, cut to `cell` exactly so the
## card draws it 1:1. A `cell` wider or taller than the frame is clamped to the
## frame, which simply yields the whole figure again.
static func _bust_of(sheet: Texture2D, column: int, cell: Vector2) -> AtlasTexture:
	var width: float = minf(cell.x, SPRITE_CELL.x)
	var height: float = minf(cell.y, SPRITE_CELL.y - BUST_TOP)
	var atlas := AtlasTexture.new()
	atlas.atlas = sheet
	atlas.region = Rect2(float(column) * SPRITE_CELL.x + floorf((SPRITE_CELL.x - width) * 0.5),
		BUST_TOP, width, height)
	return atlas


func _apply_field_sheet_gesture(unit: String, gesture: String) -> void:
	if _is_battle_actor_bound(unit):
		return
	if not _field_sprites.has(unit):
		return
	var field_picture := _field_sprites[unit] as TextureRect
	if not field_picture.has_meta("sheet_path"):
		return
	var current_atlas := field_picture.texture as AtlasTexture
	if current_atlas == null:
		return
	var col := 0 if gesture == "idle" else (1 if gesture == "attack" else (2 if gesture == "hit" else 3))
	var next_atlas := AtlasTexture.new()
	next_atlas.atlas = current_atlas.atlas
	next_atlas.region = Rect2(col * 32, 0, 32, 48)
	field_picture.texture = next_atlas


func _is_down(unit: String) -> bool:
	return _blocks.has(unit) and (_blocks[unit] as ColorRect).color == DEAD_COLOR


func _restore_gesture(unit: String) -> void:
	_apply_gesture(unit, "down" if _is_down(unit) else "idle")


# ---------- 回放：真时序 ----------

func _start_playback() -> void:
	if _beats.is_empty():
		return
	_beat_timer = Timer.new()
	_beat_timer.wait_time = BEAT_INTERVAL_SEC
	_beat_timer.timeout.connect(_on_beat_timeout)
	add_child(_beat_timer)
	_beat_timer.start()


func _on_beat_timeout() -> void:
	if _paused:
		return
	if _next_beat >= _beats.size():
		_beat_timer.stop()
		return
	var beat: Dictionary = _beats[_next_beat]
	_clear_transient_cues(true, not _spatial_mode)
	_apply_persistent(beat, true)
	_spawn_beat_float(beat, true)
	_animate_beat(beat)
	_next_beat += 1


# ---------- 回放：`--beat N` 确定性快照 ----------

## 把 `beats[0..n]` 的持久效果（目前只有死亡变灰）全部应用，再摆上第 n 个 beat 的飘字（不淡出）——
## 「回放进行到第 n 步」这一刻该看见什么：更早的飘字此刻早该淡完，只有最新一条还挂在空中。
func _apply_beats_up_to(n: int) -> void:
	if _beats.is_empty():
		return
	var last: int = mini(n, _beats.size() - 1)
	_clear_transient_cues()
	for i in range(last + 1):
		_apply_persistent(_beats[i], i == last and String(_beats[i].get("kind", "")) == "move_cue")
	if last >= 0:
		_update_focus(_beats[last])
		_prepare_snapshot_actor_frames(_beats[last])
		_render_snapshot_cue(_beats[last])
		_spawn_beat_float(_beats[last], false)


func _prepare_snapshot_actor_frames(beat: Dictionary) -> void:
	var moving_actor := String(beat.get("actor_id", "")) \
		if String(beat.get("kind", "")) == "move_cue" else ""
	for unit_id_v in _battle_character_by_unit:
		var unit_id := String(unit_id_v)
		if not _is_battle_actor_bound(unit_id) or unit_id == moving_actor:
			continue
		_set_battle_actor_clip(unit_id, "down" if _is_down(unit_id) else "idle",
			int(beat.get("seq", 0)))
	for update_v in beat.get("unit_updates", []):
		if typeof(update_v) != TYPE_DICTIONARY:
			continue
		var update: Dictionary = update_v
		var unit_id := String(update.get("unit_id", ""))
		if not _is_battle_actor_bound(unit_id):
			continue
		var gesture := String(update.get("gesture", ""))
		if gesture == "hit" and not _is_down(unit_id):
			_set_battle_actor_clip(unit_id, "hit", int(beat.get("seq", 0)))
		elif gesture == "down":
			_set_battle_actor_clip(unit_id, "down", int(beat.get("seq", 0)))


func _apply_persistent(beat: Dictionary, show_move_cue: bool = false) -> void:
	var kind := String(beat["kind"])
	if kind == "result":
		_complete_report()
		_reveal_result(false)
	for update_v in beat["unit_updates"]:
		var update: Dictionary = update_v
		var unit := String(update["unit_id"])
		_set_hp(unit, int(update["hp_after"]))
		if String(update["gesture"]) == "down":
			_mark_down(unit)
			_clear_obstacle_badge(unit)
	if _spatial_mode:
		match kind:
			"deploy", "reinforce":
				_apply_spatial_position_updates(beat, true, false)
			"path":
				_clear_active_contact_cue()
				_set_active_report_route(beat)
			"move_cue":
				# The projector emits this cue only after its validated move mutation has
				# erased active_uses[actor]. Mirror that sourced transition exactly.
				_clear_obstacle_badge(String(beat.get("actor_id", "")))
				_apply_spatial_position_updates(beat, false, show_move_cue)
			"obstacle_use":
				_apply_obstacle_use(beat)
			"contact":
				_record_contact_cue(beat)
				_clear_active_report_route()
			"technique":
				_record_animation_cue(beat)
				_clear_active_report_route()
				_clear_active_contact_cue()
			"death", "escape", "result":
				_clear_active_report_route()
				_clear_active_contact_cue()
				if kind != "result":
					_clear_obstacle_badge(String(beat.get("actor_id", "")))
		_append_applied_event(beat)
		return
	for position_v in beat.get("position_updates", []):
		var position_update: Dictionary = position_v
		if _field_markers.has(String(position_update["unit_id"])):
			var marker := _field_markers[String(position_update["unit_id"])] as ColorRect
			var from_center := marker.position + marker.size / 2.0
			var destination := _topology_position({"unit_id": position_update["unit_id"], "zone": position_update["zone"], "cell": position_update["cell"]})
			var to_center := destination + marker.size / 2.0
			if show_move_cue:
				_show_move_path(from_center, to_center, marker.size)
			marker.position = destination
	_sort_field_markers_by_depth()
	_append_applied_event(beat)


func _render_snapshot_cue(beat: Dictionary) -> void:
	var kind := String(beat.get("kind", ""))
	if _spatial_mode:
		match kind:
			"move_cue":
				_show_spatial_move_target(beat)
			"contact":
				_show_contact_cue(beat)
			"technique":
				_show_animation_cue(beat)
			"obstacle_effect":
				_show_obstacle_effect(beat)
		return
	if kind == "move_cue":
		return
	if kind not in ["action", "hit", "shield", "stun", "miss", "death"]:
		return
	var actor := String(beat.get("actor_id", ""))
	var target := String(beat.get("target_id", ""))
	if _field_markers.has(actor) and _field_markers.has(target):
		_spawn_static_skill_cue(_field_markers[actor] as Control, _field_markers[target] as Control, int(beat.get("seq", 0)))


func _clear_transient_cues(clear_fx: bool = true, clear_route: bool = true) -> void:
	for node_v in _field.get_children():
		var node := node_v as Node
		if node.name.begins_with("MoveFootprint_") or node.name == "MovePath" or node.name == "MoveTarget" or node.name == "MoveOriginGhost" or node.name.begins_with("ContactCue_") or node.name.begins_with("ObstacleEffect_"):
			node.free()
	_move_path = null
	_move_target = null
	_move_ghost = null
	_active_contact_node = null
	if clear_route:
		_clear_active_report_route()
	if not clear_fx:
		return
	for node_v in _float_layer.get_children():
		var node := node_v as Node
		if node.name.begins_with("SkillArc_") or node.name.begins_with("ImpactGlyph_") \
				or node.name.begins_with("AnimationCue_") \
				or node.name.begins_with("BattleFx_"):
			node.free()


func _apply_spatial_position_updates(beat: Dictionary, reveal: bool, show_move_cue: bool) -> void:
	for position_v in beat.get("position_updates", []):
		var position_update: Dictionary = position_v
		var unit_id := String(position_update["unit_id"])
		if not _field_markers.has(unit_id):
			continue
		var position := {"zone": String(position_update["zone"]),
			"cell": (position_update["cell"] as Array).duplicate()}
		var marker := _field_markers[unit_id] as ColorRect
		var destination := _topology_position(position)
		var previous: Dictionary = _display_positions.get(unit_id, {})
		if String(beat.get("kind", "")) == "move_cue":
			_apply_battle_move_visual(unit_id, marker, previous, position,
				destination, beat, show_move_cue)
		else:
			_stop_battle_motion(unit_id, true)
			marker.position = destination
			if _is_battle_actor_bound(unit_id):
				_set_battle_actor_clip(unit_id, "idle", int(beat.get("seq", 0)))
		_display_positions[unit_id] = position.duplicate(true)
		if reveal:
			marker.visible = true
		if String(beat.get("kind", "")) == "move_cue" and unit_id == _active_route_actor:
			_active_executed_route.append(position.duplicate(true))
			_redraw_active_report_route()


func _apply_battle_move_visual(unit_id: String, marker: ColorRect,
		previous: Dictionary, reported_destination: Dictionary,
		destination: Vector2, beat: Dictionary, show_move_cue: bool) -> void:
	_stop_battle_motion(unit_id, true)
	var facing := QingheBattleVisualConsumer.facing_between_positions(
		_arena, previous, reported_destination)
	var cardinal := not facing.is_empty()
	if cardinal:
		_battle_facing_by_unit[unit_id] = facing
	var beat_seq := int(beat.get("seq", 0))
	if _snapshot_requested:
		marker.position = destination
		if _is_battle_actor_bound(unit_id):
			var clip_id := "walk" if cardinal and show_move_cue else "idle"
			_set_battle_actor_clip(unit_id, clip_id, beat_seq)
		return
	if not cardinal or not _is_battle_actor_bound(unit_id):
		marker.position = destination
		if _is_battle_actor_bound(unit_id):
			_set_battle_actor_clip(unit_id, "idle", beat_seq)
		return
	var start := marker.position
	var token := _next_battle_animation_token(unit_id)
	_battle_motion_endpoints[unit_id] = destination
	_set_battle_actor_clip(unit_id, "walk", 0)
	var tween := create_tween()
	_battle_motion_tweens[unit_id] = tween
	tween.tween_method(Callable(self, "_render_battle_move_progress").bind(
		unit_id, marker, start, destination, token), 0.0, 1.0, BEAT_INTERVAL_SEC)
	tween.tween_callback(Callable(self, "_finish_battle_move").bind(
		unit_id, marker, destination, token, beat_seq))


func _render_battle_move_progress(progress: float, unit_id: String,
		marker: ColorRect, start: Vector2, destination: Vector2, token: int) -> void:
	if int(_battle_animation_tokens.get(unit_id, -1)) != token \
			or not is_instance_valid(marker):
		return
	marker.position = start.lerp(destination, progress)
	var frame := mini(3, int(floor(progress * 4.0)))
	_set_battle_actor_clip(unit_id, "walk", frame)


func _finish_battle_move(unit_id: String, marker: ColorRect,
		destination: Vector2, token: int, beat_seq: int) -> void:
	if int(_battle_animation_tokens.get(unit_id, -1)) != token \
			or not is_instance_valid(marker):
		return
	marker.position = destination
	_battle_motion_tweens.erase(unit_id)
	_battle_motion_endpoints.erase(unit_id)
	_set_battle_actor_clip(unit_id, "idle", beat_seq)


func _stop_battle_motion(unit_id: String, snap_to_reported_endpoint: bool) -> void:
	if _battle_motion_tweens.has(unit_id):
		var tween_v: Variant = _battle_motion_tweens[unit_id]
		if tween_v is Tween and (tween_v as Tween).is_valid():
			(tween_v as Tween).kill()
	if snap_to_reported_endpoint and _battle_motion_endpoints.has(unit_id) \
			and _field_markers.has(unit_id):
		(_field_markers[unit_id] as ColorRect).position = _battle_motion_endpoints[unit_id]
	_battle_motion_tweens.erase(unit_id)
	_battle_motion_endpoints.erase(unit_id)
	_next_battle_animation_token(unit_id)


func _set_active_report_route(beat: Dictionary) -> void:
	_clear_active_report_route()
	_active_route_actor = String(beat.get("actor_id", ""))
	_active_planned_route = (beat.get("planned_positions", []) as Array).duplicate(true)
	_active_executed_route = []
	if not _active_planned_route.is_empty():
		_active_executed_route.append((_active_planned_route[0] as Dictionary).duplicate(true))
	_redraw_active_report_route()


func _clear_active_report_route() -> void:
	if _active_route_root != null and is_instance_valid(_active_route_root):
		_active_route_root.free()
	_active_route_root = null
	_active_planned_route.clear()
	_active_executed_route.clear()
	_active_route_actor = ""


func _redraw_active_report_route() -> void:
	if _active_route_root != null and is_instance_valid(_active_route_root):
		_active_route_root.free()
	_active_route_root = null
	if _active_planned_route.is_empty():
		return
	_active_route_root = Node2D.new()
	_active_route_root.name = "ActiveReportRoute"
	_active_route_root.z_index = 5
	_active_route_root.set_meta("actor_id", _active_route_actor)
	_active_route_root.set_meta("planned_positions", _active_planned_route.duplicate(true))
	_active_route_root.set_meta("executed_positions", _active_executed_route.duplicate(true))
	_field.add_child(_active_route_root)
	var planned := Line2D.new()
	planned.name = "PlannedRoute"
	planned.width = 3.0
	planned.default_color = Color("d1b66f")
	for position_v in _active_planned_route:
		planned.add_point(_spatial_position_center(position_v as Dictionary))
	_active_route_root.add_child(planned)
	if _active_executed_route.size() >= 2:
		var executed := Line2D.new()
		executed.name = "ExecutedRoute"
		executed.width = 5.0
		executed.default_color = Color("70b58a")
		for position_v in _active_executed_route:
			executed.add_point(_spatial_position_center(position_v as Dictionary))
		_active_route_root.add_child(executed)
	for index in range(_active_planned_route.size()):
		var pip := ColorRect.new()
		pip.name = "PlannedStep_%d" % index
		pip.size = Vector2(5.0, 5.0)
		pip.position = _spatial_position_center(_active_planned_route[index] as Dictionary) - pip.size / 2.0
		pip.color = Color("70b58a") if index < _active_executed_route.size() else Color("d1b66f")
		pip.mouse_filter = Control.MOUSE_FILTER_IGNORE
		_active_route_root.add_child(pip)


func _spatial_position_center(position: Dictionary) -> Vector2:
	var zone_v: Variant = (_topology_layout.get("zones", {}) as Dictionary).get(String(position.get("zone", "")))
	if typeof(zone_v) != TYPE_DICTIONARY:
		return Vector2.ZERO
	var cell: Array = position.get("cell", [])
	if cell.size() != 2:
		return Vector2.ZERO
	var rect_v: Variant = ((zone_v as Dictionary).get("cells", {}) as Dictionary).get(
		"%d,%d" % [cell[0], cell[1]])
	return (rect_v as Rect2).get_center() if rect_v is Rect2 else Vector2.ZERO


func _apply_obstacle_use(beat: Dictionary) -> void:
	var actor := String(beat.get("actor_id", ""))
	var obstacle_key := String(beat.get("obstacle_key", ""))
	var use_kind := String(beat.get("use_kind", ""))
	if not _field_markers.has(actor) or not _obstacle_nodes.has(obstacle_key):
		return
	if _active_obstacle_badges.has(actor):
		var old_v: Variant = (_active_obstacle_badges[actor] as Dictionary).get("node")
		if old_v is Node and is_instance_valid(old_v):
			(old_v as Node).free()
	var marker := _field_markers[actor] as ColorRect
	var badge := Label.new()
	badge.name = "ObstacleUseBadge"
	badge.text = "C" if use_kind == "cover" else "K"
	badge.position = Vector2(marker.size.x - 10.0, 0.0)
	badge.size = Vector2(10.0, 10.0)
	badge.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	badge.add_theme_font_size_override("font_size", 7)
	badge.add_theme_color_override("font_color", PAPER)
	badge.add_theme_color_override("font_shadow_color", INK)
	badge.mouse_filter = Control.MOUSE_FILTER_IGNORE
	badge.set_meta("obstacle_key", obstacle_key)
	badge.set_meta("use_kind", use_kind)
	marker.add_child(badge)
	_active_obstacle_badges[actor] = {"obstacle_key": obstacle_key,
		"use_kind": use_kind, "node": badge}


func _clear_obstacle_badge(actor: String) -> void:
	if not _active_obstacle_badges.has(actor):
		return
	var node_v: Variant = (_active_obstacle_badges[actor] as Dictionary).get("node")
	if node_v is Node and is_instance_valid(node_v):
		(node_v as Node).free()
	_active_obstacle_badges.erase(actor)


func _record_contact_cue(beat: Dictionary) -> void:
	var seq := int(beat.get("seq", -1))
	for receipt_v in _contact_cue_ledger:
		if int((receipt_v as Dictionary).get("seq", -2)) == seq:
			return
	_contact_cue_ledger.append({"seq": seq, "actor_id": String(beat.get("actor_id", "")),
		"target_id": String(beat.get("target_id", ""))})


func _record_animation_cue(beat: Dictionary) -> void:
	var seq := int(beat.get("seq", -1))
	for receipt_v in _animation_cue_ledger:
		if int((receipt_v as Dictionary).get("seq", -2)) == seq:
			return
	_animation_cue_ledger.append({"seq": seq, "actor_id": String(beat.get("actor_id", "")),
		"target_id": String(beat.get("target_id", "")),
		"animation_cue": String(beat.get("animation_cue", ""))})


func _clear_active_contact_cue() -> void:
	if _active_contact_node != null and is_instance_valid(_active_contact_node):
		_active_contact_node.free()
	_active_contact_node = null


func _show_contact_cue(beat: Dictionary) -> void:
	var actor := String(beat.get("actor_id", ""))
	var target := String(beat.get("target_id", ""))
	if not _field_markers.has(actor) or not _field_markers.has(target):
		return
	_face_battle_contact(actor, target, int(beat.get("seq", 0)))
	_clear_active_contact_cue()
	var actor_marker := _field_markers[actor] as Control
	var target_marker := _field_markers[target] as Control
	_active_contact_node = Line2D.new()
	_active_contact_node.name = "ContactCue_%d" % int(beat.get("seq", -1))
	_active_contact_node.width = 4.0
	_active_contact_node.default_color = Color("e0a56d")
	_active_contact_node.z_index = 7
	_active_contact_node.points = PackedVector2Array([
		actor_marker.position + actor_marker.size / 2.0,
		target_marker.position + target_marker.size / 2.0])
	_active_contact_node.set_meta("actor_id", actor)
	_active_contact_node.set_meta("target_id", target)
	_field.add_child(_active_contact_node)


func _face_battle_contact(actor: String, target: String, beat_seq: int) -> void:
	if not _display_positions.has(actor) or not _display_positions.has(target):
		return
	var facing := QingheBattleVisualConsumer.facing_between_positions(
		_arena, _display_positions[actor], _display_positions[target])
	if facing.is_empty():
		return
	_battle_facing_by_unit[actor] = facing
	if _is_battle_actor_bound(actor) and not _is_down(actor):
		_set_battle_actor_clip(actor, "idle", beat_seq)


## Returns true only when the exact body/FX mapping was admitted. False keeps
## the pre-existing truthful line fallback and never substitutes another cue.
func _show_animation_cue(beat: Dictionary) -> bool:
	var actor := String(beat.get("actor_id", ""))
	var target := String(beat.get("target_id", ""))
	var cue := String(beat.get("animation_cue", ""))
	if _is_battle_actor_bound(actor):
		var descriptor := QingheBattleVisualConsumer.technique_descriptor(
			String(_battle_character_by_unit[actor]), String(beat.get("skill_id", "")), cue,
			String(_battle_facing_by_unit.get(actor,
				QingheBattleVisualConsumer.DEFAULT_FACING)), int(beat.get("seq", 0)),
			_battle_visual_catalog)
		if bool(descriptor.get("admitted", false)):
			_play_battle_technique(actor, target, beat, descriptor)
			_add_replaced_animation_cue_receipt(beat)
			return true
	if not _field_markers.has(actor) or not _field_markers.has(target) \
			or not SPATIAL_CUE_COLORS.has(cue):
		return false
	var actor_marker := _field_markers[actor] as Control
	var target_marker := _field_markers[target] as Control
	var start := actor_marker.global_position + actor_marker.size / 2.0 - _float_layer.global_position
	var end := target_marker.global_position + target_marker.size / 2.0 - _float_layer.global_position
	var cue_shape := Line2D.new()
	cue_shape.name = "AnimationCue_%d_%s" % [int(beat.get("seq", -1)), cue]
	cue_shape.width = 2.0 + float(SkeletonBattleReplay.ADMITTED_ANIMATION_CUES.find(cue) % 3)
	cue_shape.default_color = SPATIAL_CUE_COLORS[cue]
	cue_shape.z_index = 8
	var midpoint := start.lerp(end, 0.5)
	var bend := float(SkeletonBattleReplay.ADMITTED_ANIMATION_CUES.find(cue) - 2) * 3.0
	cue_shape.points = PackedVector2Array([start, midpoint + Vector2(0.0, bend), end])
	cue_shape.set_meta("animation_cue", cue)
	cue_shape.set_meta("actor_id", actor)
	cue_shape.set_meta("target_id", target)
	_float_layer.add_child(cue_shape)
	return false


## Retain the historical node/metadata seam for diagnostics and regression
## receipts, but keep it non-rendering when admitted pixels replace the line.
func _add_replaced_animation_cue_receipt(beat: Dictionary) -> void:
	var actor := String(beat.get("actor_id", ""))
	var target := String(beat.get("target_id", ""))
	var cue := String(beat.get("animation_cue", ""))
	if not _field_markers.has(actor) or not _field_markers.has(target) \
			or not SPATIAL_CUE_COLORS.has(cue):
		return
	var cue_receipt := Line2D.new()
	cue_receipt.name = "AnimationCue_%d_%s" % [int(beat.get("seq", -1)), cue]
	cue_receipt.width = 0.0
	cue_receipt.default_color = SPATIAL_CUE_COLORS[cue]
	cue_receipt.visible = false
	cue_receipt.set_meta("animation_cue", cue)
	cue_receipt.set_meta("actor_id", actor)
	cue_receipt.set_meta("target_id", target)
	cue_receipt.set_meta("replaced_by_admitted_pixels", true)
	_float_layer.add_child(cue_receipt)


func _play_battle_technique(actor: String, target: String, beat: Dictionary,
		descriptor: Dictionary) -> void:
	_stop_battle_motion(actor, true)
	var token := _next_battle_animation_token(actor)
	_set_battle_sprite_descriptor(actor, descriptor["body"] as Dictionary)
	var fx_node: TextureRect = null
	if not (descriptor["fx"] as Dictionary).is_empty() and _field_markers.has(target):
		fx_node = _create_battle_fx(target, descriptor["fx"] as Dictionary,
			int(beat.get("seq", 0)))
	if _snapshot_requested:
		return
	var skill_id := String(beat.get("skill_id", ""))
	var animation_cue := String(beat.get("animation_cue", ""))
	# The next Timer beat may free this FX before the Tween finishes. Binding a
	# TextureRect directly fails argument conversion before a validity check runs.
	var fx_ref: WeakRef = weakref(fx_node) if fx_node != null else null
	var tween := create_tween()
	tween.tween_method(Callable(self, "_render_battle_technique_progress").bind(
		actor, skill_id, animation_cue, fx_ref, token),
		0.0, 1.0, BEAT_INTERVAL_SEC)
	tween.tween_callback(Callable(self, "_finish_battle_technique").bind(
		actor, fx_ref, token, int(beat.get("seq", 0))))


func _render_battle_technique_progress(progress: float, actor: String,
		skill_id: String, animation_cue: String, fx_ref: WeakRef,
		token: int) -> void:
	if int(_battle_animation_tokens.get(actor, -1)) != token:
		return
	var ordinal := mini(3, int(floor(progress * 4.0)))
	var descriptor := QingheBattleVisualConsumer.technique_descriptor(
		String(_battle_character_by_unit.get(actor, "")), skill_id, animation_cue,
		String(_battle_facing_by_unit.get(actor,
			QingheBattleVisualConsumer.DEFAULT_FACING)), ordinal, _battle_visual_catalog)
	if not bool(descriptor.get("admitted", false)):
		return
	_set_battle_sprite_descriptor(actor, descriptor["body"] as Dictionary)
	var fx_node := fx_ref.get_ref() as TextureRect if fx_ref != null else null
	if fx_node != null and is_instance_valid(fx_node) \
			and not (descriptor["fx"] as Dictionary).is_empty():
		var atlas := _atlas_texture_from_descriptor(descriptor["fx"] as Dictionary)
		if atlas != null:
			fx_node.texture = atlas
			fx_node.set_meta("frame_ordinal", ordinal)


func _finish_battle_technique(actor: String, fx_ref: WeakRef,
		token: int, beat_seq: int) -> void:
	var fx_node := fx_ref.get_ref() as TextureRect if fx_ref != null else null
	if fx_node != null and is_instance_valid(fx_node):
		fx_node.free()
	if int(_battle_animation_tokens.get(actor, -1)) != token:
		return
	_set_battle_actor_clip(actor, "down" if _is_down(actor) else "idle", beat_seq)


func _create_battle_fx(target: String, descriptor: Dictionary, seq: int) -> TextureRect:
	var atlas := _atlas_texture_from_descriptor(descriptor)
	if atlas == null:
		return null
	var target_marker := _field_markers[target] as Control
	var center := target_marker.global_position + target_marker.size / 2.0 \
		- _float_layer.global_position
	var picture := TextureRect.new()
	picture.name = "BattleFx_%d_%s" % [seq, String(descriptor.get("clip_id", ""))]
	picture.texture = atlas
	picture.position = center - Vector2(32.0, 32.0)
	picture.size = Vector2(64.0, 64.0)
	picture.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	picture.stretch_mode = TextureRect.STRETCH_KEEP_CENTERED
	picture.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	picture.mouse_filter = Control.MOUSE_FILTER_IGNORE
	picture.z_index = 8
	picture.set_meta("clip_id", String(descriptor.get("clip_id", "")))
	picture.set_meta("frame_ordinal", int(descriptor.get("frame_ordinal", -1)))
	picture.set_meta("atlas_path", String(descriptor.get("atlas_path", "")))
	picture.set_meta("region", (descriptor.get("region", []) as Array).duplicate())
	_float_layer.add_child(picture)
	return picture


func _show_obstacle_effect(beat: Dictionary) -> void:
	var obstacle_key := String(beat.get("obstacle_key", ""))
	if not _obstacle_nodes.has(obstacle_key):
		return
	var obstacle := _obstacle_nodes[obstacle_key] as Control
	var pulse := Panel.new()
	pulse.name = "ObstacleEffect_%d" % int(beat.get("seq", -1))
	pulse.position = obstacle.position - Vector2(3.0, 3.0)
	pulse.size = obstacle.size + Vector2(6.0, 6.0)
	pulse.mouse_filter = Control.MOUSE_FILTER_IGNORE
	pulse.z_index = obstacle.z_index + 1
	pulse.set_meta("obstacle_key", obstacle_key)
	pulse.set_meta("use_kind", String(beat.get("use_kind", "")))
	var style := StyleBoxFlat.new()
	style.bg_color = Color(0.0, 0.0, 0.0, 0.0)
	style.set_border_width_all(3)
	style.border_color = Color("e1c879")
	pulse.add_theme_stylebox_override("panel", style)
	_field.add_child(pulse)


func _show_spatial_move_target(beat: Dictionary) -> void:
	var updates: Array = beat.get("position_updates", [])
	if updates.size() != 1:
		return
	var update: Dictionary = updates[0]
	var unit_id := String(update.get("unit_id", ""))
	if not _field_markers.has(unit_id):
		return
	var marker := _field_markers[unit_id] as ColorRect
	_move_target = ColorRect.new()
	_move_target.name = "MoveTarget"
	_move_target.position = marker.position - Vector2(4.0, 4.0)
	_move_target.size = marker.size + Vector2(8.0, 8.0)
	_move_target.color = Color(0.44, 0.72, 0.54, 0.30)
	_move_target.z_index = -1
	_move_target.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_move_target.set_meta("position_update", update.duplicate(true))
	_field.add_child(_move_target)


func _show_move_path(from_center: Vector2, to_center: Vector2, marker_size: Vector2) -> void:
	if _move_path != null and is_instance_valid(_move_path):
		_move_path.queue_free()
	if _move_target != null and is_instance_valid(_move_target):
		_move_target.queue_free()
	if _move_ghost != null and is_instance_valid(_move_ghost):
		_move_ghost.queue_free()
	_move_ghost = Panel.new()
	_move_ghost.name = "MoveOriginGhost"
	_move_ghost.position = from_center - marker_size / 2.0
	_move_ghost.size = marker_size
	_move_ghost.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var ghost_style := StyleBoxFlat.new()
	ghost_style.bg_color = Color(0.35, 0.48, 0.40, 0.16)
	ghost_style.set_border_width_all(2)
	ghost_style.border_color = Color("8fb68f")
	_move_ghost.add_theme_stylebox_override("panel", ghost_style)
	_move_ghost.z_index = 4
	_field.add_child(_move_ghost)
	# Intentionally no connector: the local ghost, stepped pips and destination halo
	# communicate a report-driven transition without inventing intermediate cells.
	_move_path = null
	for i in range(1, 4):
		var t := float(i) / 4.0
		var footprint := ColorRect.new()
		footprint.name = "MoveFootprint_%d" % i
		footprint.size = Vector2(3, 3)
		footprint.position = from_center.lerp(to_center, t) - footprint.size / 2.0
		footprint.color = Color("8fb68f")
		footprint.mouse_filter = Control.MOUSE_FILTER_IGNORE
		footprint.z_index = 5
		_field.add_child(footprint)
	_move_target = ColorRect.new()
	_move_target.name = "MoveTarget"
	_move_target.position = to_center - marker_size / 2.0 - Vector2(4, 4)
	_move_target.size = marker_size + Vector2(8, 8)
	_move_target.color = Color(0.72, 0.61, 0.37, 0.32)
	_move_target.z_index = -1
	_move_target.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_field.add_child(_move_target)


func _mark_down(unit: String) -> void:
	if _blocks.has(unit):
		(_blocks[unit] as ColorRect).color = DEAD_COLOR
	if _portraits.has(unit):
		(_portraits[unit] as TextureRect).modulate = DEAD_PORTRAIT_MOD
		_apply_gesture(unit, "down")
	elif _is_battle_actor_bound(unit):
		_next_battle_animation_token(unit)
		_set_battle_actor_clip(unit, "down", _next_beat)
	if _field_sprites.has(unit):
		(_field_sprites[unit] as TextureRect).modulate = DEAD_PORTRAIT_MOD
	if _cards.has(unit):
		(_cards[unit] as PanelContainer).add_theme_stylebox_override("panel", _card_style(CHARCOAL))
	if _state_labels.has(unit):
		(_state_labels[unit] as Label).text = String(SkeletonBattleLog.UI["battle_down"])
		(_state_labels[unit] as Label).add_theme_color_override("font_color", LACQUER)


func _animate_beat(beat: Dictionary) -> void:
	_update_focus(beat)
	if _spatial_mode:
		_animate_spatial_beat(beat)
		return
	if String(beat["kind"]) == "result":
		_emit_beat_cue(beat)
		_reveal_result(true)
		return
	_emit_beat_cue(beat)
	var actor := String(beat["actor_id"])
	if not actor.is_empty() and _cards.has(actor) and not _is_down(actor):
		var card: PanelContainer = _cards[actor]
		card.pivot_offset = card.size / 2.0
		card.add_theme_stylebox_override("panel", _card_style(GOLD))
		_apply_gesture(actor, "attack")
		var pulse := create_tween()
		pulse.tween_property(card, "scale", Vector2(1.10, 1.10), 0.05)
		pulse.tween_property(card, "scale", Vector2.ONE, 0.08)
		pulse.tween_callback(func() -> void:
			if not is_instance_valid(card):
				return
			card.add_theme_stylebox_override("panel", _card_style(CHARCOAL if _is_down(actor) else PINE))
			_restore_gesture(actor))
		var skill := SkeletonBattleLog._skill_name(_names, String(beat["skill_id"]))
		if not skill.is_empty() and _blocks.has(actor):
			_spawn_float_text(_blocks[actor] as ColorRect, skill, "#b89b5e", true)
	if _field_markers.has(actor) and not _is_down(actor):
		var actor_marker := _field_markers[actor] as ColorRect
		actor_marker.pivot_offset = actor_marker.size / 2.0
		var actor_pulse := create_tween()
		var lunge := 8.0 if String((beat as Dictionary).get("actor_id", "")).begins_with("player") else -8.0
		var start_pos := actor_marker.position
		actor_pulse.tween_property(actor_marker, "position:x", start_pos.x + lunge, 0.06)
		actor_pulse.tween_property(actor_marker, "position:x", start_pos.x, 0.10)
		actor_pulse.tween_property(actor_marker, "scale", Vector2(1.12, 1.12), 0.05)
		actor_pulse.tween_property(actor_marker, "scale", Vector2.ONE, 0.10)
	var target := String(beat["target_id"])
	if _field_markers.has(target) and not _is_down(target):
		var target_marker := _field_markers[target] as ColorRect
		target_marker.modulate = Color(1.0, 0.82, 0.62)
		var target_flash := create_tween()
		target_flash.tween_interval(0.12)
		target_flash.tween_callback(func() -> void:
			if is_instance_valid(target_marker):
				target_marker.modulate = Color.WHITE)
		_spawn_pixel_fx(target_marker, String(beat["kind"]), int(beat.get("seq", 0)))
		if _field_markers.has(actor) and String(beat["kind"]) in ["action", "hit", "shield", "stun"]:
			_spawn_skill_arc(_field_markers[actor] as Control, target_marker, int(beat.get("seq", 0)))
	for update_v in beat["unit_updates"]:
		var update: Dictionary = update_v
		var unit := String(update["unit_id"])
		var gesture := String(update["gesture"])
		if gesture == "hit" and not _is_down(unit):
			_hit_feedback(unit)


func _animate_spatial_beat(beat: Dictionary) -> void:
	var kind := String(beat.get("kind", ""))
	_emit_beat_cue(beat)
	match kind:
		"result":
			_reveal_result(true)
			return
		"move_cue":
			_show_spatial_move_target(beat)
		"contact":
			_show_contact_cue(beat)
		"technique":
			var actor := String(beat.get("actor_id", ""))
			var exact_visual := _show_animation_cue(beat)
			if not exact_visual and not actor.is_empty() and not _is_down(actor):
				_apply_gesture(actor, "attack")
				var restore := get_tree().create_timer(0.16)
				restore.timeout.connect(func() -> void: _restore_gesture(actor))
		"obstacle_effect":
			_show_obstacle_effect(beat)
	var target := String(beat.get("target_id", ""))
	if _field_markers.has(target) and kind in ["hit", "miss", "shield", "stun", "death"]:
		var target_marker := _field_markers[target] as ColorRect
		target_marker.modulate = Color(1.0, 0.82, 0.62)
		var target_flash := create_tween()
		target_flash.tween_interval(0.12)
		target_flash.tween_callback(func() -> void:
			if is_instance_valid(target_marker):
				target_marker.modulate = Color.WHITE)
		_spawn_pixel_fx(target_marker, kind, int(beat.get("seq", 0)))
	for update_v in beat.get("unit_updates", []):
		var update: Dictionary = update_v
		var unit := String(update["unit_id"])
		if String(update["gesture"]) == "hit" and not _is_down(unit):
			_hit_feedback(unit)


func _hit_feedback(unit: String) -> void:
	if not _cards.has(unit):
		return
	var card: PanelContainer = _cards[unit]
	card.pivot_offset = card.size / 2.0
	_apply_gesture(unit, "hit")
	var punch := create_tween()
	punch.tween_property(card, "scale", Vector2(0.90, 0.90), 0.04)
	punch.tween_property(card, "scale", Vector2.ONE, 0.10)
	punch.tween_callback(func() -> void: _restore_gesture(unit))
	var flash := create_tween()
	var original_pos := card.position
	flash.tween_property(card, "position:x", original_pos.x + 3.0, 0.035)
	flash.tween_property(card, "position:x", original_pos.x - 2.0, 0.035)
	flash.tween_property(card, "position:x", original_pos.x, 0.05)
	flash.tween_property(card, "modulate", Color(1.0, 0.78, 0.78), 0.04)
	flash.tween_property(card, "modulate", Color.WHITE, 0.12)
	if _state_labels.has(unit) and not _is_down(unit):
		(_state_labels[unit] as Label).text = String(SkeletonBattleLog.UI["battle_hit"])
		(_state_labels[unit] as Label).add_theme_color_override("font_color", GOLD)
		get_tree().create_timer(0.18).timeout.connect(func() -> void:
			if is_instance_valid(card) and not _is_down(unit):
				(_state_labels[unit] as Label).text = String(SkeletonBattleLog.UI["battle_ready"]))


func _emit_beat_cue(beat: Dictionary) -> void:
	if _paused:
		return
	var kind := String(beat.get("kind", ""))
	var cue := ""
	match kind:
		"action", "move_cue": cue = "confirm"
		"hit", "miss", "dot", "reflect": cue = "hit"
		"shield", "immune", "stun": cue = "receipt"
		"death": cue = "defeat"
		"result": cue = "victory" if String(_prepared_result) == "win" else "defeat"
		_:
			return
	var token := "%d:%s" % [int(beat.get("seq", -1)), cue]
	if _cue_ledger.has(token):
		return
	_cue_ledger.append(token)
	SkeletonPresentationAudio.play(self, cue)


func _spawn_pixel_fx(marker: Control, kind: String, seq: int) -> void:
	if _paused or marker == null or not is_instance_valid(marker):
		return
	if kind not in ["hit", "shield", "death", "stun", "miss"]:
		return
	var color := Color("e7dfc8") if kind == "hit" else (Color("b89b5e") if kind == "shield" else Color("a4443e"))
	var origin := marker.global_position + marker.size / 2.0 - _float_layer.global_position
	if kind == "hit" or kind == "death":
		var impact := Polygon2D.new()
		impact.name = "ImpactGlyph_%d" % seq
		impact.polygon = PackedVector2Array([Vector2(0, -10), Vector2(3, -3), Vector2(10, 0), Vector2(3, 3), Vector2(0, 10), Vector2(-3, 3), Vector2(-10, 0), Vector2(-3, -3)])
		impact.color = Color("b84f43") if kind == "death" else Color("e0b06d")
		impact.position = origin
		impact.z_index = 8
		_float_layer.add_child(impact)
		var impact_tween := create_tween()
		impact_tween.tween_property(impact, "scale", Vector2(1.35, 1.35), 0.10)
		impact_tween.parallel().tween_property(impact, "modulate:a", 0.0, 0.16)
		impact_tween.tween_callback(impact.queue_free)
	for i in range(4):
		var spark := ColorRect.new()
		spark.color = color
		spark.size = Vector2(3, 3)
		spark.position = origin + Vector2(float((seq + i * 3) % 11 - 5), float((seq * 2 + i * 5) % 9 - 4))
		spark.mouse_filter = Control.MOUSE_FILTER_IGNORE
		_float_layer.add_child(spark)
		var tween := create_tween()
		tween.tween_property(spark, "position", spark.position + Vector2(float(i - 1) * 7.0, -10.0 - float(i) * 2.0), 0.16)
		tween.parallel().tween_property(spark, "modulate:a", 0.0, 0.16)
		tween.tween_callback(spark.queue_free)


func _spawn_skill_arc(actor: Control, target: Control, seq: int) -> void:
	if actor == null or target == null or not is_instance_valid(actor) or not is_instance_valid(target):
		return
	var arc := Line2D.new()
	arc.name = "SkillArc_%d" % seq
	arc.width = 3.0
	arc.default_color = GOLD
	arc.z_index = 7
	arc.points = PackedVector2Array([
		actor.global_position + actor.size / 2.0 - _float_layer.global_position,
		target.global_position + target.size / 2.0 - _float_layer.global_position])
	_float_layer.add_child(arc)
	var tween := create_tween()
	tween.tween_property(arc, "modulate:a", 0.0, 0.22)
	tween.tween_callback(arc.queue_free)


func _spawn_static_skill_cue(actor: Control, target: Control, seq: int) -> void:
	if actor == null or target == null or not is_instance_valid(actor) or not is_instance_valid(target):
		return
	var start := actor.global_position + actor.size / 2.0 - _float_layer.global_position
	var end := target.global_position + target.size / 2.0 - _float_layer.global_position
	var arc := Line2D.new()
	arc.name = "SkillArc_%d" % seq
	arc.width = 4.0
	arc.default_color = GOLD
	arc.z_index = 7
	arc.points = PackedVector2Array([start, start.lerp(end, 0.45) + Vector2(0, -10), end])
	_float_layer.add_child(arc)
	var burst := Polygon2D.new()
	burst.name = "ImpactGlyph_%d" % seq
	burst.polygon = PackedVector2Array([Vector2(0, -12), Vector2(4, -4), Vector2(12, 0), Vector2(4, 4), Vector2(0, 12), Vector2(-4, 4), Vector2(-12, 0), Vector2(-4, -4)])
	burst.color = Color("d08b6f")
	burst.position = end
	burst.z_index = 8
	_float_layer.add_child(burst)


func _on_header_focus_entered() -> void:
	# Border only, zero content margins: the header keeps its height so Field stays at y=51.
	var ring := StyleBoxFlat.new()
	ring.draw_center = false
	ring.set_border_width_all(1)
	ring.border_color = GOLD
	ring.set_content_margin_all(0)
	ring.set_expand_margin_all(1)
	_encounter_header.add_theme_stylebox_override("normal", ring)
	_last_action_text = _action_text.text if _last_action_text.is_empty() else _last_action_text
	_action_text.text = _provenance.text


func _on_header_focus_exited() -> void:
	_encounter_header.remove_theme_stylebox_override("normal")
	_action_text.text = _last_action_text


func _update_focus(beat: Dictionary) -> void:
	if not _turn_text or not _action_text:
		return
	var turn := int(beat.get("turn", 0))
	var actor := String(beat.get("actor_id", ""))
	var target := String(beat.get("target_id", ""))
	var unit_names: Dictionary = _names.get("units", {}) as Dictionary
	var actor_name := String(unit_names.get(actor, actor))
	var target_name := String(unit_names.get(target, target))
	var turn_line := String(SkeletonBattleLog.UI["battle_turn"]) % turn if turn > 0 else String(SkeletonBattleLog.UI["battle_playback"])
	_turn_text.text = turn_line
	var cue := String(beat.get("text", ""))
	if String(beat.get("kind", "")) == "turn" or cue == turn_line:
		cue = String(SkeletonBattleLog.UI["battle_ready"])
	if not actor_name.is_empty() and not target_name.is_empty():
		_last_action_text = "%s  →  %s   %s" % [actor_name, target_name, cue]
	elif not actor_name.is_empty():
		_last_action_text = "%s   %s" % [actor_name, cue]
	else:
		_last_action_text = cue
	if not _encounter_header.has_focus():
		_action_text.text = _last_action_text


func _spawn_beat_float(beat: Dictionary, animate: bool) -> void:
	var kind: String = String(beat["kind"])
	if kind == "turn":
		return  # 无独立回合计数器 UI；turn beat 只服务未来扩展与单测，屏幕不渲染它。
	var unit: String = String(beat["target_id"])
	if unit.is_empty() and not (beat["unit_updates"] as Array).is_empty():
		unit = String(((beat["unit_updates"] as Array)[0] as Dictionary)["unit_id"])
	if unit.is_empty():
		unit = String(beat["actor_id"])
	if not _blocks.has(unit):
		return
	var text := String(beat["text"])
	# The focus bar and battle log retain the full damage breakdown. The moving
	# number must fit over one fighter instead of crossing adjacent board cells.
	if kind == "hit":
		text = "-%d" % int(beat["amount"]) if int(beat["amount"]) > 0 else "0"
	if text.is_empty():
		return
	_spawn_float_text(_blocks[unit] as ColorRect, text, String(FX_COLOR.get(kind, "#ffffff")), animate)


## animate=true：向上飘 + 淡出后自毁（真时序播放）。animate=false：摆着不动不淡出（`--beat` 快照，供截图看清）。
func _spawn_float_text(anchor: ColorRect, text: String, color_hex: String, animate: bool) -> void:
	var label := Label.new()
	label.text = text
	label.add_theme_font_size_override("font_size", 11)
	label.modulate = Color(color_hex)
	_float_layer.add_child(label)
	var width := label.get_combined_minimum_size().x
	label.position = anchor.global_position - _float_layer.global_position \
		+ Vector2(roundf((anchor.size.x - width) / 2.0), -15.0)
	if not animate:
		return
	var tween := create_tween()
	tween.tween_property(label, "position:y", label.position.y - FLOAT_RISE_PX, FLOAT_ANIM_SEC)
	tween.parallel().tween_property(label, "modulate:a", 0.0, FLOAT_ANIM_SEC)
	tween.tween_callback(label.queue_free)


func _on_back_pressed() -> void:
	navigate_requested.emit(_return_screen)


func _on_pause_pressed() -> void:
	_paused = not _paused
	_pause.text = String(SkeletonBattleLog.UI["battle_continue" if _paused else "battle_pause"])
