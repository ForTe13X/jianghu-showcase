class_name RtBattleSession
extends Control
## One scene-owned tick driver. Rules stay in the RT kernel; UI emits command intent only.

const GroupUi = preload("res://assets/themes/jianghu_ui.gd")
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const ReplaySegmentVerifier = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const TickClock = preload("res://labs/combat_rt_lab/runtime/tick_clock.gd")
const RtSkillDefinition = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const ElementRules = preload("res://labs/combat_rt_lab/runtime/rt_damage_element_rules.gd")
const GridRules = preload("res://labs/combat_rt_lab/runtime/rt_grid_rules.gd")
const Spatial = preload("res://labs/combat_rt_lab/runtime/rt_spatial_hit_query.gd")
const ProjectileRecord = preload("res://labs/combat_rt_lab/runtime/rt_projectile_record.gd")
const CompactPartyOrderSheet = preload("res://labs/combat_rt_lab/presentation/compact_party_order_sheet.gd")
const PartyOrderRules = preload("res://labs/combat_rt_lab/runtime/party_order_rules.gd")
const PartyStateHash = preload("res://core/state_hash.gd")
const FIXTURE_DIR := "res://labs/combat_rt_lab/data/fixtures/contract_smoke"
const PENDING_ENTRY_SCHEMA_VERSION := 1
const PENDING_ENTRY_REQUIRED_FIELDS := ["schema_version", "content_directory", "content_hash",
	"scenario_id", "battle_id", "seed", "checkpoint", "player_actor_id"]
const ActorViewScene = preload("res://labs/combat_rt_lab/presentation/combatant_view.tscn")
const CAUSEWAY_MOTIF_PROJECTILE = preload("res://labs/combat_rt_lab/assets/rt18_causeway/technique_motifs/projectile_80.png")
const CAUSEWAY_MOTIF_SWEEP = preload("res://labs/combat_rt_lab/assets/rt18_causeway/technique_motifs/sweep_80.png")
const CAUSEWAY_MOTIF_QUICK_CUT = preload("res://labs/combat_rt_lab/assets/rt18_causeway/technique_motifs/quick_cut_80.png")
const CAUSEWAY_MOTIF_FEINT = preload("res://labs/combat_rt_lab/assets/rt18_causeway/technique_motifs/feint_80.png")
const CAUSEWAY_MOTIF_FINISHER = preload("res://labs/combat_rt_lab/assets/rt18_causeway/technique_motifs/finisher_80.png")
# Scene-gated sound names for the three authored cards in the front-door first exchange.
# The source is the pre-step action card instance's canonical skill ID, not input intent.
const CAUSEWAY_CARD_RELEASE_CUES := {
	"rt.skill.causeway_bolt": "rt_causeway_bolt_release",
	"rt.skill.causeway_piercing_bolt": "rt_causeway_piercing_bolt_release",
	"rt.skill.causeway_sweeping_cut": "rt_causeway_sweeping_cut_release",
}
const WALL_IMPACT_HOLD_FRAMES := 18
const HIT_IMPACT_HOLD_FRAMES := 12
const MELEE_IMPACT_HOLD_FRAMES := 8
const DEFENSE_RESULT_HOLD_FRAMES := 8
signal exit_requested
signal presentation_cue_requested(cue: String)
@export var scenario_id := "rt.scenario.rt10_2v3"
@export var content_directory := FIXTURE_DIR
@export var preview_seed := 1701
@export var preview_battle_id := "rt.battle.rt10_preview"
@export var player_actor_id := "hero"
@export var actor_display_names: Dictionary = {}
@export var actor_board_marks: Dictionary = {}
@export var causeway_art_preview := false
@export var qinghe_spar_art := false
@export var b01_full_prepared_labels := false
@export var causeway_bolt_action_preview := false
@export var causeway_bolt_recovery_preview := false
@export var causeway_walk_cycle_preview := false
@export var causeway_floor_variation_preview := false
@export var causeway_floor_polish_preview := false
@export var causeway_quiet_floor_preview := false
@export var causeway_calm_floor_preview := false
@export var causeway_calm_floor_v2_preview := false
@export var causeway_target_brackets_preview := false
@export var causeway_rear_active_arc_preview := false
@export var causeway_compact_windup_preview := false
@export var causeway_grounded_recovery_preview := false
@export var causeway_enemy_windup_cells_preview := false
@export var causeway_downed_guard_pose_preview := false
@export var causeway_guard_west_thrust_preview := false
@export var causeway_showcase_hero_motion_preview := false
@export var causeway_draft_style_preview := false
@export var group_draft_spatial_preview := false
@export var group_cards_spatial_preview := false
@export var group_orders_spatial_preview := false
@export var group_board_target_pick_preview := false
@export var group_decision_context_preview := false
@export var compact_paused_party_orders := false
@export var causeway_authored_motif_preview := false
@export var causeway_draft_presentation_trial := false
@export var causeway_prepared_slots_preview := false
@export var causeway_slot_motif_preview := false
@export var causeway_release_name_preview := false
@export var causeway_hp_readability_preview := false
@export var causeway_command_hierarchy_preview := false
@export var causeway_resource_gauges_preview := false
@export var causeway_windup_direction_preview := false
@export var causeway_melee_contact_preview := false
@export var causeway_contact_reaction_preview := false
@export var causeway_defense_result_preview := false
@export var causeway_river_gutter_preview := false
@export var causeway_full_board_preview := false
@export var causeway_audio_cues_preview := false
@export var causeway_card_release_audio_preview := false
@export var causeway_stone_stop_audio_preview := false
@export var causeway_gamepad_input_preview := false
@export var gamepad_input_enabled := false
@export_file("*.tscn") var standalone_exit_scene_path := ""
const ACTIONS := ["rt08_up", "rt08_down", "rt08_left", "rt08_right", "rt08_attack",
	"rt08_guard", "rt08_play", "rt08_discard", "rt08_target_prev", "rt08_target_next",
	"rt08_pause", "rt09_mode", "rt13_burst"]
const CAUSEWAY_UI_FOCUS_ACTION := "rt18_demo_ui_focus"

@onready var status_label: Label = %StatusLabel
@onready var board_view: RtBoardView = %BoardView
@onready var player_view: RtCombatantView = %PlayerView
@onready var opponent_view: RtCombatantView = %OpponentView
@onready var objective_label: Label = %ObjectiveLabel
@onready var bundle_label: Label = %BundleLabel
@onready var draft_panel: RtDraftPanel = %DraftPanel
@onready var prepared_queue: RtPreparedQueue = %PreparedQueue
@onready var pause_button: Button = %PauseButton
@onready var exit_button: Button = %ExitButton
@onready var actor_column: VBoxContainer = %ActorColumn
@onready var party_orders: RtPartyOrders = %PartyOrders
@onready var group_decision_context: VBoxContainer = %GroupDecisionContext
@onready var group_next_card: Label = %GroupNextCard
@onready var group_threat: Label = %GroupThreat
@onready var group_aim: Label = %GroupAim
@onready var group_order: Label = %GroupOrder
@onready var group_exit: Label = %GroupExit
@onready var compact_bar: HBoxContainer = %CompactBar
@onready var compact_info: Label = %CompactInfo
@onready var compact_mode_label: Label = %CompactMode
@onready var compact_play: Button = %CompactPlay
@onready var compact_discard: Button = %CompactDiscard
@onready var compact_board: Button = %CompactBoard
@onready var compact_cards: Button = %CompactCards
@onready var compact_orders: Button = %CompactOrders
@onready var compact_help: Button = %CompactHelp
@onready var compact_vitals: HBoxContainer = %CompactVitals
@onready var hero_hud_name: Label = %HeroHudName
@onready var hero_hp_bar: ProgressBar = %HeroHpBar
@onready var hero_hud_value: Label = %HeroHudValue
@onready var foe_hud_name: Label = %FoeHudName
@onready var foe_hp_bar: ProgressBar = %FoeHpBar
@onready var foe_hud_value: Label = %FoeHudValue
@onready var help_overlay: PanelContainer = %HelpOverlay
@onready var help_text: Label = $HelpOverlay/HelpMargin/HelpColumn/HelpText
@onready var help_close: Button = %HelpClose
@onready var main_row: HBoxContainer = $Margin/Layout/MainRow
@onready var header: HBoxContainer = $Margin/Layout/Header
@onready var actor_scroll: ScrollContainer = $Margin/Layout/MainRow/ActorScroll
@onready var title_label: Label = $Margin/Layout/Header/Title
@onready var footer: HBoxContainer = $Margin/Layout/Footer
@onready var margin: MarginContainer = $Margin
@onready var layout: VBoxContainer = $Margin/Layout
@onready var outer_bands: Control = get_node_or_null("OuterBands") as Control

var state: Dictionary = {}
var _content_bundle: Dictionary = {}
var paused := false
var pause_reasons: Dictionary = {}
var _tick_clock := TickClock.new()
var _request_counter := 0
var _hero_id := ""
var _target_id := ""
var _last_diagnostic := ""
var _input_blocked_until_release: Dictionary = {}
var _owns_actions: Array[String] = []
var _owned_controller_events: Array[Dictionary] = []
var _controller_deadzone_before: Dictionary = {}
var _focus_before_help: Control
var _controller_draft_focus_pending := false
var _causeway_gamepad_hints := false
var _compact := false
var _full_causeway_layout := false
var _compact_panel := "board"
var compact_party_order_sheet: Variant = null
var _compact_order_spacer: Control
var _compact_order_context: Dictionary = {}
var _compact_order_proposal: Dictionary = {}
var _compact_order_feedback := ""
var _compact_order_submitting := false
var _compact_order_suspended := false
var _compact_order_focus: Control
var _shown_draft_key := ""
var _shown_prepared: Variant = null
var _last_compact_card_input_frame := -1
var _last_pause_button_frame := -1
var _actor_views: Dictionary = {}
var replay_transcript: Dictionary = {}
var _checkpoint_segment_transcript: Dictionary = {}
var _pending_entry: Dictionary = {}
var _pending_entry_configured := false
var _materialized_pending_configured := false
var _materialized_pending_content: Dictionary = {}
var _checkpoint_sink: Callable = Callable()
var _checkpoint_failed := false
var _checkpoint_failure_diagnostic := ""
var _host_retry_diagnostic := ""
var _settlement_receipt: Dictionary = {}
var _projectile_impact_marks: Array[Dictionary] = []
var _qinghe_slot_bar: HBoxContainer
var _qinghe_slot_panels: Array[PanelContainer] = []
var _qinghe_slot_title_labels: Array[Label] = []
var _qinghe_slot_detail_labels: Array[Label] = []
var _qinghe_slot_head_style: StyleBoxFlat
var _qinghe_slot_idle_style: StyleBoxFlat
var _causeway_slot_bar: HBoxContainer
var _causeway_slot_panels: Array[PanelContainer] = []
var _causeway_slot_motif_frames: Array[PanelContainer] = []
var _causeway_slot_motif_icons: Array[TextureRect] = []
var _causeway_slot_motif_skill_ids: Array[String] = ["", "", ""]
var _causeway_slot_title_labels: Array[Label] = []
var _causeway_slot_detail_labels: Array[Label] = []
var _causeway_slot_head_style: StyleBoxFlat
var _causeway_slot_idle_style: StyleBoxFlat
var _causeway_resource_row: HBoxContainer
var _causeway_resource_inset: MarginContainer
var _causeway_qi_caption: Label
var _causeway_qi_bar: ProgressBar
var _causeway_poise_caption: Label
var _causeway_poise_bar: ProgressBar
var _causeway_hero_hp_max: Label
var _causeway_foe_hp_max: Label
var _causeway_result_panel: PanelContainer
var _causeway_result_title: Label
var _causeway_result_detail: Label
var _qinghe_result_panel: PanelContainer
var _qinghe_result_eyebrow: Label
var _qinghe_result_title: Label
var _qinghe_result_detail: Label
var _qinghe_result_footer: Label
var _qinghe_result_return: Button


## Production entry is injected before this Control enters the tree; the lab
## preview keeps its existing fixture default when no pending record is given.
## The sink receives (serialized_checkpoint, replay_segment) as one host write.
func configure_pending_entry(context: Dictionary, checkpoint_sink: Callable) -> void:
	_pending_entry = context.duplicate(true)
	_pending_entry_configured = true
	_checkpoint_sink = checkpoint_sink
	_materialized_pending_configured = false
	_materialized_pending_content = {}


## The owning host independently rebuilds dynamic source content before mount.
## This explicit dependency never falls back to a static template on failure.
## It is local construction data; the host still replays every checkpoint write.
func configure_materialized_pending_entry(context: Dictionary, content: Dictionary,
		checkpoint_sink: Callable) -> void:
	if is_inside_tree():
		push_error("RT source content must be configured before entering the tree")
		return
	configure_pending_entry(context, checkpoint_sink)
	_materialized_pending_configured = true
	_materialized_pending_content = content.duplicate(true)


static func materialized_pending_content_diagnostic(context: Dictionary,
		content: Dictionary) -> String:
	if typeof(content.get("schema_version", null)) != TYPE_INT \
			or int(content["schema_version"]) != ContentLoader.BUNDLE_SCHEMA_VERSION:
		return "materialized content bundle schema is invalid"
	if typeof(content.get("content_hash", null)) != TYPE_STRING \
			or String(content["content_hash"]) != String(context.get("content_hash", "")):
		return "materialized content identity differs from the pending record"
	for group: String in ["rulesets", "skills", "decks", "scenarios"]:
		if typeof(content.get(group, null)) != TYPE_DICTIONARY \
				or (content[group] as Dictionary).is_empty():
			return "materialized content has no %s definitions" % group
	var scenario: Variant = content["scenarios"].get(String(context.get("scenario_id", "")), null)
	if not scenario is RtScenarioDef:
		return "materialized content has no pinned scenario definition"
	var ruleset: Variant = content["rulesets"].get((scenario as RtScenarioDef).ruleset_id, null)
	if not ruleset is RtRulesetDef:
		return "materialized content has no pinned ruleset definition"
	return ""


## A mounted host may fail after the session's checkpoint succeeds (for example,
## its terminal world transaction). This displays that local retry state only;
## it does not alter battle state, RNG, the checkpoint or the durable receipt.
func present_host_retry_diagnostic(diagnostic: String) -> void:
	_host_retry_diagnostic = diagnostic
	_refresh()


static func validate_pending_entry_context(context: Dictionary) -> Dictionary:
	for key: String in PENDING_ENTRY_REQUIRED_FIELDS:
		if not context.has(key):
			return {"ok": false, "diagnostic": "pending entry is missing '%s'" % key}
	if typeof(context["schema_version"]) != TYPE_INT \
			or int(context["schema_version"]) != PENDING_ENTRY_SCHEMA_VERSION:
		return {"ok": false, "diagnostic": "pending entry schema version is unsupported"}
	for key: String in ["content_directory", "content_hash", "scenario_id", "battle_id",
			"checkpoint", "player_actor_id"]:
		if typeof(context[key]) != TYPE_STRING or String(context[key]).is_empty():
			return {"ok": false, "diagnostic": "pending entry '%s' must be a non-empty string" % key}
	if typeof(context["seed"]) != TYPE_INT:
		return {"ok": false, "diagnostic": "pending entry seed must be an integer"}
	var pinned_content_directory := String(context["content_directory"])
	if not pinned_content_directory.begins_with(ContentLoader.DATA_ROOT) \
			or pinned_content_directory.contains(".."):
		return {"ok": false, "diagnostic": "pending entry content directory is outside the RT data root"}
	var normalized_directory := pinned_content_directory.to_lower()
	if pinned_content_directory == FIXTURE_DIR or normalized_directory.contains("/fixtures/") \
			or normalized_directory.contains("/experiments/"):
		return {"ok": false, "diagnostic": "pending entry cannot use fixture or experiment content"}
	if String(context["content_hash"]).length() != 64:
		return {"ok": false, "diagnostic": "pending entry content hash must be a SHA-256 digest"}
	if not String(context["checkpoint"]).begins_with("rtcp1:"):
		return {"ok": false, "diagnostic": "pending entry checkpoint encoding is unsupported"}
	return {"ok": true, "diagnostic": ""}


static func restore_pending_entry(context: Dictionary, content: Dictionary) -> Dictionary:
	var context_result := validate_pending_entry_context(context)
	if not bool(context_result.get("ok", false)):
		return {"ok": false, "state": {}, "diagnostic": String(context_result.get("diagnostic", "invalid context"))}
	if String(context.get("content_hash", "")) != String(content.get("content_hash", "")):
		return {"ok": false, "state": {}, "diagnostic": "pending entry content hash does not match loaded bundle"}
	var pinned_scenario_id := String(context["scenario_id"])
	var scenarios_value: Variant = content.get("scenarios", null)
	if typeof(scenarios_value) != TYPE_DICTIONARY or not scenarios_value.has(pinned_scenario_id):
		return {"ok": false, "state": {}, "diagnostic": "pending entry scenario is unavailable in the pinned bundle"}
	var restored := SnapshotCodec.decode_checkpoint(String(context["checkpoint"]), content)
	if not bool(restored.get("ok", false)):
		return {"ok": false, "state": {}, "diagnostic": String(restored.get("diagnostic", "checkpoint restore failed"))}
	var restored_state: Dictionary = restored["state"]
	var projectile_diagnostic := _projectile_ledger_diagnostic(restored_state)
	if not projectile_diagnostic.is_empty():
		return {"ok": false, "state": {},
			"diagnostic": "pending entry %s" % projectile_diagnostic}
	if String(restored_state.get("battle_id", "")) != String(context["battle_id"]) \
			or int(restored_state.get("world_seed", -1)) != int(context["seed"]) \
			or String(restored_state.get("scenario_id", "")) != pinned_scenario_id \
			or String(restored_state.get("content_hash", "")) != String(context["content_hash"]):
		return {"ok": false, "state": {}, "diagnostic": "pending entry identity pins do not match checkpoint"}
	var actors_value: Variant = restored_state.get("actors", null)
	if typeof(actors_value) != TYPE_DICTIONARY \
			or resolve_player_actor_id(actors_value, String(context["player_actor_id"])).is_empty():
		return {"ok": false, "state": {}, "diagnostic": "pending entry player actor is missing or not on the player side"}
	return {"ok": true, "state": restored_state, "diagnostic": ""}


static func _projectile_ledger_diagnostic(battle: Dictionary) -> String:
	var projectiles: Variant = battle.get("projectiles", null)
	if typeof(projectiles) != TYPE_ARRAY:
		return "projectile ledger is missing or invalid"
	for encoded_value: Variant in projectiles:
		if typeof(encoded_value) != TYPE_STRING:
			return "projectile ledger contains a non-string record"
		var fields: PackedStringArray = String(encoded_value).split("|", false)
		var height_enabled := Spatial.is_enabled(battle.get("board", {}))
		var lightness_enabled := String(battle.get("board", {}).get("lightness", {}).get("policy", "")) == "authored_link_v1"
		if height_enabled and ProjectileRecord.decode(String(encoded_value), true, lightness_enabled).is_empty():
			return "projectile ledger contains a malformed height record"
		if not height_enabled and fields.size() not in [13, 14, 15, 16, 17, 18, 19]:
			return "projectile ledger contains a malformed record"
		var damage_channel := String(fields[16]) if fields.size() >= 17 else "physical"
		if not RtSkillDefinition.DAMAGE_CHANNELS.has(damage_channel):
			return "projectile ledger contains an unsupported damage channel"
		var damage_element := String(fields[18]) if fields.size() >= 19 else "neutral"
		if not ElementRules.ELEMENTS.has(damage_element):
			return "projectile ledger contains an unsupported damage element"
		if damage_element != "neutral":
			var ruleset: Variant = battle.get("ruleset", null)
			if typeof(ruleset) != TYPE_DICTIONARY:
				return "projectile ledger is missing its elemental ruleset"
			var enabled_effect_kinds: Variant = (ruleset as Dictionary).get("enabled_effect_kinds", null)
			if typeof(enabled_effect_kinds) != TYPE_ARRAY \
					or not (enabled_effect_kinds as Array).has("elemental_damage"):
				return "projectile ledger requires the elemental damage gate"
	return ""


func _ready() -> void:
	# An inherited Control scene can enter a release build at zero size after
	# change_scene_to_file(). Give this standalone root the logical viewport.
	_sync_standalone_root_size()
	board_view.canvas.causeway_art_preview = causeway_art_preview
	board_view.canvas.qinghe_spar_art = qinghe_spar_art
	board_view.canvas.causeway_bolt_action_preview = causeway_art_preview and causeway_bolt_action_preview
	board_view.canvas.causeway_bolt_recovery_preview = causeway_art_preview and causeway_bolt_recovery_preview
	board_view.canvas.causeway_walk_cycle_preview = causeway_art_preview and causeway_walk_cycle_preview
	board_view.canvas.causeway_floor_variation_preview = causeway_art_preview and causeway_floor_variation_preview
	board_view.canvas.causeway_floor_polish_preview = causeway_art_preview and causeway_floor_polish_preview
	board_view.canvas.causeway_quiet_floor_preview = causeway_art_preview and causeway_quiet_floor_preview
	board_view.canvas.causeway_calm_floor_preview = causeway_art_preview and causeway_calm_floor_preview
	board_view.canvas.causeway_calm_floor_v2_preview = causeway_art_preview and causeway_calm_floor_v2_preview
	board_view.canvas.causeway_target_brackets_preview = causeway_art_preview and causeway_target_brackets_preview
	board_view.canvas.causeway_rear_active_arc_preview = causeway_art_preview and causeway_rear_active_arc_preview
	board_view.canvas.causeway_compact_windup_preview = causeway_art_preview and causeway_compact_windup_preview
	board_view.canvas.causeway_grounded_recovery_preview = causeway_art_preview \
		and causeway_grounded_recovery_preview
	board_view.canvas.causeway_enemy_windup_cells_preview = causeway_art_preview \
		and causeway_enemy_windup_cells_preview
	board_view.canvas.causeway_downed_guard_pose_preview = causeway_art_preview \
		and causeway_downed_guard_pose_preview
	board_view.canvas.causeway_guard_west_thrust_preview = causeway_art_preview \
		and causeway_guard_west_thrust_preview
	board_view.canvas.causeway_showcase_hero_motion_preview = causeway_art_preview \
		and causeway_showcase_hero_motion_preview
	board_view.canvas.causeway_windup_direction_preview = causeway_art_preview and causeway_windup_direction_preview
	board_view.canvas.causeway_melee_contact_preview = causeway_art_preview and causeway_melee_contact_preview
	board_view.canvas.causeway_contact_reaction_preview = causeway_art_preview \
		and causeway_melee_contact_preview and causeway_contact_reaction_preview
	board_view.canvas.causeway_defense_result_preview = causeway_art_preview \
		and causeway_defense_result_preview
	board_view.canvas.causeway_river_gutter_preview = causeway_art_preview \
		and (causeway_river_gutter_preview or causeway_full_board_preview)
	board_view.canvas.causeway_full_board_preview = causeway_art_preview and causeway_full_board_preview
	if causeway_art_preview or qinghe_spar_art:
		board_view.canvas.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	if group_draft_spatial_preview:
		draft_panel.set_group_draft_style(true)
	if group_decision_context_preview:
		_configure_group_context_presentation()
	if qinghe_spar_art:
		draft_panel.set_qinghe_style(true)
		_setup_qinghe_compact_slots()
		_setup_qinghe_result_panel()
		help_text.text += "\n清河校场：人物上方为气血，-N 为本次受伤"
		help_text.text += "；破招/破势短牌表示真实打断/架势归零"
		help_text.text += "\n格上菱形＝起手方向与射程，出招前仍可闪避"
		_style_qinghe_hp_bar(hero_hp_bar, Color("#69c6ae"))
		_style_qinghe_hp_bar(foe_hp_bar, Color("#e6a06a"))
	elif causeway_art_preview:
		if causeway_draft_style_preview:
			draft_panel.set_causeway_style(true)
			if causeway_authored_motif_preview:
				draft_panel.set_causeway_authored_motif_preview(true)
			if causeway_draft_presentation_trial:
				draft_panel.set_causeway_draft_presentation_trial(true)
		if causeway_prepared_slots_preview:
			_setup_causeway_compact_slots()
			_setup_causeway_result_panel()
			compact_vitals.reparent(header)
			header.move_child(compact_vitals, 2)
			_style_qinghe_hp_bar(hero_hp_bar, Color("#84dcc7"))
			_style_qinghe_hp_bar(foe_hp_bar, Color("#e6a06a"))
			if causeway_hp_readability_preview:
				_setup_causeway_compact_hp()
			if causeway_command_hierarchy_preview:
				_setup_causeway_command_hierarchy()
			if causeway_resource_gauges_preview:
				_setup_causeway_resource_gauges()
		help_text.text += "\n石桥：青环飞梭，-N / 0 为投射伤害\n墙上金叉＝飞梭撞墙，目标未受击"
		if causeway_prepared_slots_preview:
			help_text.text += "\n底部三槽＝出招顺序；青框为下一式，侧边名牌为正在施展的招式"
		if causeway_bolt_recovery_preview:
			help_text.text += "\n格边青箭＝刚发射方向，并非第二枚飞梭"
		if causeway_enemy_windup_cells_preview:
			help_text.text += "\n暖色边轨＝对手起手可及格；只在起手期间显示"
	_setup_input_actions()
	if _gamepad_input_active():
		_setup_gamepad_actions()
		pause_button.focus_neighbor_right = pause_button.get_path_to(exit_button)
		exit_button.focus_neighbor_left = exit_button.get_path_to(pause_button)
		pause_button.focus_next = pause_button.get_path_to(exit_button)
		exit_button.focus_previous = exit_button.get_path_to(pause_button)
	if causeway_gamepad_input_preview:
		help_text.add_theme_font_size_override("font_size", 11)
		help_text.text = "移动  WASD/方向键 · 十字键/左摇杆\n" \
			+ "普攻  J/A    格挡  按住 K/LT\n" \
			+ "出招  L/X    弃牌  U/Y\n" \
			+ "目标  Q/E · LB/RB    爆发  键盘 B/RT\n" \
			+ "模式  M/R3    暂停  Space/Start\n" \
			+ "界面  Tab/Back 聚焦 · B/Esc 返回\n" \
			+ "理招  五式择至多三，聚焦箭头后确认调序\n" \
			+ "青环飞梭  -N/0 伤害；金叉为撞墙\n" \
			+ "暖色边轨  对手起手可及格；青箭为发射方向\n" \
			+ "紫弧起手 · 红闪生效 · 蓝弧收招\n" \
			+ "青框为下一式；侧边名牌为正在施展的招式"
	_block_held_actions_until_release()
	draft_panel.confirmation_requested.connect(_on_draft_confirmation)
	prepared_queue.play_requested.connect(_on_play_requested)
	prepared_queue.discard_requested.connect(_on_discard_requested)
	party_orders.connect("order_requested", _on_party_order_requested)
	party_orders.cell_selection_changed.connect(_update_order_selection)
	party_orders.target_selection_changed.connect(_update_order_selection)
	board_view.order_cell_clicked.connect(_on_order_board_cell_clicked)
	board_view.order_actor_clicked.connect(_on_order_board_actor_clicked)
	board_view.combat_target_actor_clicked.connect(_on_combat_board_actor_clicked)
	pause_button.pressed.connect(_on_pause_button)
	exit_button.pressed.connect(_request_exit)
	compact_play.pressed.connect(_on_compact_play)
	compact_discard.pressed.connect(_on_compact_discard)
	compact_board.pressed.connect(_show_compact_panel.bind("board"))
	compact_cards.pressed.connect(_show_compact_panel.bind("cards"))
	compact_orders.pressed.connect(_show_compact_panel.bind("orders"))
	compact_help.pressed.connect(_open_help)
	help_close.pressed.connect(_close_help)
	# The new C02 composition follows the scoped consumer opt-in. Explicit
	# legacy fixtures keep their previous token/picking/readout branch intact.
	board_view.compact_group_art = board_view.compact_group_art and compact_paused_party_orders
	if compact_paused_party_orders:
		_compact_order_spacer = Control.new()
		_compact_order_spacer.name = "CompactOrderSpace"
		_compact_order_spacer.mouse_filter = Control.MOUSE_FILTER_IGNORE
		main_row.add_child(_compact_order_spacer)
		_compact_order_spacer.hide()
		compact_party_order_sheet = CompactPartyOrderSheet.new()
		compact_party_order_sheet.name = "CompactPartyOrderSheet"
		add_child(compact_party_order_sheet)
		compact_party_order_sheet.proposal_staged.connect(func(proposal: Dictionary) -> void:
			_compact_order_proposal = proposal.duplicate(true))
		compact_party_order_sheet.resume_requested.connect(_toggle_pause)
		compact_party_order_sheet.cancel_requested.connect(_cancel_compact_party_orders)
		compact_party_order_sheet.selection_changed.connect(_update_compact_party_selection)
		compact_party_order_sheet.input_device_changed.connect(_set_causeway_command_hints)
	get_viewport().size_changed.connect(_on_viewport_size_changed)
	if _pending_entry_configured:
		var context_result := validate_pending_entry_context(_pending_entry)
		if not bool(context_result.get("ok", false)):
			_reject_pending_entry(String(context_result.get("diagnostic", "invalid pending context")))
			return
		if not _checkpoint_sink.is_valid():
			_reject_pending_entry("checkpoint sink is missing")
			return
		content_directory = String(_pending_entry["content_directory"])
		scenario_id = String(_pending_entry["scenario_id"])
		preview_battle_id = String(_pending_entry["battle_id"])
		preview_seed = int(_pending_entry["seed"])
		player_actor_id = String(_pending_entry["player_actor_id"])
	var content: Variant
	if _materialized_pending_configured:
		var materialized_diagnostic := materialized_pending_content_diagnostic(
			_pending_entry, _materialized_pending_content)
		if not materialized_diagnostic.is_empty():
			_reject_pending_entry(materialized_diagnostic)
			return
		content = _materialized_pending_content
	else:
		content = ContentLoader.load_directory(content_directory)
	if content == null:
		if _pending_entry_configured:
			_reject_pending_entry("the explicit content bundle could not be loaded")
		else:
			status_label.text = "FIXTURE LOAD FAILED — see Output"
			push_warning("RT-08 session could not load its lab fixture.")
		return
	if not content["scenarios"].has(scenario_id):
		if _pending_entry_configured:
			_reject_pending_entry("the pinned scenario is unavailable in the loaded bundle")
		else:
			status_label.text = "UNKNOWN FIXTURE SCENARIO — see Output"
			push_warning("RT session scenario is missing: %s" % scenario_id)
		return
	_content_bundle = content
	var scenario: RtScenarioDef = content["scenarios"].get(scenario_id) as RtScenarioDef
	if scenario == null:
		if _pending_entry_configured:
			_reject_pending_entry("the pinned scenario definition is invalid")
		else:
			status_label.text = "SPARRING SCENARIO MISSING — see Output"
		return
	if _pending_entry_configured:
		var restored := restore_pending_entry(_pending_entry, _content_bundle)
		if not bool(restored.get("ok", false)):
			_reject_pending_entry(String(restored.get("diagnostic", "checkpoint restore failed")))
			return
		state = restored["state"]
	else:
		state = BattleFactory.begin(content, scenario.id, preview_battle_id, preview_seed)
		if state.is_empty():
			status_label.text = "BATTLE INIT FAILED — see Output"
			return
	var recording: Dictionary = SnapshotCodec.begin(state)
	if recording.get("ok", false):
		replay_transcript = recording["transcript"]
		if not _pending_entry.is_empty():
			_checkpoint_segment_transcript = replay_transcript.duplicate(true)
	else:
		push_warning("RT-11 transcript recording unavailable: %s" % recording.get("diagnostic", "unknown"))
	_hero_id = resolve_player_actor_id(state["actors"], player_actor_id)
	if _hero_id.is_empty():
		status_label.text = "PLAYER ACTOR MISSING — check scene identity"
		push_error("RT session player_actor_id '%s' is missing or is not on the player side." % player_actor_id)
		state = {}
		return
	for actor_id_value in state["actors"]:
		var actor_id := String(actor_id_value)
		if state["actors"][actor_id]["side"] != "player":
			if _target_id.is_empty():
				_target_id = actor_id
	_actor_views[_hero_id] = player_view
	_actor_views[_target_id] = opponent_view
	for actor_id_value in state["actors"].keys():
		var actor_id := String(actor_id_value)
		if _actor_views.has(actor_id):
			continue
		var extra_view: RtCombatantView = ActorViewScene.instantiate()
		actor_column.add_child(extra_view)
		_actor_views[actor_id] = extra_view
	board_view.present_scenario(scenario.to_dict())
	_auto_confirm_non_player_drafts()
	_refresh()
	# Opening opponent draft policy is a deterministic RT state transition too;
	# persist it before yielding the first interactive frame of a production route.
	if not _pending_entry.is_empty() and (String(state.get("terminal_result", "")).is_empty()
			or _is_terminal_drained(state)):
		_request_checkpoint()


func _reject_pending_entry(diagnostic: String) -> void:
	state = {}
	status_label.text = "PENDING ENTRY INVALID — %s" % diagnostic


## The player's view identity is stable across manual, assist and auto control.
static func resolve_player_actor_id(actors: Dictionary, requested_actor_id: String) -> String:
	var actor: Dictionary = actors.get(requested_actor_id, {})
	if actor.is_empty() or String(actor.get("side", "")) != "player":
		return ""
	return requested_actor_id


func _exit_tree() -> void:
	for added in _owned_controller_events:
		var action_name := String(added["action"])
		if InputMap.has_action(action_name):
			InputMap.action_erase_event(action_name, added["event"])
	_owned_controller_events.clear()
	for action_name in _controller_deadzone_before.keys():
		if InputMap.has_action(String(action_name)):
			InputMap.action_set_deadzone(String(action_name),
				float(_controller_deadzone_before[action_name]))
	_controller_deadzone_before.clear()
	for action_name in _owns_actions:
		InputMap.erase_action(action_name)
	_owns_actions.clear()


func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT:
		_set_pause_reason("focus_lost", true)
		_sync_compact_party_modal()
	elif what == NOTIFICATION_APPLICATION_FOCUS_IN:
		_set_pause_reason("focus_lost", false)
		_sync_compact_party_modal()


func export_checkpoint() -> String:
	if state.is_empty():
		return ""
	var captured: Dictionary = SnapshotCodec.capture_checkpoint(state)
	if not captured.get("ok", false):
		return ""
	return SnapshotCodec.encode_checkpoint(captured["checkpoint"])


func present_settlement_receipt(receipt: Dictionary) -> void:
	_settlement_receipt = receipt.duplicate(true)
	_refresh()


func restore_checkpoint(serialized: String) -> Dictionary:
	if _pending_entry_configured:
		return {"ok": false, "diagnostic":
			"pending battle checkpoints must be restored through the host entry context"}
	if not paused:
		return {"ok": false, "diagnostic": "pause the battle before restoring a checkpoint"}
	var restored: Dictionary = SnapshotCodec.decode_checkpoint(serialized, _content_bundle)
	if not restored.get("ok", false):
		return restored
	var restored_state: Dictionary = restored["state"]
	var projectile_diagnostic := _projectile_ledger_diagnostic(restored_state)
	if not projectile_diagnostic.is_empty():
		return {"ok": false, "diagnostic": "restored checkpoint %s" % projectile_diagnostic}
	var fresh_recording: Dictionary = SnapshotCodec.begin(restored_state)
	if not fresh_recording.get("ok", false):
		return {"ok": false, "diagnostic": "restored state cannot start a replay recording"}
	state = restored_state
	_tick_clock.clear_debt()
	replay_transcript = fresh_recording["transcript"]
	_last_diagnostic = ""
	_block_held_actions_until_release()
	_refresh()
	return {"ok": true, "diagnostic": ""}


func _input(event: InputEvent) -> void:
	if not _gamepad_input_active() or not is_node_ready():
		return
	# Show the two primary commands for the device most recently used. This
	# changes only button copy; the scene-owned input mappings remain fixed.
	if event is InputEventJoypadButton and (event as InputEventJoypadButton).pressed:
		_set_causeway_command_hints(true)
	elif event is InputEventJoypadMotion \
			and absf((event as InputEventJoypadMotion).axis_value) >= 0.55:
		_set_causeway_command_hints(true)
	elif event is InputEventKey and (event as InputEventKey).pressed \
			and not (event as InputEventKey).echo:
		_set_causeway_command_hints(false)
	elif event is InputEventMouseButton and (event as InputEventMouseButton).pressed:
		_set_causeway_command_hints(false)
	if compact_paused_party_orders and pause_reasons.has("focus_lost"):
		return
	if compact_paused_party_orders and help_overlay.visible:
		if event.is_action_pressed("ui_cancel") or event.is_action_pressed("rt08_pause"):
			_close_help()
			get_viewport().set_input_as_handled()
		return
	if is_instance_valid(compact_party_order_sheet) and compact_party_order_sheet.visible:
		if event.is_action_pressed("ui_cancel"):
			compact_party_order_sheet.cancel_selection()
			get_viewport().set_input_as_handled()
			return
		if compact_party_order_sheet.handle_selection_input(event):
			get_viewport().set_input_as_handled()
			return
		if event.is_action_pressed(CAUSEWAY_UI_FOCUS_ACTION):
			compact_party_order_sheet.control_for("OrderPicker").grab_focus()
			get_viewport().set_input_as_handled()
			return
	if (event is InputEventJoypadButton or event is InputEventKey) \
			and event.is_action_pressed("rt08_pause") and not event.is_echo():
		if help_overlay.visible:
			_close_help()
		else:
			_toggle_pause()
		get_viewport().set_input_as_handled()
		return
	if event is InputEventJoypadButton and event.is_action_pressed(CAUSEWAY_UI_FOCUS_ACTION):
		_toggle_causeway_ui_focus()
		get_viewport().set_input_as_handled()
		return
	if event.is_action_pressed("ui_cancel"):
		if help_overlay.visible:
			_close_help()
			get_viewport().set_input_as_handled()
		elif paused and pause_reasons.has("manual"):
			pause_button.grab_focus()
			get_viewport().set_input_as_handled()
		elif _causeway_action_ui_has_focus():
			get_viewport().gui_get_focus_owner().release_focus()
			get_viewport().set_input_as_handled()


func _unhandled_key_input(event: InputEvent) -> void:
	if event.is_action_pressed("rt08_pause") and not event.is_echo():
		_toggle_pause()
		get_viewport().set_input_as_handled()


func _run_recorded_step(commands: Array) -> Dictionary:
	var before: Dictionary = state
	var result: Dictionary = BattleStep.step(state, commands)
	if not result.get("ok", false):
		return result
	var next_replay_transcript := replay_transcript
	if not replay_transcript.is_empty():
		var recorded: Dictionary = SnapshotCodec.append_step(replay_transcript, before, commands, result)
		if not recorded.get("ok", false):
			return {"ok": false, "state": {}, "events": [],
				"diagnostics": ["RT-11 transcript recording failed: %s" % recorded.get("diagnostic", "unknown")]}
		next_replay_transcript = recorded["transcript"]
	var next_segment_transcript := _checkpoint_segment_transcript
	if not _checkpoint_segment_transcript.is_empty():
		var segment_recorded: Dictionary = SnapshotCodec.append_step(
			_checkpoint_segment_transcript, before, commands, result)
		if not segment_recorded.get("ok", false):
			return {"ok": false, "state": {}, "events": [],
				"diagnostics": ["checkpoint segment recording failed: %s" % String(
					segment_recorded.get("diagnostic", "unknown"))]}
		next_segment_transcript = segment_recorded["transcript"]
	replay_transcript = next_replay_transcript
	_checkpoint_segment_transcript = next_segment_transcript
	return result


func _physics_process(delta: float) -> void:
	_release_unheld_action_blocks()
	if state.is_empty() or paused or _is_terminal_drained(state):
		return
	if String(state["phase"]) == "draft" and String(state["terminal_result"]).is_empty():
		_tick_clock.clear_debt()
		return
	var step_budget: int = _tick_clock.consume_frame(delta)
	for _step_index in range(step_budget):
		_advance_tick()
		if paused or _is_terminal_drained(state) \
				or (String(state.get("phase", "action")) == "draft" \
				and String(state.get("terminal_result", "")).is_empty()):
			_tick_clock.clear_debt()
			break


func _process(_delta: float) -> void:
	if _controller_draft_focus_pending and draft_panel.is_visible_in_tree() \
			and not draft_panel.candidate_instances.is_empty():
		var first_offer := draft_panel.candidate_control(
			String(draft_panel.candidate_instances[0]), "toggle")
		if first_offer != null and first_offer.is_visible_in_tree():
			first_offer.grab_focus()
			_controller_draft_focus_pending = false
	if _projectile_impact_marks.is_empty():
		return
	var count_before := _projectile_impact_marks.size()
	_prune_projectile_impacts()
	if _projectile_impact_marks.size() != count_before and not state.is_empty():
		_refresh()


func _advance_tick() -> void:
	var commands: Array[Dictionary] = []
	if String(state.get("terminal_result", "")).is_empty():
		commands = _read_player_commands()
	var before: Dictionary = state
	var result: Dictionary = _run_recorded_step(commands)
	if not result.get("ok", false):
		status_label.text = "STEP FAILED — see Output"
		return
	_record_projectile_impacts(before, result.get("events", []))
	_record_causeway_melee_contacts(result["state"], result.get("events", []))
	_emit_qinghe_audio_cues(result.get("events", []))
	state = result["state"]
	_last_diagnostic = String(result.get("diagnostics", []).front()) \
		if not result.get("diagnostics", []).is_empty() else ""
	# A source-specific irreversible boundary must be the last replay step in
	# its submitted segment. Persist before draft policy or another live tick.
	if _save_source_checkpoint_barrier(before):
		return
	if String(state["phase"]) == "draft":
		_auto_confirm_non_player_drafts()
	_refresh()
	if not _pending_entry.is_empty():
		var draft_checkpoint := String(state.get("phase", "")) == "draft" \
			and String(state.get("terminal_result", "")).is_empty()
		var periodic_checkpoint := int(state.get("combat_tick", 0)) > 0 \
			and int(state["combat_tick"]) % 300 == 0 \
			and String(state.get("phase", "")) != "draft" \
			and String(state.get("terminal_result", "")).is_empty()
		var final_checkpoint := _is_terminal_drained(state) and not _is_terminal_drained(before)
		if draft_checkpoint or periodic_checkpoint or final_checkpoint:
			_request_checkpoint()


## Presentation subclasses may request an earlier host-verified save boundary.
## The host independently verifies the source and accepted transition.
func _source_checkpoint_barrier_required(_before: Dictionary, _after: Dictionary) -> bool:
	return false


func _save_source_checkpoint_barrier(before: Dictionary) -> bool:
	if _pending_entry.is_empty() or not _source_checkpoint_barrier_required(before, state):
		return false
	_refresh()
	_request_checkpoint()
	return true


func _is_terminal_drained(battle: Dictionary) -> bool:
	if battle.is_empty() or String(battle.get("terminal_result", "")).is_empty():
		return false
	var projectiles: Variant = battle.get("projectiles", null)
	return typeof(projectiles) == TYPE_ARRAY and (projectiles as Array).is_empty()


func _read_player_commands() -> Array[Dictionary]:
	var result: Array[Dictionary] = []
	if _hero_id.is_empty() or not state["actors"].has(_hero_id) \
			or _gameplay_ui_has_focus():
		return result
	_ensure_target()
	if _action_just_pressed("rt08_target_prev"):
		_cycle_target(-1)
		return result
	if _action_just_pressed("rt08_target_next"):
		_cycle_target(1)
		return result
	if _action_just_pressed("rt09_mode"):
		var current_mode := String(state["actors"][_hero_id].get("control_mode", "manual"))
		var modes := ["manual", "assist", "auto"]
		var next_mode: String = modes[(modes.find(current_mode) + 1) % modes.size()]
		return [_command("set_mode", {"mode": next_mode})]
	if _action_just_pressed("rt13_burst"):
		return [_command("activate_burst", {})]
	if _action_just_pressed("rt08_up"):
		result.append(_move_command(0, -1))
	elif _action_just_pressed("rt08_down"):
		result.append(_move_command(0, 1))
	elif _action_just_pressed("rt08_left"):
		result.append(_move_command(-1, 0))
	elif _action_just_pressed("rt08_right"):
		result.append(_move_command(1, 0))
	if _action_pressed("rt08_guard"):
		result.append(_command("guard", {}))
	elif _action_just_pressed("rt08_attack"):
		result.append(_command("basic_attack", {"target_id": _target_id}))
	elif _action_just_pressed("rt08_play"):
		var prepared: Array = state["actors"][_hero_id]["deck_state"]["prepared"]
		if not prepared.is_empty():
			result.append(_command("play_prepared", _prepared_play_payload(String(prepared[0]))))
	elif _action_just_pressed("rt08_discard"):
		var queue: Array = state["actors"][_hero_id]["deck_state"]["prepared"]
		if not queue.is_empty():
			result.append(_command("discard_prepared", {"card_instance_id": String(queue[0])}))
	var first_seq: int = int(state["actors"][_hero_id]["last_command_seq"]) + 1
	for index in range(result.size()):
		result[index]["seq"] = first_seq + index
	return result


func _move_command(dx: int, dy: int) -> Dictionary:
	var actor: Dictionary = state["actors"][_hero_id]
	return _command("move", {"cell": [int(actor["cell_x"]) + dx, int(actor["cell_y"]) + dy]})


func _command(kind: String, payload: Dictionary) -> Dictionary:
	_request_counter += 1
	var actor: Dictionary = state["actors"][_hero_id]
	return {"schema_version": 1, "battle_id": state["battle_id"],
		"delivery_tick": int(state["combat_tick"]), "seq": int(actor["last_command_seq"]) + 1,
		"request_id": "rt08_%s_%d" % [kind, _request_counter], "actor_id": _hero_id,
		"source": "manual", "kind": kind, "payload": payload}


func _eligible_target_ids() -> Array[String]:
	var ids: Array[String] = []
	for actor_id_value in state.get("actors", {}).keys():
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		if String(actor.get("side", "")) == "enemy" and not bool(actor.get("is_downed", false)) \
				and not bool(actor.get("is_escaped", false)):
			ids.append(actor_id)
	ids.sort()
	return ids


func _ensure_target() -> void:
	var ids := _eligible_target_ids()
	if ids.is_empty():
		_target_id = ""
	elif not ids.has(_target_id):
		_target_id = ids[0]


func _cycle_target(direction: int) -> void:
	var ids := _eligible_target_ids()
	if ids.is_empty():
		_target_id = ""
		return
	var index := ids.find(_target_id)
	if index < 0:
		_target_id = ids[0] if direction >= 0 else ids.back()
	else:
		_target_id = ids[posmod(index + direction, ids.size())]
	_refresh()


func _on_draft_confirmation(instance_ids: Array) -> void:
	if paused or String(state.get("phase", "")) != "draft" \
			or not String(state.get("terminal_result", "")).is_empty() \
			or not state["draft_pending_actors"].has(_hero_id):
		return
	var command := _command("draft_commit", {"card_instance_ids": instance_ids})
	var before: Dictionary = state
	var result: Dictionary = _run_recorded_step([command])
	if result.get("ok", false):
		state = result["state"]
		_last_diagnostic = String(result.get("diagnostics", []).front()) \
			if not result.get("diagnostics", []).is_empty() else ""
		if _save_source_checkpoint_barrier(before):
			return
		_auto_confirm_non_player_drafts()
		if not _pending_entry.is_empty():
			_request_checkpoint()
		if _gamepad_input_active() and String(state.get("phase", "")) == "action":
			_block_held_actions_until_release()
	else:
		status_label.text = "DRAFT FAILED — see Output"
	_refresh()


func _on_play_requested(instance_id: String) -> void:
	_submit_card_command("play_prepared", instance_id)


func _on_discard_requested(instance_id: String) -> void:
	_submit_card_command("discard_prepared", instance_id)


func _on_party_order_requested(companion_id: String, payload: Dictionary) -> void:
	if paused or String(state.get("phase", "")) != "action" \
			or not String(state.get("terminal_result", "")).is_empty() \
			or not state["actors"].has(companion_id):
		return
	_request_counter += 1
	var companion: Dictionary = state["actors"][companion_id]
	var command := {"schema_version": 1, "battle_id": state["battle_id"],
		"delivery_tick": int(state["combat_tick"]), "seq": int(companion["last_command_seq"]) + 1,
		"request_id": "rt10_order_%d" % _request_counter, "actor_id": companion_id,
		"source": "manual", "kind": "set_order", "payload": payload.duplicate(true)}
	var before: Dictionary = state
	var result: Dictionary = _run_recorded_step([command])
	if result.get("ok", false):
		state = result["state"]
		_last_diagnostic = String(result.get("diagnostics", []).front()) \
			if not result.get("diagnostics", []).is_empty() else ""
		if _compact_order_submitting:
			_compact_order_feedback = "指令未接受，请重新选择"
			for accepted_value: Variant in result.get("events", []):
				var accepted: Dictionary = accepted_value
				if String(accepted.get("kind", "")) == "party_order_changed" \
						and String(accepted.get("actor_id", "")) == companion_id:
					_compact_order_feedback = "已下达 · " + _actor_display_name(companion_id)
					break
		if _save_source_checkpoint_barrier(before):
			return
		_refresh()
		for event_value in result.get("events", []):
			var order_event: Dictionary = event_value
			if String(order_event.get("kind", "")) != "party_order_changed" \
					or String(order_event.get("actor_id", "")) != companion_id:
				continue
			var issued_order := String(order_event.get("order", ""))
			if issued_order in ["hold_cell", "withdraw"]:
				var issued_cell: Array = order_event.get("cell", [])
				if issued_cell.size() == 2:
					party_orders.show_cell_feedback("已下达 %d,%d / ORDER ISSUED" % [
						int(issued_cell[0]), int(issued_cell[1])])
			elif issued_order in ["follow", "focus_target", "protect_unit"]:
				party_orders.show_target_feedback("已下达 %s / ORDER ISSUED" % String(
					order_event.get("target_id", "")))


func _on_order_board_cell_clicked(cell: Vector2i) -> void:
	if is_instance_valid(compact_party_order_sheet) and compact_party_order_sheet.visible:
		compact_party_order_sheet.select_cell(cell)
		return
	if state.is_empty() or not group_orders_spatial_preview or not _compact \
			or not party_orders.is_visible_in_tree() or not party_orders.cell_order_active() \
			or paused or String(state.get("phase", "")) != "action" \
			or not String(state.get("terminal_result", "")).is_empty():
		return
	var companion_id := party_orders.selected_companion_id()
	if companion_id.is_empty() or not state["actors"].has(companion_id):
		return
	var selected := [cell.x, cell.y]
	if not GridRules.is_walkable(state["board"], selected):
		party_orders.show_cell_feedback("不可选：墙格 / CHOOSE OPEN GROUND")
		return
	var occupant := GridRules.occupant_at(state["occupancy"], selected)
	var reservation := GridRules.reservation_at(state["move_reservations"], selected)
	if (not occupant.is_empty() and occupant != companion_id) \
			or (not reservation.is_empty() and reservation != companion_id):
		party_orders.show_cell_feedback("不可选：格位被占 / CELL OCCUPIED")
		return
	party_orders.select_cell(cell)


func _on_order_board_actor_clicked(actor_id: String) -> void:
	if is_instance_valid(compact_party_order_sheet) and compact_party_order_sheet.visible:
		compact_party_order_sheet.select_target(actor_id)
		return
	if state.is_empty() or not group_orders_spatial_preview or not _compact \
			or not party_orders.is_visible_in_tree() or not party_orders.target_order_active() \
			or paused or String(state.get("phase", "")) != "action" \
			or not String(state.get("terminal_result", "")).is_empty():
		return
	var companion_id := party_orders.selected_companion_id()
	var actors: Dictionary = state["actors"]
	if companion_id.is_empty() or not actors.has(companion_id) or not actors.has(actor_id) \
			or actor_id == companion_id:
		return
	var companion: Dictionary = actors[companion_id]
	var target: Dictionary = actors[actor_id]
	if bool(companion.get("is_downed", false)) or bool(companion.get("is_escaped", false)) \
			or String(companion.get("side", "")) != "player" \
			or String(companion.get("control_mode", "manual")) == "manual" \
			or bool(target.get("is_downed", false)) or bool(target.get("is_escaped", false)):
		return
	var order := party_orders.selected_order_kind()
	var target_side := "enemy" if order == "focus_target" else "player"
	if String(target.get("side", "")) != target_side:
		party_orders.show_target_feedback("不可选：目标阵营不符 / WRONG SIDE")
		return
	if not party_orders.select_target(actor_id):
		party_orders.show_target_feedback("不可选：目标已失效 / TARGET UNAVAILABLE")


func _on_combat_board_actor_clicked(actor_id: String) -> void:
	if not _combat_board_target_pick_allowed(_compact_panel) \
			or not board_view.is_visible_in_tree() \
			or not board_view.canvas.combat_target_selection_enabled or paused \
			or not _eligible_target_ids().has(actor_id) or _target_id == actor_id:
		return
	_target_id = actor_id
	_refresh()


func _combat_board_target_pick_allowed(panel: String) -> bool:
	if state.is_empty() or not group_board_target_pick_preview or paused \
			or String(state.get("phase", "")) != "action" \
			or not String(state.get("terminal_result", "")).is_empty():
		return false
	return not _compact or panel == "board" \
		or (group_cards_spatial_preview and panel == "cards")


func _update_order_selection() -> void:
	if not is_node_ready():
		return
	var enabled := group_orders_spatial_preview and _compact \
		and party_orders.is_visible_in_tree() \
		and not party_orders.selected_companion_id().is_empty() \
		and not paused and not state.is_empty() \
		and String(state.get("phase", "")) == "action" \
		and String(state.get("terminal_result", "")).is_empty()
	var cell_enabled := enabled and party_orders.cell_order_active()
	var actor_enabled := enabled and party_orders.target_order_active()
	party_orders.set_board_cell_pick_enabled(cell_enabled)
	party_orders.set_board_actor_pick_enabled(actor_enabled)
	board_view.set_order_cell_selection(cell_enabled,
		party_orders.selected_cell() if cell_enabled else Vector2i(-1, -1))
	board_view.set_order_actor_selection(actor_enabled,
		party_orders.selected_target_id() if actor_enabled else "")


func _submit_card_command(kind: String, instance_id: String) -> void:
	if paused or String(state.get("phase", "")) != "action" \
			or not String(state.get("terminal_result", "")).is_empty():
		return
	var payload := {"card_instance_id": instance_id}
	if kind == "play_prepared":
		payload = _prepared_play_payload(instance_id)
	var before: Dictionary = state
	var result: Dictionary = _run_recorded_step([_command(kind, payload)])
	if result.get("ok", false):
		state = result["state"]
		_last_diagnostic = String(result.get("diagnostics", []).front()) \
			if not result.get("diagnostics", []).is_empty() else ""
		if _save_source_checkpoint_barrier(before):
			return
	_shown_prepared = null
	_refresh()


## Local targeting projection shared by keyboard, pointer and controller X.
## The kernel still refuses a forged explicit enemy target for self support.
func _prepared_play_payload(instance_id: String) -> Dictionary:
	var actor: Dictionary = state.get("actors", {}).get(_hero_id, {})
	var skill_id := String(actor.get("deck_state", {}).get("skill_by_instance", {}).get(instance_id, ""))
	var skill: Dictionary = state.get("skills", {}).get(skill_id, {})
	var self_support: bool = int(skill.get("schema_version", 0)) >= 8 \
		and skill.get("action_kind", "") == "support" and skill.get("shape", "") == "self" \
		and skill.get("support_profile", {}).get("kind", "") == "self_shield"
	return {"card_instance_id": instance_id, "target_id": _hero_id if self_support else _target_id}


func _auto_confirm_non_player_drafts() -> void:
	if String(state.get("phase", "")) != "draft" \
			or not String(state.get("terminal_result", "")).is_empty():
		return
	var commands: Array[Dictionary] = []
	var pending: Array = state.get("draft_pending_actors", []).duplicate()
	pending.sort()
	for actor_id_value in pending:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = state["actors"][actor_id]
		if actor_id == _hero_id and String(actor.get("control_mode", "manual")) != "auto":
			continue
		var candidates: Array = actor["deck_state"]["candidates"]
		var selection: Array = candidates.slice(0, mini(3, candidates.size()))
		if actor_id == "rival" \
				and ["rt.ruleset.qinghe_spar_v3", "rt.ruleset.qinghe_spar_v4"].has(
					String(state.get("ruleset_id", ""))):
			var qi_budget := int(actor.get("stats", {}).get("qi", 0))
			var skill_by_instance: Dictionary = actor["deck_state"]["skill_by_instance"]
			var offer_order: Array = candidates.duplicate()
			if qi_budget >= 3:
				for candidate in candidates:
					if String(skill_by_instance.get(String(candidate), "")) == "rt.skill.yard_ying_men":
						offer_order.erase(candidate)
						offer_order.push_front(candidate)
						break
			selection.clear()
			for candidate in offer_order:
				var skill_id := String(skill_by_instance.get(String(candidate), ""))
				var skill: Dictionary = state.get("skills", {}).get(skill_id, {})
				if skill.is_empty():
					continue
				var cost := int(skill.get("qi_cost", 0))
				if cost > qi_budget:
					continue
				selection.append(candidate)
				qi_budget -= cost
				if selection.size() >= 3:
					break
		_request_counter += 1
		commands.append({"schema_version": 1, "battle_id": state["battle_id"],
			"delivery_tick": int(state["combat_tick"]), "seq": int(actor["last_command_seq"]) + 1,
			"request_id": "rt09_auto_draft_%d" % _request_counter, "actor_id": actor_id,
			"source": "npc" if actor["side"] == "enemy" else "auto", "kind": "draft_commit",
			"payload": {"card_instance_ids": selection}})
	if not commands.is_empty():
		var before: Dictionary = state
		var result: Dictionary = _run_recorded_step(commands)
		if result.get("ok", false):
			state = result["state"]
			_save_source_checkpoint_barrier(before)


func _refresh() -> void:
	if state.is_empty() or not is_node_ready():
		return
	_ensure_target()
	_prune_projectile_impacts()
	# A resolved-contact flourish never persists beneath the terminal result.
	board_view.canvas.causeway_contact_reaction_preview = causeway_art_preview \
		and causeway_melee_contact_preview and causeway_contact_reaction_preview \
		and String(state.get("terminal_result", "")).is_empty()
	board_view.canvas.causeway_defense_result_preview = causeway_art_preview \
		and causeway_defense_result_preview \
		and String(state.get("terminal_result", "")).is_empty()
	board_view.canvas.causeway_release_name_preview = causeway_art_preview \
		and causeway_release_name_preview and not paused \
		and String(state.get("phase", "")) == "action" \
		and String(state.get("terminal_result", "")).is_empty()
	board_view.present_battle(state, _target_id, actor_board_marks, _projectile_impact_marks,
		actor_display_names, _hero_id)
	var hero: Dictionary = state["actors"][_hero_id]
	for actor_id_value in state["actors"].keys():
		var actor_id := String(actor_id_value)
		if not _actor_views.has(actor_id):
			var spawned_view: RtCombatantView = ActorViewScene.instantiate()
			actor_column.add_child(spawned_view)
			_actor_views[actor_id] = spawned_view
		var view: RtCombatantView = _actor_views[actor_id]
		view.visible = true
		view.present_actor(_actor_view_facts(actor_id, state["actors"][actor_id]))
	party_orders.call("present_actors", state["actors"], _hero_id)
	var actor_deck: Dictionary = hero["deck_state"]
	var phase: String = String(state["phase"])
	draft_panel.visible = phase == "draft" and state["draft_pending_actors"].has(_hero_id) and not paused
	if not draft_panel.visible:
		_controller_draft_focus_pending = false
	prepared_queue.visible = phase == "action" and not paused
	if draft_panel.visible:
		var draft_key := "%d|%s" % [int(state["combat_tick"]), str(actor_deck["candidates"])]
		if draft_key != _shown_draft_key:
			draft_panel.present_candidates(actor_deck["candidates"], actor_deck["skill_by_instance"],
				state["skills"], int(hero["stats"]["qi"]), int(hero["stats"]["qi_max"]))
			_shown_draft_key = draft_key
			if _gamepad_input_active():
				_controller_draft_focus_pending = true
		if causeway_draft_style_preview:
			draft_panel.present_board_snapshot(state["board"], state["actors"])
	if prepared_queue.visible and (_shown_prepared == null or actor_deck["prepared"] != _shown_prepared):
		prepared_queue.present_queue(actor_deck["prepared"], actor_deck["skill_by_instance"], state["skills"])
		_shown_prepared = actor_deck["prepared"].duplicate()
	var objective_summary := "OBJECTIVE  %s" % String(state["objective"]).to_upper()
	if String(state["objective"]) == "escape":
		var escape_progress: int = int(hero.get("escape_progress", 0))
		var wave_count: int = state.get("reinforcement_queue", []).size()
		objective_summary = "ESCAPE  HERO %d/90  ·  WAVES %d" % [escape_progress, wave_count]
	elif String(state["objective"]) == "defeat_or_escape":
		var ally_progress: int = int(state["actors"].get("companion", {}).get(
			"escape_progress", 0))
		objective_summary = "DEFEAT OR PARTY ESCAPE  ·  HERO %d/90  ·  ALLY %d/90" % [
			int(hero.get("escape_progress", 0)), ally_progress]
	objective_label.text = "%s     TICK  %d     %s" % [
		objective_summary, int(state["combat_tick"]), phase.to_upper()]
	var mode_text := String(hero.get("control_mode", "manual")).to_upper()
	compact_mode_label.text = "MODE %s [M]" % mode_text
	var burst_state := ""
	if bool(hero.get("burst_active", false)):
		burst_state = " · ACTIVE %d" % maxi(0, int(hero.get("burst_until_tick", 0)) - int(state["combat_tick"]))
	elif int(hero.get("momentum_lock_until_tick", 0)) > int(state["combat_tick"]):
		burst_state = " · LOCK %d" % (int(hero["momentum_lock_until_tick"]) - int(state["combat_tick"]))
	var hero_burst: String = "TONGMING %d/100%s [B]" % [int(hero.get("momentum", 0)), burst_state]
	bundle_label.text = "MODE %s [M] · %s   ·   FIXTURE %s   ·   WASD MOVE / J ATTACK / K GUARD / L PLAY / U DISCARD" % [mode_text, hero_burst,
		String(state["content_hash"]).substr(0, 12)]
	pause_button.text = "继续 / RESUME" if paused else "暂停 / PAUSE"
	pause_button.visible = not (qinghe_spar_art and not _settlement_receipt.is_empty() \
		and _is_terminal_drained(state) and not _checkpoint_failed)
	exit_button.disabled = not String(state.get("terminal_result", "")).is_empty() \
		and not _is_terminal_drained(state)
	if paused:
		status_label.text = _checkpoint_failure_diagnostic \
			if _checkpoint_failed else "已暂停 · 战斗时钟与理招随机保持冻结"
	elif not String(state["terminal_result"]).is_empty():
		if not _is_terminal_drained(state):
			status_label.text = "余招结算中 · 场内飞行招式尚未落定" if qinghe_spar_art \
				else "RELEASED ATTACKS RESOLVING"
		elif not _settlement_receipt.is_empty():
			status_label.text = "演武结束" if qinghe_spar_art \
				else "已结算 · %s · 演武无物资奖励" % _settlement_result_label()
		elif _pending_entry.is_empty():
			status_label.text = "本局结果 · %s" % _terminal_result_label()
		else:
			status_label.text = "战局已定 · %s · 按退出结算返回" % _terminal_result_label()
	elif phase == "draft":
		if draft_panel.visible and causeway_draft_style_preview:
			status_label.text = "石桥 · 选至多三式后确认"
		else:
			status_label.text = "理招 / SELECT UP TO THREE CARDS" \
				if draft_panel.visible else "PARTY / OPPONENT DRAFT…"
	elif not _last_diagnostic.is_empty():
		status_label.text = "COMMAND REJECTED · %s" % _last_diagnostic
	else:
		status_label.text = "RT-09 %s CONTROL · TARGET %s [Q/E] · TICK %d" % [
			mode_text, _actor_display_name(_target_id) if not _target_id.is_empty() else "NONE",
			int(state["combat_tick"])]
	_apply_compact_layout(hero, actor_deck, phase)
	if qinghe_spar_art:
		_refresh_qinghe_result_panel()
	if not _host_retry_diagnostic.is_empty():
		status_label.visible = true
		status_label.text = _host_retry_diagnostic
	_refresh_compact_party_orders()


func _on_viewport_size_changed() -> void:
	if not is_inside_tree(): return
	_sync_standalone_root_size()
	if not state.is_empty():
		_refresh()


func _sync_standalone_root_size() -> void:
	if get_parent() == get_tree().root:
		if anchor_left != anchor_right or anchor_top != anchor_bottom:
			set_anchors_preset(Control.PRESET_TOP_LEFT)
		position = Vector2.ZERO
		size = get_viewport_rect().size


func _emit_qinghe_audio_cues(events: Array) -> void:
	# Both previews project the same already-committed battle events into audio cues.
	if not qinghe_spar_art and not (causeway_art_preview and causeway_audio_cues_preview):
		return
	var released := false
	var jing_hong_released := false
	var rival_heavy_released := false
	var causeway_card_release_cue := ""
	var contacted := false
	var guarded := false
	var countered := false
	var guard_broken := false
	for event in events:
		match String(event.get("kind", "")):
			"phase_changed":
				if String(event.get("from", "")) == "windup" \
						and String(event.get("to", "")) == "active":
					if state.get("actors", {}).get(String(event.get("actor_id", "")), {}).get("action_support_kind", "") == "self_shield":
						continue
					released = true
					if String(event.get("actor_id", "")) == _hero_id:
						var hero: Dictionary = state.get("actors", {}).get(_hero_id, {})
						var card_id := String(hero.get("action_card_instance_id", ""))
						var skill_by_instance: Dictionary = hero.get("deck_state", {}).get(
							"skill_by_instance", {})
						var skill_id := String(skill_by_instance.get(card_id, ""))
						jing_hong_released = skill_id \
							== "rt.skill.qinghe_jing_hong"
						if causeway_card_release_audio_preview \
								and String(state.get("ruleset_id", "")) == "rt.ruleset.rt18_causeway_demo_v2":
							var card_cue := String(CAUSEWAY_CARD_RELEASE_CUES.get(skill_id, ""))
							if not card_cue.is_empty():
								causeway_card_release_cue = card_cue
					elif String(event.get("actor_id", "")) == "rival" \
							and ["rt.ruleset.qinghe_spar_v3", "rt.ruleset.qinghe_spar_v4"].has(
								String(state.get("ruleset_id", ""))):
						var rival: Dictionary = state.get("actors", {}).get("rival", {})
						var rival_card_id := String(rival.get("action_card_instance_id", ""))
						var rival_skills: Dictionary = rival.get("deck_state", {}).get(
							"skill_by_instance", {})
						rival_heavy_released = String(rival_skills.get(rival_card_id, "")) \
							== "rt.skill.yard_ying_men"
			"hit":
				contacted = contacted or int(event.get("damage", 0)) > 0
			"blocked":
				guarded = true
			"countered":
				countered = true
			"hard_cc_started":
				var sources: Array = event.get("sources", [])
				guard_broken = guard_broken or sources.has("guard_break")
	if released:
		# Choose one release per combat tick; a recognized card replaces generic release.
		var release_cue := "rt_release"
		if not causeway_card_release_cue.is_empty():
			release_cue = causeway_card_release_cue
		elif jing_hong_released:
			release_cue = "rt_jing_hong_release"
		elif rival_heavy_released:
			release_cue = "rt_rival_heavy_release"
		presentation_cue_requested.emit(release_cue)
	if guard_broken:
		presentation_cue_requested.emit("rt_guard_break")
	elif countered:
		presentation_cue_requested.emit("rt_counter")
	elif guarded:
		presentation_cue_requested.emit("rt_guard")
	elif contacted:
		presentation_cue_requested.emit("rt_contact")


func _record_projectile_impacts(before: Dictionary, events: Array) -> void:
	var projectiles_by_id: Dictionary = {}
	var guard_break_targets: Array[String] = []
	for event in events:
		if String(event.get("kind", "")) == "hard_cc_started":
			var sources: Array = event.get("sources", [])
			if sources.has("guard_break"):
				guard_break_targets.append(String(event.get("actor_id", "")))
	for encoded in before.get("projectiles", []):
		var fields: PackedStringArray = String(encoded).split("|", false)
		if (fields.size() >= 13 and fields.size() <= 19) or (Spatial.is_enabled(before.get("board", {}))
				and not ProjectileRecord.decode(String(encoded), true,
					String(before.get("board", {}).get("lightness", {}).get("policy", "")) == "authored_link_v1").is_empty()):
			projectiles_by_id[String(fields[0])] = fields
	var board: Dictionary = before.get("board", {})
	var terrain: Array = board.get("terrain", [])
	for event in events:
		var kind := String(event.get("kind", ""))
		if (kind == "hit" or kind == "blocked") \
				and (qinghe_spar_art or (causeway_art_preview \
				and String(event.get("source", "")) == "projectile")):
			var target_id := String(event.get("target_id", ""))
			var attacker_id := String(event.get("attacker_id", ""))
			var actors: Dictionary = before.get("actors", {})
			if not actors.has(target_id) or not actors.has(attacker_id):
				continue
			var target: Dictionary = actors[target_id]
			var attacker: Dictionary = actors[attacker_id]
			var hit_tick := int(event.get("tick", -1))
			var special := "guard_break" if guard_break_targets.has(target_id) else \
				"counter" if bool(event.get("countered", false)) else ""
			var precise_guard := bool(event.get("precise_guard", false))
			var coalesced := false
			for index in range(_projectile_impact_marks.size() - 1, -1, -1):
				var mark: Dictionary = _projectile_impact_marks[index]
				if String(mark.get("kind", "")) != "hit" or String(mark.get("target_id", "")) != target_id:
					continue
				if int(mark.get("tick", -2)) == hit_tick:
					mark["damage"] = int(mark["damage"]) + int(event.get("damage", 0))
					mark["guarded"] = bool(mark.get("guarded", false)) and bool(event.get("guarded", false))
					mark["precise_guard"] = bool(mark.get("precise_guard", false)) and precise_guard
					if special == "guard_break" or (not special.is_empty() \
							and String(mark.get("special", "")) != "guard_break"):
						mark["special"] = special
					# Multiple attackers share one badge; no single contact direction remains.
					mark.erase("attacker_cell")
					mark["reaction_frame"] = Engine.get_process_frames()
					var marked_defense := bool(mark.get("guarded", false)) \
						or not String(mark.get("special", "")).is_empty()
					mark["expires_frame"] = Engine.get_process_frames() + (DEFENSE_RESULT_HOLD_FRAMES \
						if causeway_defense_result_preview and marked_defense \
						else HIT_IMPACT_HOLD_FRAMES)
					_projectile_impact_marks[index] = mark
					coalesced = true
				else:
					_projectile_impact_marks.remove_at(index)
			if coalesced:
				continue
			_projectile_impact_marks.append({"cell": [int(target["cell_x"]), int(target["cell_y"])],
				"attacker_cell": [int(attacker["cell_x"]), int(attacker["cell_y"])],
				"kind": "hit", "target_id": target_id, "tick": hit_tick,
				"side": String(attacker["side"]), "damage": int(event.get("damage", 0)),
				"guarded": bool(event.get("guarded", false)), "precise_guard": precise_guard,
				"special": special,
				"reaction_frame": Engine.get_process_frames(),
				"expires_frame": Engine.get_process_frames() + (DEFENSE_RESULT_HOLD_FRAMES \
					if causeway_defense_result_preview \
						and (bool(event.get("guarded", false)) or not special.is_empty()) \
					else HIT_IMPACT_HOLD_FRAMES)})
			continue
		if kind != "projectile_expired" or String(event.get("reason", "")) != "blocked_or_out_of_bounds":
			continue
		var projectile_id := String(event.get("projectile_id", ""))
		if not projectiles_by_id.has(projectile_id):
			continue
		var fields: PackedStringArray = projectiles_by_id[projectile_id]
		var x := int(fields[3]) + int(fields[5])
		var y := int(fields[4]) + int(fields[6])
		var height_impact := fields.size() == ProjectileRecord.HEIGHT_FIELDS
		if height_impact and typeof(event.get("cell", null)) == TYPE_ARRAY:
			x = int(event["cell"][0])
			y = int(event["cell"][1])
		if y < 0 or y >= terrain.size() or x < 0 or x >= String(terrain[y]).length() \
				or (String(terrain[y]).substr(x, 1) != "#" and not height_impact):
			continue
		_projectile_impact_marks.append({"cell": [x, y], "kind": "wall", "side": String(fields[2]),
			"expires_frame": Engine.get_process_frames() + WALL_IMPACT_HOLD_FRAMES})
		if causeway_art_preview and causeway_audio_cues_preview and causeway_stone_stop_audio_preview:
			presentation_cue_requested.emit("rt_stone_stop")


func _record_causeway_melee_contacts(after: Dictionary, events: Array) -> void:
	if not causeway_art_preview or not causeway_melee_contact_preview or qinghe_spar_art:
		return
	var actors: Dictionary = after.get("actors", {})
	var board: Dictionary = after.get("board", {})
	var guard_break_targets: Array[String] = []
	for event in events:
		if String(event.get("kind", "")) == "hard_cc_started":
			var sources: Array = event.get("sources", [])
			if sources.has("guard_break"):
				guard_break_targets.append(String(event.get("actor_id", "")))
	for event in events:
		if String(event.get("source", "")) != "melee" \
				or String(event.get("kind", "")) not in ["hit", "blocked"]:
			continue
		var target_id := String(event.get("target_id", ""))
		var attacker_id := String(event.get("attacker_id", ""))
		var event_tick := int(event.get("tick", -1))
		if event_tick != int(after.get("combat_tick", -1)) - 1 \
				or not actors.has(target_id) or not actors.has(attacker_id):
			continue
		# The event carries IDs and its combat tick, but no cell. Capture the
		# returned state of this same step, after movement commits and hit resolution.
		var target: Dictionary = actors[target_id]
		var attacker: Dictionary = actors[attacker_id]
		var cell := [int(target.get("cell_x", -1)), int(target.get("cell_y", -1))]
		if cell[0] < 0 or cell[0] >= int(board.get("width", 0)) \
				or cell[1] < 0 or cell[1] >= int(board.get("height", 0)):
			continue
		var damage := maxi(0, int(event.get("damage", 0)))
		var guarded := bool(event.get("guarded", false))
		var precise_guard := bool(event.get("precise_guard", false))
		var special := "guard_break" if guard_break_targets.has(target_id) else \
			"counter" if bool(event.get("countered", false)) else ""
		var reaction_facing: Array = []
		if causeway_contact_reaction_preview or causeway_defense_result_preview:
			# Freeze the same resolved step's cardinal approach. Canvas never
			# follows either actor after this event has been detached.
			var dx: int = int(cell[0]) - int(attacker.get("cell_x", -1))
			var dy: int = int(cell[1]) - int(attacker.get("cell_y", -1))
			if (dx == 0 and dy != 0) or (dy == 0 and dx != 0):
				reaction_facing = [signi(dx), signi(dy)]
		var merged := false
		for index in range(_projectile_impact_marks.size() - 1, -1, -1):
			var mark: Dictionary = _projectile_impact_marks[index]
			if String(mark.get("kind", "")) != "melee_contact" \
					or String(mark.get("target_id", "")) != target_id:
				continue
			if int(mark.get("tick", -2)) == event_tick:
				mark["damage"] = int(mark["damage"]) + damage
				mark["guarded"] = bool(mark.get("guarded", false)) and guarded
				mark["precise_guard"] = bool(mark.get("precise_guard", false)) and precise_guard
				if special == "guard_break" or (not special.is_empty() \
						and String(mark.get("special", "")) != "guard_break"):
					mark["special"] = special
				if causeway_contact_reaction_preview or causeway_defense_result_preview:
					if mark.get("reaction_facing", []) != reaction_facing:
						mark.erase("reaction_facing")
					else:
						mark["reaction_frame"] = Engine.get_process_frames()
				mark["expires_frame"] = Engine.get_process_frames() + MELEE_IMPACT_HOLD_FRAMES
				_projectile_impact_marks[index] = mark
				merged = true
			else:
				_projectile_impact_marks.remove_at(index)
		if merged:
			continue
		var contact_mark := {"cell": cell, "kind": "melee_contact",
			"target_id": target_id, "tick": event_tick, "damage": damage,
			"guarded": guarded, "precise_guard": precise_guard, "special": special,
			"side": String(attacker.get("side", "")),
			"expires_frame": Engine.get_process_frames() + MELEE_IMPACT_HOLD_FRAMES}
		if not reaction_facing.is_empty():
			contact_mark["reaction_facing"] = reaction_facing
			contact_mark["reaction_frame"] = Engine.get_process_frames()
		_projectile_impact_marks.append(contact_mark)


func _prune_projectile_impacts() -> void:
	var frame := Engine.get_process_frames()
	for index in range(_projectile_impact_marks.size() - 1, -1, -1):
		if frame >= int(_projectile_impact_marks[index]["expires_frame"]):
			_projectile_impact_marks.remove_at(index)


func _show_compact_panel(panel: String) -> void:
	if panel == "orders" and _compact_party_orders_available():
		open_compact_party_orders()
		return
	_compact_panel = panel
	_refresh()
	if panel == "orders" and _gamepad_input_active() \
			and get_viewport().gui_get_focus_owner() == compact_orders:
		_focus_party_orders_if_open.call_deferred()


func _compact_party_orders_available() -> bool:
	if not compact_paused_party_orders or state.is_empty() \
			or String(state.get("phase", "")) != "action" \
			or not String(state.get("terminal_result", "")).is_empty(): return false
	for id: String in state.get("actors", {}):
		var actor: Dictionary = state["actors"][id]
		if id != _hero_id and String(actor.get("side", "")) == "player" \
				and String(actor.get("control_mode", "manual")) != "manual" \
				and not bool(actor.get("is_downed", false)) and not bool(actor.get("is_escaped", false)):
			return true
	return false


func _compact_party_layout_enabled() -> bool:
	if not compact_paused_party_orders: return false
	for id: String in state.get("actors", {}):
		if id != _hero_id and String(state["actors"][id].get("side", "")) == "player": return true
	return false


func open_compact_party_orders() -> bool:
	if not _compact_party_orders_available() or _checkpoint_failed \
			or pause_reasons.has("help") or pause_reasons.has("focus_lost"): return false
	if not pause_reasons.has("manual"):
		_set_pause_reason("manual", true)
	if _checkpoint_failed: return false
	_compact_panel = "board"
	_compact_order_proposal.clear()
	_compact_order_feedback = ""
	_compact_order_suspended = false
	_compact_order_focus = null
	_compact_order_context = {"battle_id": String(state["battle_id"]),
		"state_hash": PartyStateHash.of(state)}
	compact_party_order_sheet.configure_context(state, _hero_id, actor_display_names)
	_refresh()
	return true


func compact_party_order_facts() -> Dictionary:
	var sheet: Dictionary = compact_party_order_sheet.view_facts() \
		if is_instance_valid(compact_party_order_sheet) else {}
	return {"visible": bool(sheet.get("visible", false)),
		"suspended": _compact_order_suspended,
		"proposal": _compact_order_proposal.duplicate(true), "staged": not _compact_order_proposal.is_empty(),
		"feedback": _compact_order_feedback if not _compact_order_feedback.is_empty() else String(sheet.get("feedback", "")),
		"battle_id": String(_compact_order_context.get("battle_id", "")), "sheet": sheet.duplicate(true)}


func _cancel_compact_party_orders() -> void:
	_compact_order_suspended = false
	_compact_order_focus = null
	_compact_order_proposal.clear()
	_compact_order_context.clear()
	_compact_order_feedback = "指令已取消"
	compact_party_order_sheet.hide()
	_refresh()
	if pause_button.visible: pause_button.grab_focus()


func _compact_party_proposal_diagnostic() -> String:
	if _compact_order_proposal.is_empty(): return ""
	if String(_compact_order_proposal.get("battle_id", "")) != String(state.get("battle_id", "")) \
			or _compact_order_proposal.get("battle_id") != _compact_order_context.get("battle_id"):
		return "战局已变化，请重新选择"
	var id := String(_compact_order_proposal.get("companion_id", ""))
	var actor: Dictionary = state.get("actors", {}).get(id, {})
	if actor.is_empty() or bool(actor.get("is_downed", false)) or bool(actor.get("is_escaped", false)):
		return "同行已无法行动"
	var checked := PartyOrderRules.set_order_deltas(state, id, _compact_order_proposal.get("payload", {}))
	if not bool(checked.get("ok", false)):
		var diagnostic := String(checked.get("diagnostic", ""))
		if diagnostic.contains("occupied") or diagnostic.contains("reserved"): return "所选格已被占用，请重新选择"
		if diagnostic.contains("cell"): return "所选格不可通行，请重新选择"
		return "目标已不可用，请重新选择"
	if PartyStateHash.of(state) != String(_compact_order_context.get("state_hash", "")):
		return "战况已变化，请重新选择"
	return ""


func _resume_compact_party_order() -> void:
	if not is_instance_valid(compact_party_order_sheet): return
	_compact_order_suspended = false
	_compact_order_focus = null
	var proposal := _compact_order_proposal.duplicate(true)
	var diagnostic := _compact_party_proposal_diagnostic()
	_compact_order_proposal.clear()
	_compact_order_context.clear()
	compact_party_order_sheet.hide()
	compact_party_order_sheet.clear_proposal("")
	if not diagnostic.is_empty():
		_compact_order_feedback = diagnostic
	elif not proposal.is_empty():
		# Resume owns one ordinary recorded Step, including that tick's normal
		# policy/movement/hit work. No command or clock ran in the paused sheet.
		_compact_order_feedback = "指令未接受，请重新选择"
		_compact_order_submitting = true
		_on_party_order_requested(String(proposal["companion_id"]), proposal["payload"])
		_compact_order_submitting = false
	_refresh()


func _refresh_compact_party_orders() -> void:
	if not compact_paused_party_orders: return
	_sync_compact_party_modal()
	var available := _compact_party_orders_available()
	compact_orders.text = "同行"
	compact_orders.disabled = not available
	if available:
		party_orders.hide()
		if paused or _compact_panel == "board": actor_scroll.hide()
	if is_instance_valid(compact_party_order_sheet) and compact_party_order_sheet.visible \
			and (not pause_reasons.has("manual") or not available):
		compact_party_order_sheet.hide()
		if not available:
			_compact_order_proposal.clear()
			_compact_order_context.clear()
	if is_instance_valid(_compact_order_spacer):
		var sheet_open: bool = is_instance_valid(compact_party_order_sheet) \
			and (compact_party_order_sheet.visible or _compact_order_suspended)
		_compact_order_spacer.visible = sheet_open
		_compact_order_spacer.custom_minimum_size.x = 212.0 * minf(size.x / 640.0, size.y / 360.0) if sheet_open else 0.0
	board_view.set_group_readout_suspended(paused or help_overlay.visible)
	_update_compact_party_selection()
	if available and not paused and not _compact_order_feedback.is_empty() \
			and _last_diagnostic.is_empty() and _host_retry_diagnostic.is_empty():
		status_label.text = _compact_order_feedback


func _sync_compact_party_modal() -> void:
	if not compact_paused_party_orders or not is_instance_valid(compact_party_order_sheet): return
	var modal := help_overlay.visible or pause_reasons.has("help") or pause_reasons.has("focus_lost")
	if modal and compact_party_order_sheet.visible:
		_compact_order_suspended = true
		var focus: Control = get_viewport().gui_get_focus_owner()
		if focus != null and compact_party_order_sheet.is_ancestor_of(focus):
			_compact_order_focus = focus
		for key: String in ["CompanionPicker", "OrderPicker", "TargetPicker"]:
			var picker: OptionButton = compact_party_order_sheet.control_for(key)
			picker.get_popup().hide()
		compact_party_order_sheet.hide()
		_update_compact_party_selection()
	elif not modal and _compact_order_suspended:
		_compact_order_suspended = false
		if pause_reasons.has("manual") and _compact_party_orders_available():
			compact_party_order_sheet.show()
			_update_compact_party_selection()
			if is_instance_valid(_compact_order_focus) and _compact_order_focus.is_visible_in_tree():
				_compact_order_focus.grab_focus()
			else:
				compact_party_order_sheet.control_for("OrderPicker").grab_focus()
		_compact_order_focus = null


func _update_compact_party_selection() -> void:
	if not compact_paused_party_orders or not is_node_ready(): return
	var enabled: bool = is_instance_valid(compact_party_order_sheet) and compact_party_order_sheet.visible \
		and paused and pause_reasons.has("manual") and not pause_reasons.has("help") \
		and not pause_reasons.has("focus_lost") and not _checkpoint_failed
	if not enabled:
		board_view.set_order_cell_selection(false, Vector2i(-1, -1))
		board_view.set_order_actor_selection(false, "")
		return
	var facts: Dictionary = compact_party_order_sheet.view_facts()
	var cell_order := String(facts["order"]) in ["hold_cell", "withdraw"]
	var cell: Array = facts["cell"]
	board_view.set_combat_target_selection(false)
	board_view.set_order_cell_selection(cell_order, Vector2i(int(cell[0]), int(cell[1])))
	board_view.set_order_actor_selection(not cell_order, String(facts["target_id"]))


func _focus_party_orders_if_open() -> void:
	if _compact_panel != "orders" or not party_orders.is_visible_in_tree() \
			or get_viewport().gui_get_focus_owner() != compact_orders:
		return
	var companion_picker := party_orders.get_node_or_null("%CompanionPicker") as OptionButton
	if companion_picker != null and companion_picker.is_visible_in_tree() \
			and companion_picker.focus_mode != Control.FOCUS_NONE:
		companion_picker.grab_focus()


func _open_help() -> void:
	if help_overlay.visible or state.is_empty():
		return
	if _gamepad_input_active():
		_focus_before_help = get_viewport().gui_get_focus_owner()
	help_overlay.visible = true
	_set_pause_reason("help", true)
	_sync_compact_party_modal()
	help_close.grab_focus()


func _close_help() -> void:
	if not help_overlay.visible:
		return
	help_overlay.visible = false
	help_close.release_focus()
	compact_help.release_focus()
	_set_pause_reason("help", false)
	_sync_compact_party_modal()
	if _gamepad_input_active() and is_instance_valid(_focus_before_help) \
			and _focus_before_help.is_visible_in_tree() \
			and _focus_before_help.focus_mode != Control.FOCUS_NONE \
			and not (is_instance_valid(compact_party_order_sheet) and compact_party_order_sheet.visible):
		_focus_before_help.grab_focus()
	_focus_before_help = null


func _on_compact_play() -> void:
	if compact_play.disabled or not _compact_card_input_ready():
		return
	var prepared: Array = state["actors"][_hero_id]["deck_state"]["prepared"]
	if not prepared.is_empty():
		_submit_card_command("play_prepared", String(prepared[0]))


func _on_compact_discard() -> void:
	if compact_discard.disabled or not _compact_card_input_ready():
		return
	var prepared: Array = state["actors"][_hero_id]["deck_state"]["prepared"]
	if not prepared.is_empty():
		_submit_card_command("discard_prepared", String(prepared[0]))


func _compact_card_input_ready() -> bool:
	if not _compact or paused or state.is_empty() or String(state.get("phase", "")) != "action" \
			or not String(state.get("terminal_result", "")).is_empty():
		return false
	var frame := Engine.get_process_frames()
	if _last_compact_card_input_frame == frame:
		return false
	_last_compact_card_input_frame = frame
	return true


func _setup_qinghe_result_panel() -> void:
	_qinghe_result_panel = PanelContainer.new()
	_qinghe_result_panel.name = "QingheSavedResult"
	_qinghe_result_panel.visible = false
	_qinghe_result_panel.mouse_filter = Control.MOUSE_FILTER_PASS
	_qinghe_result_panel.z_index = 5
	_qinghe_result_panel.anchor_left = 0.5
	_qinghe_result_panel.anchor_right = 0.5
	_qinghe_result_panel.offset_left = -175
	_qinghe_result_panel.offset_right = 175
	_qinghe_result_panel.offset_top = 44
	_qinghe_result_panel.offset_bottom = 164
	var surface := StyleBoxFlat.new()
	surface.bg_color = Color("#151b19f4")
	surface.border_color = Color("#d5ae63")
	surface.set_border_width_all(2)
	surface.set_content_margin_all(10)
	_qinghe_result_panel.add_theme_stylebox_override("panel", surface)
	add_child(_qinghe_result_panel)
	var column := VBoxContainer.new()
	column.add_theme_constant_override("separation", 4)
	_qinghe_result_panel.add_child(column)
	_qinghe_result_eyebrow = Label.new()
	_qinghe_result_eyebrow.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_qinghe_result_eyebrow.add_theme_font_size_override("font_size", 11)
	_qinghe_result_eyebrow.add_theme_color_override("font_color", Color("#9fc4b5"))
	_qinghe_result_eyebrow.text = "清河校场  ·  战果已入档"
	column.add_child(_qinghe_result_eyebrow)
	_qinghe_result_title = Label.new()
	_qinghe_result_title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_qinghe_result_title.add_theme_font_size_override("font_size", 24)
	column.add_child(_qinghe_result_title)
	_qinghe_result_detail = Label.new()
	_qinghe_result_detail.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_qinghe_result_detail.add_theme_font_size_override("font_size", 12)
	_qinghe_result_detail.add_theme_color_override("font_color", Color("#e1d5b8"))
	column.add_child(_qinghe_result_detail)
	var footer_row := HBoxContainer.new()
	footer_row.alignment = BoxContainer.ALIGNMENT_CENTER
	footer_row.add_theme_constant_override("separation", 18)
	column.add_child(footer_row)
	_qinghe_result_footer = Label.new()
	_qinghe_result_footer.add_theme_font_size_override("font_size", 11)
	_qinghe_result_footer.add_theme_color_override("font_color", Color("#84c7ae"))
	footer_row.add_child(_qinghe_result_footer)
	_qinghe_result_return = Button.new()
	_qinghe_result_return.text = "返回清河镇"
	_qinghe_result_return.custom_minimum_size = Vector2(116, 25)
	_qinghe_result_return.focus_mode = Control.FOCUS_ALL
	_qinghe_result_return.add_theme_font_size_override("font_size", 12)
	_qinghe_result_return.pressed.connect(_request_exit)
	footer_row.add_child(_qinghe_result_return)


func _refresh_qinghe_result_panel() -> void:
	_qinghe_result_panel.visible = not _settlement_receipt.is_empty() \
		and _is_terminal_drained(state)
	if not _qinghe_result_panel.visible:
		return
	var hero_stats: Dictionary = state["actors"].get(_hero_id, {}).get("stats", {})
	_qinghe_result_title.text = _settlement_result_label()
	_qinghe_result_title.add_theme_color_override("font_color", Color("#efdda6")
		if String(_settlement_receipt.get("result", "")) == "win" else Color("#e8a48a"))
	_qinghe_result_detail.text = "场内气血 %d/%d   ·   交锋 %d 刻" % [
		int(hero_stats.get("hp", 0)), int(hero_stats.get("hp_max", 0)),
		int(state.get("combat_tick", 0))]
	var reward_coins := int(_settlement_receipt.get("reward_coins", 0))
	var reward_text := "演武无物资奖励" if reward_coins == 0 else "银两 +%d" % reward_coins
	_qinghe_result_footer.text = reward_text


func _setup_qinghe_compact_slots() -> void:
	_qinghe_slot_head_style = StyleBoxFlat.new()
	_qinghe_slot_head_style.bg_color = Color("#29231b")
	_qinghe_slot_head_style.border_color = Color("#d2ad65")
	_qinghe_slot_head_style.set_border_width_all(1)
	_qinghe_slot_head_style.set_content_margin_all(3)
	_qinghe_slot_idle_style = StyleBoxFlat.new()
	_qinghe_slot_idle_style.bg_color = Color("#1b1b18")
	_qinghe_slot_idle_style.border_color = Color("#574c3c")
	_qinghe_slot_idle_style.set_border_width_all(1)
	_qinghe_slot_idle_style.set_content_margin_all(3)
	_qinghe_slot_bar = HBoxContainer.new()
	_qinghe_slot_bar.name = "QinghePreparedSlots"
	_qinghe_slot_bar.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_qinghe_slot_bar.add_theme_constant_override("separation", 3)
	compact_bar.add_child(_qinghe_slot_bar)
	compact_bar.move_child(_qinghe_slot_bar, 1)
	for index in range(3):
		var panel := PanelContainer.new()
		panel.custom_minimum_size = Vector2(92, 40)
		panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
		_qinghe_slot_bar.add_child(panel)
		_qinghe_slot_panels.append(panel)
		var column := VBoxContainer.new()
		column.alignment = BoxContainer.ALIGNMENT_CENTER
		column.add_theme_constant_override("separation", 0)
		column.mouse_filter = Control.MOUSE_FILTER_IGNORE
		panel.add_child(column)
		var title := Label.new()
		title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		title.add_theme_font_size_override("font_size", 12)
		title.mouse_filter = Control.MOUSE_FILTER_IGNORE
		column.add_child(title)
		_qinghe_slot_title_labels.append(title)
		var detail := Label.new()
		detail.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		detail.add_theme_font_size_override("font_size", 11 if b01_full_prepared_labels else 12)
		detail.mouse_filter = Control.MOUSE_FILTER_IGNORE
		column.add_child(detail)
		_qinghe_slot_detail_labels.append(detail)


func _refresh_qinghe_compact_slots(prepared: Array, actor_deck: Dictionary, hero: Dictionary) -> void:
	var skill_by_instance: Dictionary = actor_deck.get("skill_by_instance", {})
	var qi := int(hero.get("stats", {}).get("qi", 0))
	for index in range(3):
		var panel := _qinghe_slot_panels[index]
		var title := _qinghe_slot_title_labels[index]
		var detail := _qinghe_slot_detail_labels[index]
		var active := index == 0 and not prepared.is_empty()
		panel.add_theme_stylebox_override("panel", _qinghe_slot_head_style if active
			else _qinghe_slot_idle_style)
		if index >= prepared.size():
			title.text = "%d   空位" % (index + 1)
			detail.text = "待理招"
			title.add_theme_color_override("font_color", Color("#938b7c"))
			detail.add_theme_color_override("font_color", Color("#766e61"))
			continue
		var instance_id := String(prepared[index])
		var skill_id := String(skill_by_instance.get(instance_id, ""))
		var definition: Dictionary = state["skills"].get(skill_id, {})
		var display_name := String(definition.get("display_name", skill_id))
		var cost := int(definition.get("qi_cost", 0))
		var range_cells := int(definition.get("range_cells", 0))
		var projectile := String(definition.get("shape", "")) == "line_projectile"
		if b01_full_prepared_labels and display_name.ends_with("（试招）"):
			# The source-stage qualifier shares the second line with Qi and range;
			# all three full names fit without moving the board or command bar.
			title.text = "%s%d  %s" % ["▶" if active else "", index + 1,
				display_name.trim_suffix("（试招）")]
			detail.text = "（试招）%d气·%s%d格" % [cost, "射" if projectile else "近", range_cells]
		else:
			var reach := "射程" if projectile else "近身"
			title.text = "%s%d   %s" % ["▶" if active else "", index + 1,
				display_name.left(5)]
			detail.text = "耗气 %d    %s %d格" % [cost, reach, range_cells]
		if definition.get("support_profile", {}).get("kind", "") == "self_shield":
			detail.text = "耗气 %d · 自身护盾 %d" % [cost, int(definition["support_profile"]["amount"])]
		title.add_theme_color_override("font_color", Color("#f3dfab") if active
			else Color("#ded2bb"))
		detail.add_theme_color_override("font_color", Color("#d2c29f") if qi >= cost
			else Color("#d58d79"))


func _setup_causeway_command_hierarchy() -> void:
	# At 640px the commands, gaps and safe edges leave roughly 440px for
	# three full-name slots. This scene has no allied orders.
	for row_node in [header, compact_bar]:
		var row: HBoxContainer = row_node as HBoxContainer
		row.add_theme_constant_override("separation", 2)
		var left_pad := Control.new()
		left_pad.name = "CausewaySafeLeft"
		left_pad.custom_minimum_size = Vector2(4.0, 0.0)
		left_pad.mouse_filter = Control.MOUSE_FILTER_IGNORE
		row.add_child(left_pad)
		row.move_child(left_pad, 0)
		var right_pad := Control.new()
		right_pad.name = "CausewaySafeRight"
		right_pad.custom_minimum_size = Vector2(4.0, 0.0)
		right_pad.mouse_filter = Control.MOUSE_FILTER_IGNORE
		row.add_child(right_pad)
	compact_orders.visible = false
	_style_causeway_command_button(compact_play, 60.0, Color("#2b6257"),
		Color("#84dcc7"), Color("#eafff7"), 14)
	_style_causeway_command_button(compact_discard, 38.0, Color("#29312e"),
		Color("#9c8c70"), Color("#e5d5ba"), 12)
	for button_node in [compact_board, compact_cards, compact_help]:
		var button: Button = button_node as Button
		_style_causeway_command_button(button, 27.0, Color("#172421"),
			Color("#60786e"), Color("#cbd9d0"), 13)
	compact_board.tooltip_text = "返回战盘"
	compact_cards.tooltip_text = "查看预备牌"
	compact_help.tooltip_text = "操作说明"
	if causeway_gamepad_input_preview:
		_set_causeway_command_hints(false)


func _set_causeway_command_hints(gamepad: bool) -> void:
	if _causeway_gamepad_hints == gamepad and compact_play.text == \
			("X 出招" if gamepad else "L 出招"):
		return
	_causeway_gamepad_hints = gamepad
	compact_play.text = "X 出招" if gamepad else "L 出招"
	compact_discard.text = "Y 弃" if gamepad else "U 弃"


func _style_causeway_command_button(button: Button, min_width: float,
		fill: Color, border: Color, ink: Color, font_size: int) -> void:
	button.custom_minimum_size = Vector2(min_width, 0.0)
	button.add_theme_font_size_override("font_size", font_size)
	button.add_theme_color_override("font_color", ink)
	button.add_theme_color_override("font_hover_color", ink)
	button.add_theme_color_override("font_pressed_color", ink)
	button.add_theme_color_override("font_disabled_color", ink.darkened(0.43))
	for state_name in ["normal", "hover", "pressed", "disabled"]:
		var style := StyleBoxFlat.new()
		style.bg_color = fill.lightened(0.16) if state_name == "hover" else \
			fill.darkened(0.16) if state_name == "pressed" else \
			fill.darkened(0.40) if state_name == "disabled" else fill
		style.border_color = border.darkened(0.40) if state_name == "disabled" else border
		style.set_border_width_all(1)
		style.set_content_margin_all(2)
		button.add_theme_stylebox_override(state_name, style)
	var focus_style := StyleBoxFlat.new()
	focus_style.bg_color = Color(0.0, 0.0, 0.0, 0.0)
	focus_style.border_color = Color("#f4dc9a")
	focus_style.set_border_width_all(2)
	button.add_theme_stylebox_override("focus", focus_style)


func _setup_causeway_compact_hp() -> void:
	# The front-door header keeps its two bars, but gives current HP a stable,
	# larger numeral and leaves the maximum as quieter supporting information.
	# Center the bars vertically with those numerals in the 28px action header.
	compact_vitals.add_theme_constant_override("separation", 3)
	for bar in [hero_hp_bar, foe_hp_bar]:
		bar.custom_minimum_size.y = 7.0
		bar.size_flags_vertical = Control.SIZE_SHRINK_CENTER
	for current_label in [hero_hud_value, foe_hud_value]:
		current_label.custom_minimum_size.x = 27.0
		current_label.horizontal_alignment = HORIZONTAL_ALIGNMENT_RIGHT
		current_label.clip_text = true
		current_label.add_theme_font_size_override("font_size", 16)
	_causeway_hero_hp_max = _make_causeway_hp_max_label(hero_hud_value,
		"CausewayHeroHpMax", Color("#a8bcb0"))
	_causeway_foe_hp_max = _make_causeway_hp_max_label(foe_hud_value,
		"CausewayFoeHpMax", Color("#c2ad94"))


func _make_causeway_hp_max_label(current_label: Label, label_name: String,
		ink: Color) -> Label:
	var max_label := Label.new()
	max_label.name = label_name
	max_label.custom_minimum_size.x = 26.0
	max_label.add_theme_font_size_override("font_size", 9)
	max_label.add_theme_color_override("font_color", ink)
	max_label.mouse_filter = Control.MOUSE_FILTER_IGNORE
	compact_vitals.add_child(max_label)
	compact_vitals.move_child(max_label, current_label.get_index() + 1)
	return max_label


func _setup_causeway_resource_gauges() -> void:
	# Presentation-only meters replace the normal action status sentence. Status
	# remains available for draft, pause, diagnostics and terminal messaging.
	# The pixel font draws above a label's rect. Inset the resource labels to
	# align with the HP row and leave their thin meters beneath the captions.
	_causeway_resource_inset = MarginContainer.new()
	_causeway_resource_inset.name = "CausewayResourceInset"
	_causeway_resource_inset.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_causeway_resource_inset.add_theme_constant_override("margin_top", 9)
	_causeway_resource_inset.mouse_filter = Control.MOUSE_FILTER_IGNORE
	header.add_child(_causeway_resource_inset)
	header.move_child(_causeway_resource_inset, status_label.get_index() + 1)
	_causeway_resource_row = HBoxContainer.new()
	_causeway_resource_row.name = "CausewayResourceGauges"
	_causeway_resource_row.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_causeway_resource_row.add_theme_constant_override("separation", 5)
	_causeway_resource_row.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_causeway_resource_inset.add_child(_causeway_resource_row)
	var qi_meter := _make_causeway_resource_gauge("QiGauge", Color("#7bdeca"))
	_causeway_qi_caption = qi_meter["caption"]
	_causeway_qi_bar = qi_meter["bar"]
	var poise_meter := _make_causeway_resource_gauge("PoiseGauge", Color("#d5a875"))
	_causeway_poise_caption = poise_meter["caption"]
	_causeway_poise_bar = poise_meter["bar"]


func _make_causeway_resource_gauge(gauge_name: String, fill_color: Color) -> Dictionary:
	var column := VBoxContainer.new()
	column.name = gauge_name
	column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	column.custom_minimum_size = Vector2(83.0, 0.0)
	column.add_theme_constant_override("separation", 1)
	column.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_causeway_resource_row.add_child(column)
	var caption := Label.new()
	caption.add_theme_font_size_override("font_size", 10)
	caption.add_theme_color_override("font_color", fill_color.lightened(0.10))
	caption.clip_text = true
	caption.mouse_filter = Control.MOUSE_FILTER_IGNORE
	column.add_child(caption)
	var bar := ProgressBar.new()
	bar.custom_minimum_size = Vector2(83.0, 6.0)
	bar.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	bar.show_percentage = false
	bar.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var background := StyleBoxFlat.new()
	background.bg_color = Color("#1b2727")
	background.border_color = Color("#52625a")
	background.set_border_width_all(1)
	var fill := StyleBoxFlat.new()
	fill.bg_color = fill_color
	fill.border_color = fill_color.lightened(0.17)
	fill.set_border_width_all(1)
	bar.add_theme_stylebox_override("background", background)
	bar.add_theme_stylebox_override("fill", fill)
	column.add_child(bar)
	return {"caption": caption, "bar": bar}


func _setup_causeway_compact_slots() -> void:
	_causeway_slot_head_style = StyleBoxFlat.new()
	_causeway_slot_head_style.bg_color = Color("#203f39")
	_causeway_slot_head_style.border_color = Color("#84dcc7")
	_causeway_slot_head_style.set_border_width_all(1)
	_causeway_slot_head_style.set_content_margin_all(3)
	_causeway_slot_idle_style = StyleBoxFlat.new()
	_causeway_slot_idle_style.bg_color = Color("#1b2624")
	_causeway_slot_idle_style.border_color = Color("#74634a")
	_causeway_slot_idle_style.set_border_width_all(1)
	_causeway_slot_idle_style.set_content_margin_all(3)
	_causeway_slot_bar = HBoxContainer.new()
	_causeway_slot_bar.name = "CausewayPreparedSlots"
	_causeway_slot_bar.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_causeway_slot_bar.add_theme_constant_override("separation", 3)
	compact_bar.add_child(_causeway_slot_bar)
	compact_bar.move_child(_causeway_slot_bar, 1)
	for index in range(3):
		var panel := PanelContainer.new()
		panel.custom_minimum_size = Vector2(92, 40)
		panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
		_causeway_slot_bar.add_child(panel)
		_causeway_slot_panels.append(panel)
		var slot_content: Control = panel
		if causeway_slot_motif_preview:
			var row := HBoxContainer.new()
			row.alignment = BoxContainer.ALIGNMENT_CENTER
			row.add_theme_constant_override("separation", 2)
			row.mouse_filter = Control.MOUSE_FILTER_IGNORE
			panel.add_child(row)
			slot_content = row
			var motif_frame := PanelContainer.new()
			motif_frame.custom_minimum_size = Vector2(24, 24)
			motif_frame.mouse_filter = Control.MOUSE_FILTER_IGNORE
			motif_frame.visible = false
			row.add_child(motif_frame)
			_causeway_slot_motif_frames.append(motif_frame)
			var motif_icon := TextureRect.new()
			motif_icon.custom_minimum_size = Vector2(20, 20)
			motif_icon.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
			motif_icon.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
			motif_icon.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
			motif_icon.mouse_filter = Control.MOUSE_FILTER_IGNORE
			motif_frame.add_child(motif_icon)
			_causeway_slot_motif_icons.append(motif_icon)
		var column := VBoxContainer.new()
		column.alignment = BoxContainer.ALIGNMENT_CENTER
		if causeway_slot_motif_preview:
			column.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		column.add_theme_constant_override("separation", 0)
		column.mouse_filter = Control.MOUSE_FILTER_IGNORE
		slot_content.add_child(column)
		var title := Label.new()
		title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		title.add_theme_font_size_override("font_size", 12)
		title.mouse_filter = Control.MOUSE_FILTER_IGNORE
		column.add_child(title)
		_causeway_slot_title_labels.append(title)
		var detail := Label.new()
		detail.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		detail.add_theme_font_size_override("font_size", 12)
		detail.mouse_filter = Control.MOUSE_FILTER_IGNORE
		column.add_child(detail)
		_causeway_slot_detail_labels.append(detail)


func _refresh_causeway_compact_slots(prepared: Array, actor_deck: Dictionary,
		hero: Dictionary) -> void:
	var skill_by_instance: Dictionary = actor_deck.get("skill_by_instance", {})
	var qi := int(hero.get("stats", {}).get("qi", 0))
	for index in range(3):
		var panel := _causeway_slot_panels[index]
		var title := _causeway_slot_title_labels[index]
		var detail := _causeway_slot_detail_labels[index]
		if causeway_command_hierarchy_preview or causeway_slot_motif_preview:
			title.add_theme_font_size_override("font_size", 12)
		var active := index == 0 and not prepared.is_empty()
		panel.add_theme_stylebox_override("panel", _causeway_slot_head_style if active
			else _causeway_slot_idle_style)
		if index >= prepared.size():
			if causeway_slot_motif_preview:
				_causeway_slot_motif_frames[index].visible = false
				_causeway_slot_motif_icons[index].texture = null
				_causeway_slot_motif_skill_ids[index] = ""
			title.text = "%d  空位" % (index + 1)
			detail.text = "待理招"
			title.add_theme_color_override("font_color", Color("#b6ad9a"))
			detail.add_theme_color_override("font_color", Color("#b6ad9a"))
			continue
		var instance_id := String(prepared[index])
		var skill_id := String(skill_by_instance.get(instance_id, ""))
		var definition: Dictionary = state["skills"].get(skill_id, {})
		if causeway_slot_motif_preview:
			var motif_frame := _causeway_slot_motif_frames[index]
			var motif_icon := _causeway_slot_motif_icons[index]
			if _causeway_slot_motif_skill_ids[index] != skill_id:
				motif_icon.texture = _causeway_slot_motif_texture(skill_id)
				if motif_icon.texture != null:
					motif_frame.add_theme_stylebox_override("panel",
						_causeway_slot_motif_style(skill_id))
				_causeway_slot_motif_skill_ids[index] = skill_id
			motif_frame.visible = motif_icon.texture != null
		var full_name := String(definition.get("display_name", skill_id))
		var technique_name := full_name if causeway_command_hierarchy_preview or causeway_slot_motif_preview \
			or full_name.length() <= 5 \
			else full_name.left(4) + "…"
		if causeway_slot_motif_preview:
			title.add_theme_font_size_override("font_size", 11 if full_name.length() <= 5 else 10)
		elif causeway_command_hierarchy_preview and full_name.length() > 5:
			title.add_theme_font_size_override("font_size", 11 if full_name.length() <= 7 else 10)
		var cost := int(definition.get("qi_cost", 0))
		var reach := "射" if String(definition.get("shape", "")) == "line_projectile" else "近"
		title.text = "%s%d  %s" % ["▶" if active else "", index + 1, technique_name]
		if active and (causeway_command_hierarchy_preview or causeway_slot_motif_preview):
			detail.add_theme_font_size_override("font_size", 10)
			detail.text = "待出 · 气%d/%s%d格" % [cost, reach,
				int(definition.get("range_cells", 0))]
		else:
			detail.add_theme_font_size_override("font_size", 12)
			detail.text = "气%d  ·  %s%d格" % [cost, reach,
				int(definition.get("range_cells", 0))]
		if definition.get("support_profile", {}).get("kind", "") == "self_shield":
			detail.text = "气%d · 自身护盾%d" % [cost, int(definition["support_profile"]["amount"])]
		title.add_theme_color_override("font_color", Color("#a8efdd") if active
			else Color("#e3d5b5"))
		detail.add_theme_color_override("font_color", Color("#d0c8ad") if qi >= cost
			else Color("#e9a58d"))


func _causeway_slot_motif_texture(skill_id: String) -> Texture2D:
	match skill_id:
		"rt.skill.causeway_bolt", "rt.skill.causeway_piercing_bolt", \
			"rt.skill.causeway_heart_arrow":
			return CAUSEWAY_MOTIF_PROJECTILE
		"rt.skill.causeway_sweeping_cut":
			return CAUSEWAY_MOTIF_SWEEP
		"rt.skill.causeway_quick_cut":
			return CAUSEWAY_MOTIF_QUICK_CUT
		"rt.skill.causeway_feint":
			return CAUSEWAY_MOTIF_FEINT
		"rt.skill.causeway_finisher":
			return CAUSEWAY_MOTIF_FINISHER
	return null


func _causeway_slot_motif_style(skill_id: String) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = Color("#11221f")
	# The two prepared bolts share one family image. Their names stay complete;
	# a different frame gives the piercing variant a second visual distinction.
	style.border_color = Color("#cfa16a") if skill_id == "rt.skill.causeway_piercing_bolt" \
		else Color("#e2c785") if skill_id == "rt.skill.causeway_heart_arrow" \
		else Color("#87d9c6") if skill_id == "rt.skill.causeway_bolt" \
		else Color("#a8916a")
	style.set_border_width_all(1)
	style.set_content_margin_all(2)
	return style


func _setup_causeway_result_panel() -> void:
	_causeway_result_panel = PanelContainer.new()
	_causeway_result_panel.name = "CausewayResultPanel"
	_causeway_result_panel.visible = false
	_causeway_result_panel.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_causeway_result_panel.z_index = 5
	_causeway_result_panel.anchor_left = 0.5
	_causeway_result_panel.anchor_right = 0.5
	_causeway_result_panel.offset_left = -145.0
	_causeway_result_panel.offset_right = 145.0
	_causeway_result_panel.offset_top = 38.0
	_causeway_result_panel.offset_bottom = 112.0
	var frame := StyleBoxFlat.new()
	frame.bg_color = Color("#142522ed")
	frame.border_color = Color("#c7a36d")
	frame.set_border_width_all(1)
	frame.set_content_margin_all(5)
	_causeway_result_panel.add_theme_stylebox_override("panel", frame)
	add_child(_causeway_result_panel)
	var column := VBoxContainer.new()
	column.alignment = BoxContainer.ALIGNMENT_CENTER
	column.add_theme_constant_override("separation", 0)
	column.mouse_filter = Control.MOUSE_FILTER_IGNORE
	_causeway_result_panel.add_child(column)
	var eyebrow := Label.new()
	eyebrow.text = "石桥试炼  /  CAUSEWAY"
	eyebrow.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	eyebrow.add_theme_font_size_override("font_size", 10)
	eyebrow.add_theme_color_override("font_color", Color("#c7a36d"))
	column.add_child(eyebrow)
	_causeway_result_title = Label.new()
	_causeway_result_title.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_causeway_result_title.add_theme_font_size_override("font_size", 20)
	_causeway_result_title.add_theme_color_override("font_color", Color("#f4e0aa"))
	column.add_child(_causeway_result_title)
	_causeway_result_detail = Label.new()
	_causeway_result_detail.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_causeway_result_detail.add_theme_font_size_override("font_size", 11)
	_causeway_result_detail.add_theme_color_override("font_color", Color("#d6d1bf"))
	column.add_child(_causeway_result_detail)


func _configure_group_context_presentation() -> void:
	# One scene-local hierarchy; the committed context text itself is unchanged.
	for label in [group_next_card, group_aim, group_order, group_exit]:
		label.add_theme_font_override("font", GroupUi.BODY_FONT)
		label.add_theme_font_size_override("font_size", GroupUi.CAPTION_SIZE)
		label.add_theme_color_override("font_color", GroupUi.MUTED)
	group_threat.add_theme_font_override("font", GroupUi.BODY_FONT)
	group_threat.add_theme_font_size_override("font_size", GroupUi.BODY_SIZE)
	group_threat.add_theme_constant_override("line_spacing", 1)
	group_threat.add_theme_color_override("font_color", GroupUi.DANGER)
	party_orders.set_group_context_style()


func _apply_compact_layout(hero: Dictionary, actor_deck: Dictionary, phase: String) -> void:
	var causeway_hud := causeway_art_preview and not qinghe_spar_art \
		and causeway_prepared_slots_preview
	var use_compact := _compact_party_layout_enabled() or get_viewport_rect().size.x <= 800.0 \
			or get_viewport_rect().size.y <= 500.0
	# Keep the taller five-offer draft layout; the native board starts at action
	# and remains the same size under the terminal result overlay.
	var full_causeway_layout := use_compact and phase != "draft" \
		and causeway_art_preview and not qinghe_spar_art \
		and causeway_full_board_preview and get_viewport_rect().size.x >= 640.0 \
		and get_viewport_rect().size.y >= 360.0
	if outer_bands != null:
		outer_bands.visible = full_causeway_layout
	if use_compact != _compact or full_causeway_layout != _full_causeway_layout:
		var was_full_causeway_layout := _full_causeway_layout
		_compact = use_compact
		_full_causeway_layout = full_causeway_layout
		# Keep the fixed 9x5 action board, header, and command bar in one
		# 640x360 logical stage when the viewport is taller than 16:9.
		# Drafts retain the full viewport height for their five offer rows.
		if _full_causeway_layout:
			margin.anchor_top = 0.5
			margin.anchor_bottom = 0.5
			margin.offset_top = -180.0
			margin.offset_bottom = 180.0
		else:
			margin.anchor_top = 0.0
			margin.anchor_bottom = 1.0
			margin.offset_top = 0.0
			margin.offset_bottom = 0.0
		var edge := 0 if _full_causeway_layout else 6 if _compact else 28
		margin.add_theme_constant_override("margin_left", edge)
		margin.add_theme_constant_override("margin_right", edge)
		margin.add_theme_constant_override("margin_top", 0 if _full_causeway_layout else 6 if _compact else 22)
		margin.add_theme_constant_override("margin_bottom", 0 if _full_causeway_layout else 6 if _compact else 22)
		layout.add_theme_constant_override("separation", 2 if _full_causeway_layout else 4 if _compact else 16)
		main_row.add_theme_constant_override("separation", 0 if _compact else 18)
		header.custom_minimum_size = Vector2(0, 28) if _full_causeway_layout else Vector2.ZERO
		compact_bar.custom_minimum_size = Vector2(0, 46) if _full_causeway_layout else Vector2.ZERO
		title_label.visible = not _compact
		objective_label.visible = not _compact
		footer.visible = not _compact
		compact_bar.visible = _compact
		compact_vitals.visible = _compact and qinghe_spar_art
		compact_help.visible = _compact
		board_view.custom_minimum_size = Vector2.ZERO if _compact else Vector2(580, 440)
		board_view.board_title.visible = not _compact
		board_view.board_subtitle.visible = not _compact
		if _full_causeway_layout:
			board_view.add_theme_stylebox_override("panel", StyleBoxEmpty.new())
		elif was_full_causeway_layout:
			board_view.remove_theme_stylebox_override("panel")
		var padding := board_view.get_node("Padding") as MarginContainer
		padding.add_theme_constant_override("margin_left", 0 if _full_causeway_layout else 4 if _compact else 18)
		padding.add_theme_constant_override("margin_right", 0 if _full_causeway_layout else 4 if _compact else 18)
		padding.add_theme_constant_override("margin_top", 0 if _full_causeway_layout else 4 if _compact else 16)
		padding.add_theme_constant_override("margin_bottom", 0 if _full_causeway_layout else 4 if _compact else 16)
		board_view.canvas.compact = _compact
		board_view.canvas.queue_redraw()
		actor_scroll.custom_minimum_size = Vector2.ZERO
	if not _compact:
		prepared_queue.custom_minimum_size.y = 180.0
		if group_decision_context.visible:
			group_decision_context.visible = false
			actor_column.add_theme_constant_override("separation", 14)
		if party_orders.get_theme_constant("separation") != 5:
			party_orders.add_theme_constant_override("separation", 5)
		board_view.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		party_orders.set_board_cell_pick_enabled(false)
		party_orders.set_board_actor_pick_enabled(false)
		board_view.set_order_cell_selection(false, Vector2i(-1, -1))
		board_view.set_order_actor_selection(false, "")
		board_view.set_combat_target_selection(_combat_board_target_pick_allowed("board"))
		if _causeway_resource_row != null:
			_causeway_resource_inset.visible = false
			status_label.visible = true
		if causeway_hud:
			_causeway_result_panel.visible = false
		board_view.visible = true
		actor_scroll.visible = true
		party_orders.visible = true
		return
	for view in _actor_views.values():
		(view as RtCombatantView).visible = false
	var pending_draft: bool = phase == "draft" and state["draft_pending_actors"].has(_hero_id)
	if causeway_hud:
		compact_vitals.visible = not pending_draft
	var saved_qinghe_result := qinghe_spar_art and not _settlement_receipt.is_empty() \
		and _is_terminal_drained(state)
	var panel := "cards" if pending_draft else _compact_panel
	if paused or not String(state.get("terminal_result", "")).is_empty():
		panel = "board"
	if panel == "orders" and party_orders.selected_companion_id().is_empty():
		panel = "board"
	# Keep the canonical positions visible beside C02's live draft and orders.
	# Both panels remain presentation-only until their commands reach the reducer.
	var group_board_draft := group_draft_spatial_preview and pending_draft and not paused
	var orders_open := panel == "orders" \
		and phase == "action" and String(state.get("terminal_result", "")).is_empty() \
		and not paused
	var group_board_orders := group_orders_spatial_preview and orders_open
	var group_board_cards := group_cards_spatial_preview and panel == "cards" \
		and phase == "action" and String(state.get("terminal_result", "")).is_empty() \
		and not paused
	var show_group_context := group_decision_context_preview \
		and String(state.get("objective", "")) == "defeat_or_escape" \
		and (group_board_cards or group_board_orders)
	if group_decision_context.visible != show_group_context:
		group_decision_context.visible = show_group_context
		actor_column.add_theme_constant_override("separation", 2 if show_group_context else 14)
	# Let the real queue content determine its height beside all three threats.
	# The ordinary non-C02 panel keeps its existing 180 px minimum.
	prepared_queue.custom_minimum_size.y = 0.0 if show_group_context \
		and group_board_cards else 180.0
	var orders_separation := 2 if show_group_context and orders_open else 5
	if party_orders.get_theme_constant("separation") != orders_separation:
		party_orders.add_theme_constant_override("separation", orders_separation)
	var group_board_side_panel := group_board_draft or group_board_orders or group_board_cards
	# PreparedQueue's 320 px minimum must fit beside the 300 px board at 640.
	# The other side panels retain their existing equal-share layout.
	board_view.size_flags_horizontal = Control.SIZE_FILL if group_board_cards \
		else Control.SIZE_EXPAND_FILL
	board_view.custom_minimum_size.x = 300.0 if group_board_side_panel else 0.0
	board_view.visible = panel == "board" or group_board_side_panel
	actor_scroll.visible = panel != "board"
	draft_panel.visible = panel == "cards" and pending_draft and not paused
	prepared_queue.visible = panel == "cards" and phase == "action" and not paused
	party_orders.visible = orders_open
	board_view.set_combat_target_selection(_combat_board_target_pick_allowed(panel))
	_update_order_selection()
	compact_board.disabled = pending_draft
	compact_cards.disabled = pending_draft or paused
	compact_orders.disabled = pending_draft or paused
	var prepared: Array = actor_deck["prepared"]
	if show_group_context:
		_refresh_group_decision_context(hero, actor_deck, prepared)
	var slot_names: Array[String] = []
	for index in range(3):
		if index >= prepared.size():
			slot_names.append("—")
			continue
		var skill_id := String(actor_deck["skill_by_instance"].get(String(prepared[index]), ""))
		var card_name := String(state["skills"].get(skill_id, {}).get("display_name", skill_id))
		slot_names.append(card_name.left(8))
	compact_info.text = "理招：选 0–3 张" if pending_draft else "▶ %s" % " | ".join(slot_names)
	if group_cards_spatial_preview and not group_decision_context_preview \
			and String(state.get("objective", "")) == "defeat_or_escape" \
			and phase == "action" and String(state.get("terminal_result", "")).is_empty() \
			and not paused:
		var hero_progress: int = int(hero.get("escape_progress", 0))
		var ally_progress: int = int(state["actors"].get("companion", {}).get(
			"escape_progress", 0))
		if hero_progress > 0 or ally_progress > 0:
			compact_info.text = "撤离 主%d/90 · 伴%d/90" % [hero_progress, ally_progress]
	if qinghe_spar_art:
		compact_info.visible = pending_draft or saved_qinghe_result
		compact_info.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER \
			if saved_qinghe_result else HORIZONTAL_ALIGNMENT_LEFT
		_qinghe_slot_bar.visible = not pending_draft and not saved_qinghe_result
		compact_bar.custom_minimum_size = Vector2(0, 40) if saved_qinghe_result else Vector2.ZERO
		for button in [compact_play, compact_discard, compact_board, compact_cards,
				compact_orders, compact_help]:
			button.visible = not saved_qinghe_result
		_refresh_qinghe_compact_slots(prepared, actor_deck, hero)
		if saved_qinghe_result:
			compact_info.text = "交锋结束  ·  战果已入档"
	if causeway_hud:
		var causeway_terminal := _is_terminal_drained(state)
		compact_info.visible = pending_draft or causeway_terminal
		_causeway_slot_bar.visible = not pending_draft and not causeway_terminal
		_refresh_causeway_compact_slots(prepared, actor_deck, hero)
		_causeway_result_panel.visible = causeway_terminal
		if causeway_command_hierarchy_preview:
			for button in [compact_play, compact_discard, compact_board, compact_cards,
					compact_help]:
				button.visible = not causeway_terminal
			pause_button.visible = not causeway_terminal
		if causeway_terminal:
			var result_stats: Dictionary = hero["stats"]
			_causeway_result_title.text = _terminal_result_label()
			_causeway_result_detail.text = "交锋 %d 刻  ·  气血 %d/%d" % [
				int(state.get("combat_tick", 0)), int(result_stats["hp"]),
				int(result_stats["hp_max"])]
			compact_info.text = "石桥试炼 · 交锋已结束"
	compact_play.disabled = phase != "action" or paused or prepared.is_empty() \
		or not String(state.get("terminal_result", "")).is_empty()
	compact_discard.disabled = compact_play.disabled
	var foe_hp := -1
	if state["actors"].has(_target_id):
		foe_hp = int(state["actors"][_target_id]["stats"]["hp"])
	if qinghe_spar_art or causeway_hud:
		var hero_stats: Dictionary = hero["stats"]
		if _causeway_resource_row != null:
			_causeway_qi_caption.text = "气  %d / %d" % [
				int(hero_stats.get("qi", 0)), int(hero_stats.get("qi_max", 0))]
			_causeway_qi_bar.max_value = maxi(1, int(hero_stats.get("qi_max", 1)))
			_causeway_qi_bar.value = int(hero_stats.get("qi", 0))
			_causeway_poise_caption.text = "势  %d / %d" % [
				int(hero_stats.get("poise", 0)), int(hero_stats.get("poise_max", 0))]
			_causeway_poise_bar.max_value = maxi(1, int(hero_stats.get("poise_max", 1)))
			_causeway_poise_bar.value = int(hero_stats.get("poise", 0))
		var foe_hud_id := _target_id
		if not state["actors"].has(foe_hud_id):
			for actor_id_value in state["actors"].keys():
				if String(actor_id_value) != _hero_id:
					foe_hud_id = String(actor_id_value)
					break
		var foe_stats: Dictionary = state["actors"].get(foe_hud_id, {}).get("stats", {})
		hero_hud_name.text = _actor_display_name(_hero_id)
		hero_hp_bar.max_value = maxi(1, int(hero_stats.get("hp_max", 1)))
		hero_hp_bar.value = int(hero_stats.get("hp", 0))
		var hero_hp := int(hero_stats.get("hp", 0))
		var hero_hp_max := int(hero_stats.get("hp_max", 0))
		if _causeway_hero_hp_max != null:
			hero_hud_value.text = str(hero_hp)
			_causeway_hero_hp_max.text = "/%d" % hero_hp_max
			hero_hud_value.add_theme_color_override("font_color",
				Color("#ffa58b") if hero_hp * 4 <= hero_hp_max else Color("#eff6df"))
		else:
			hero_hud_value.text = "%d/%d" % [hero_hp, hero_hp_max]
		foe_hud_name.text = _actor_display_name(foe_hud_id) if not foe_hud_id.is_empty() else "对手"
		foe_hp_bar.max_value = maxi(1, int(foe_stats.get("hp_max", 1)))
		foe_hp_bar.value = int(foe_stats.get("hp", 0))
		var foe_hp_current := int(foe_stats.get("hp", 0))
		var foe_hp_max := int(foe_stats.get("hp_max", 0))
		if _causeway_foe_hp_max != null:
			foe_hud_value.text = str(foe_hp_current)
			_causeway_foe_hp_max.text = "/%d" % foe_hp_max
			foe_hud_value.add_theme_color_override("font_color",
				Color("#ffa58b") if foe_hp_current * 4 <= foe_hp_max else Color("#ffe0b0"))
		else:
			foe_hud_value.text = "%d/%d" % [foe_hp_current, foe_hp_max]
	if _checkpoint_failed:
		status_label.text = _checkpoint_failure_diagnostic
	elif paused:
		status_label.text = "已暂停 · 按继续恢复"
	elif not String(state["terminal_result"]).is_empty() and not _is_terminal_drained(state):
		status_label.text = "余招结算中 · 场内飞行招式尚未落定"
	elif not String(state["terminal_result"]).is_empty():
		if not _settlement_receipt.is_empty():
			status_label.text = "演武结束" if qinghe_spar_art \
				else "已结算 · %s" % _settlement_result_label()
		elif _pending_entry.is_empty():
			if causeway_hud:
				status_label.text = "石桥 · 已结束"
			else:
				status_label.text = "本局结果 · %s" % _terminal_result_label()
		else:
			status_label.text = "战局已定 · 按退出结算返回"
	elif pending_draft:
		status_label.text = "理招 · 选至多三式后确认" \
			if qinghe_spar_art or causeway_draft_style_preview else "PREPARE CARDS · CONFIRM"
	else:
		if qinghe_spar_art:
			var control_label := "手动" if String(hero.get("control_mode", "manual")) == "manual" \
				else "辅助" if String(hero.get("control_mode", "manual")) == "assist" else "托管"
			status_label.text = "%s · 真气 %d/%d · 架势 %d/%d" % [control_label,
				int(hero["stats"]["qi"]), int(hero["stats"]["qi_max"]),
				int(hero["stats"]["poise"]), int(hero["stats"]["poise_max"])]
		elif causeway_hud:
			status_label.text = "气 %d/%d · 势 %d/%d" % [
				int(hero["stats"]["qi"]), int(hero["stats"]["qi_max"]),
				int(hero["stats"]["poise"]), int(hero["stats"]["poise_max"])]
		else:
			status_label.text = "HP %d/%d · QI %d/%d · PO %d/%d · %s %d" % [
				int(hero["stats"]["hp"]), int(hero["stats"]["hp_max"]),
				int(hero["stats"]["qi"]), int(hero["stats"]["qi_max"]),
				int(hero["stats"]["poise"]), int(hero["stats"]["poise_max"]),
				_actor_display_name(_target_id) if not _target_id.is_empty() else "FOE", foe_hp]
		if hero.has("action_support_kind"):
			status_label.text += " · 护盾 %d" % int(hero.get("shield", 0))
	pause_button.text = "继续" if paused else "暂停"
	exit_button.text = "退出"
	if _causeway_resource_row != null:
		var show_gauges := _compact and phase == "action" and not paused \
			and not _checkpoint_failed and _last_diagnostic.is_empty() \
			and String(state.get("terminal_result", "")).is_empty()
		_causeway_resource_inset.visible = show_gauges
		status_label.visible = not show_gauges
		if not show_gauges and not _last_diagnostic.is_empty() \
				and phase == "action" and not paused:
			status_label.text = "COMMAND REJECTED · %s" % _last_diagnostic


func _refresh_group_decision_context(hero: Dictionary, actor_deck: Dictionary,
		prepared: Array) -> void:
	var next_name := "—"
	if not prepared.is_empty():
		var skill_id := String(actor_deck["skill_by_instance"].get(String(prepared[0]), ""))
		var skill: Dictionary = state["skills"].get(skill_id, {})
		next_name = "%s · %d 气" % [String(skill.get("display_name", skill_id)),
			int(skill.get("qi_cost", 0))]
	group_next_card.text = "NEXT 下一式  %s" % next_name
	group_threat.text = _group_context_threat_text()
	group_aim.text = "AIM 手动目标  %s" % (
		_actor_display_name(_target_id) if not _target_id.is_empty() else "—")
	var companion := _group_context_companion()
	var order_text := "未下达"
	if not companion.is_empty():
		var order_kind := String(companion.get("party_order_kind", ""))
		var target_id := String(companion.get("party_order_target_id", ""))
		match order_kind:
			"follow":
				order_text = "已令 · 跟随 %s" % _actor_display_name(target_id)
			"hold_cell":
				order_text = "已令 · 守格 %d,%d" % [int(companion["party_order_cell_x"]),
					int(companion["party_order_cell_y"])]
			"focus_target":
				order_text = "已令 · 集火 %s" % _actor_display_name(target_id)
			"protect_unit":
				order_text = "已令 · 保护 %s" % _actor_display_name(target_id)
			"withdraw":
				order_text = "已令 · 撤退 %d,%d" % [int(companion["party_order_cell_x"]),
					int(companion["party_order_cell_y"])]
	group_order.text = "ORDER 同伴令  %s" % order_text
	group_exit.text = "EXIT 撤离  主%s · 伴%s" % [
		_group_context_exit_status(hero), _group_context_exit_status(companion)]


func _group_context_threat_text() -> String:
	# Describe only committed action and projectile facts. Windup may be
	# interrupted; a released shot can still miss or strike terrain.
	var tick := int(state.get("combat_tick", 0))
	var actors: Dictionary = state.get("actors", {})
	var actor_ids: Array = actors.keys()
	actor_ids.sort()
	var windups: Array[Dictionary] = []
	for actor_id_value: Variant in actor_ids:
		var actor_id := String(actor_id_value)
		var actor: Dictionary = actors[actor_id]
		if String(actor.get("side", "")) != "enemy" \
				or bool(actor.get("is_downed", false)) \
				or String(actor.get("action_phase", "")) != "windup":
			continue
		var remaining := maxi(0, int(actor.get("action_start_tick", 0))
			+ int(actor.get("action_windup_ticks", 0)) - tick)
		windups.append({"actor_id": actor_id, "remaining": remaining})
	windups.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		if int(a["remaining"]) != int(b["remaining"]):
			return int(a["remaining"]) < int(b["remaining"])
		return String(a["actor_id"]) < String(b["actor_id"]))
	var parts: Array[String] = []
	var displayed_windups: Array[Dictionary] = []
	# Keep the locally aimed, already committed startup visible even when a
	# different enemy reaches release first. The second row is the soonest other.
	for candidate: Dictionary in windups:
		if String(candidate["actor_id"]) == _target_id:
			displayed_windups.append(candidate)
			break
	for candidate: Dictionary in windups:
		if displayed_windups.size() >= 2:
			break
		if not displayed_windups.has(candidate):
			displayed_windups.append(candidate)
	for index in range(displayed_windups.size()):
		var candidate: Dictionary = displayed_windups[index]
		var actor_id := String(candidate["actor_id"])
		var actor: Dictionary = actors[actor_id]
		var deck: Dictionary = actor.get("deck_state", {})
		var instance_id := String(actor.get("action_card_instance_id", ""))
		var skill_id := String(deck.get("skill_by_instance", {}).get(instance_id, ""))
		var skill: Dictionary = state.get("skills", {}).get(skill_id, {})
		var skill_name := String(skill.get("display_name", ""))
		var display_name := _actor_display_name(actor_id)
		if not skill_name.is_empty():
			display_name += "·" + skill_name
		var hidden_count := windups.size() - displayed_windups.size()
		parts.append("%s 起手  %s  %d刻%s" % [
			"WINDUP" if index == 0 else "OTHER", display_name,
			int(candidate["remaining"]),
			" +%d" % hidden_count if index == displayed_windups.size() - 1
				and hidden_count > 0 else ""])
	var projectile_count := 0
	var first_projectile_owner := ""
	for encoded_value: Variant in state.get("projectiles", []):
		if typeof(encoded_value) != TYPE_STRING:
			continue
		var fields: PackedStringArray = String(encoded_value).split("|", false)
		var height_record := Spatial.is_enabled(state.get("board", {})) \
			and not ProjectileRecord.decode(String(encoded_value), true,
				String(state.get("board", {}).get("lightness", {}).get("policy", "")) == "authored_link_v1").is_empty()
		if ((fields.size() < 13 or fields.size() > 19) and not height_record) or String(fields[2]) != "enemy":
			continue
		projectile_count += 1
		if first_projectile_owner.is_empty() or String(fields[1]) < first_projectile_owner:
			first_projectile_owner = String(fields[1])
	if projectile_count == 1:
		parts.append("FLIGHT  %s弹道在途" % _actor_display_name(first_projectile_owner))
	elif projectile_count > 1:
		parts.append("FLIGHT  敌方%d道弹道在途" % projectile_count)
	return "LIVE 敌情  未见起手或弹道" if parts.is_empty() else "\n".join(parts)


func _group_context_companion() -> Dictionary:
	var actor_ids: Array = state["actors"].keys()
	actor_ids.sort()
	for actor_id_value in actor_ids:
		var actor_id := String(actor_id_value)
		if actor_id == _hero_id:
			continue
		var actor: Dictionary = state["actors"][actor_id]
		if String(actor.get("side", "")) == "player":
			return actor
	return {}


func _group_context_exit_status(actor: Dictionary) -> String:
	if actor.is_empty():
		return "—"
	if bool(actor.get("is_downed", false)) or int(actor.get("stats", {}).get("hp", 0)) <= 0:
		return "倒地"
	if bool(actor.get("is_escaped", false)):
		return "已撤离"
	return "%d/90" % clampi(int(actor.get("escape_progress", 0)), 0, 90)


func _style_qinghe_hp_bar(bar: ProgressBar, fill_color: Color) -> void:
	var background := StyleBoxFlat.new()
	background.bg_color = Color("#242b29")
	background.border_color = Color("#9d947e")
	background.set_border_width_all(1)
	var fill := StyleBoxFlat.new()
	fill.bg_color = fill_color
	fill.border_color = fill_color.lightened(0.18)
	fill.set_border_width_all(1)
	bar.add_theme_stylebox_override("background", background)
	bar.add_theme_stylebox_override("fill", fill)


func _actor_display_name(actor_id: String) -> String:
	var label := String(actor_display_names.get(actor_id, "")).strip_edges()
	return label if not label.is_empty() else actor_id


func _terminal_result_label() -> String:
	match String(state.get("terminal_result", "")):
		"player_win":
			return "少侠胜出"
		"enemy_win", "defeat":
			return "少侠落败"
		"draw":
			return "平局"
		"timeout":
			return "时限已到"
		_:
			return String(state.get("terminal_result", ""))


func _settlement_result_label() -> String:
	match String(_settlement_receipt.get("result", "")):
		"win":
			return "少侠胜出"
		"lose":
			return "少侠落败"
		"draw":
			return "平局"
		"timeout":
			return "时限已到"
		_:
			return String(_settlement_receipt.get("result", ""))


func _actor_view_facts(actor_id: String, actor: Dictionary) -> Dictionary:
	return {"unit_id": actor_id, "display_name": _actor_display_name(actor_id),
		"side": String(actor["side"]),
		"cell": [int(actor["cell_x"]), int(actor["cell_y"])],
		"stats": actor["stats"].duplicate(true), "action_phase": String(actor["action_phase"]),
		"combat_tick": int(state["combat_tick"]),
		"root_until_tick": int(actor.get("root_until_tick", 0)),
		"is_downed": bool(actor["is_downed"]), "is_escaped": bool(actor.get("is_escaped", false)),
		"escape_progress": int(actor.get("escape_progress", 0)), "is_guarding": bool(actor["is_guarding"])}


func _on_pause_button() -> void:
	var frame := Engine.get_process_frames()
	if _last_pause_button_frame == frame:
		return
	_last_pause_button_frame = frame
	_toggle_pause()


func _toggle_pause() -> void:
	var had_manual_pause := pause_reasons.has("manual")
	if had_manual_pause and is_instance_valid(compact_party_order_sheet) \
			and compact_party_order_sheet.visible and not _checkpoint_failed \
			and not pause_reasons.has("help") and not pause_reasons.has("focus_lost"):
		if not compact_party_order_sheet.prepare_resume(): return
		var invalid_order := _compact_party_proposal_diagnostic()
		if not invalid_order.is_empty():
			_compact_order_proposal.clear()
			_compact_order_feedback = invalid_order
			compact_party_order_sheet.clear_proposal(invalid_order)
			return
	if is_instance_valid(pause_button):
		pause_button.release_focus()
	if _checkpoint_failed:
		if not _request_checkpoint():
			return
		_checkpoint_failed = false
		pause_reasons.erase("checkpoint_failed")
		# The visible RESUME action is recovery after a failed save. Clear the
		# manual pause that may have triggered that failure, but preserve pauses
		# owned by help or lost focus.
		if pause_reasons.has("help") or pause_reasons.has("focus_lost"):
			paused = not pause_reasons.is_empty()
			_refresh()
			return
		pause_reasons.erase("manual")
		paused = not pause_reasons.is_empty()
		_tick_clock.clear_debt()
		if not paused:
			_block_held_actions_until_release()
		_refresh()
		if _gamepad_input_active() and not paused:
			_block_held_actions_until_release()
		if not paused:
			_resume_compact_party_order()
		return
	# Help and lost focus own their pauses. A manual toggle must not resume the
	# combat clock behind either of them.
	if pause_reasons.has("help") or pause_reasons.has("focus_lost"):
		paused = not pause_reasons.is_empty()
		_refresh()
		return
	if pause_reasons.has("manual"):
		pause_reasons.erase("manual")
	else:
		pause_reasons["manual"] = true
	paused = not pause_reasons.is_empty()
	_tick_clock.clear_debt()
	if paused:
		_block_held_actions_until_release()
	_refresh()
	if _gamepad_input_active():
		_block_held_actions_until_release()
		if paused and pause_button.visible:
			pause_button.call_deferred("grab_focus")
	if paused and not _pending_entry.is_empty():
		_request_checkpoint()
	if not had_manual_pause and pause_reasons.has("manual") and _compact_party_orders_available():
		open_compact_party_orders()
	elif had_manual_pause and not paused:
		_resume_compact_party_order()


func _set_pause_reason(reason: String, active: bool) -> void:
	if active:
		pause_reasons[reason] = true
	else:
		pause_reasons.erase(reason)
	var was_paused: bool = paused
	paused = not pause_reasons.is_empty()
	if paused != was_paused:
		_tick_clock.clear_debt()
		if paused:
			_block_held_actions_until_release()
		_refresh()
		if _gamepad_input_active() and not paused:
			_block_held_actions_until_release()
		if paused and not _pending_entry.is_empty():
			_request_checkpoint()


func _request_checkpoint() -> bool:
	if _pending_entry.is_empty():
		return true
	if not _checkpoint_sink.is_valid():
		return _refuse_checkpoint("CHECKPOINT ROUTE FAILED — battle paused")
	var segment_base: Variant = _checkpoint_segment_transcript.get("initial_state", null)
	if typeof(segment_base) != TYPE_DICTIONARY:
		return _refuse_checkpoint("CHECKPOINT REPLAY MISSING — battle paused")
	var base_capture: Dictionary = SnapshotCodec.capture_checkpoint(segment_base)
	if not bool(base_capture.get("ok", false)):
		return _refuse_checkpoint("CHECKPOINT REPLAY BASE INVALID — battle paused")
	var base_payload := SnapshotCodec.encode_checkpoint(base_capture["checkpoint"])
	var replay_check: Dictionary = ReplaySegmentVerifier.verify(base_payload,
		_content_bundle, _checkpoint_segment_transcript)
	if not bool(replay_check.get("ok", false)) \
			or String(replay_check.get("final_state_hash", "")) != StateHash.of(state):
		var mismatch_reason := String(replay_check.get("diagnostic", ""))
		if mismatch_reason.is_empty():
			mismatch_reason = "current state differs from the RT reducer"
		return _refuse_checkpoint("CHECKPOINT REPLAY INVALID — battle paused: %s" % String(
			mismatch_reason))
	var next_segment: Dictionary = SnapshotCodec.begin(state)
	if not bool(next_segment.get("ok", false)):
		return _refuse_checkpoint("CHECKPOINT REPLAY RESET FAILED — battle paused")
	var serialized := export_checkpoint()
	var submitted_segment := _checkpoint_segment_transcript.duplicate(true)
	if serialized.is_empty() or not bool(_checkpoint_sink.call(serialized, submitted_segment)):
		return _refuse_checkpoint("CHECKPOINT SAVE FAILED — battle paused; retry with RESUME")
	_checkpoint_segment_transcript = next_segment["transcript"]
	_checkpoint_failed = false
	_checkpoint_failure_diagnostic = ""
	pause_reasons.erase("checkpoint_failed")
	paused = not pause_reasons.is_empty()
	_refresh()
	return true


func _refuse_checkpoint(diagnostic: String) -> bool:
	_checkpoint_failed = true
	_checkpoint_failure_diagnostic = diagnostic
	pause_reasons["checkpoint_failed"] = true
	paused = true
	_tick_clock.clear_debt()
	_refresh()
	return false


func _request_exit() -> void:
	if not state.is_empty() and not String(state.get("terminal_result", "")).is_empty() \
			and not _is_terminal_drained(state):
		return
	if _pending_entry.is_empty():
		if not standalone_exit_scene_path.is_empty():
			var scene_error := get_tree().change_scene_to_file(standalone_exit_scene_path)
			if scene_error != OK:
				push_error("RT-08 standalone exit scene could not load: %s" % standalone_exit_scene_path)
			return
		get_tree().quit()
		return
	if _request_checkpoint():
		exit_requested.emit()


func _action_pressed(action_name: String) -> bool:
	if _input_blocked_until_release.has(action_name):
		if not _action_is_held(action_name):
			_input_blocked_until_release.erase(action_name)
		return false
	return Input.is_action_pressed(action_name)


func _action_just_pressed(action_name: String) -> bool:
	if _input_blocked_until_release.has(action_name):
		if not _action_is_held(action_name):
			_input_blocked_until_release.erase(action_name)
		return false
	return Input.is_action_just_pressed(action_name)


func _block_held_actions_until_release() -> void:
	for action_name in ACTIONS:
		if _action_is_held(action_name):
			_input_blocked_until_release[action_name] = true


func _release_unheld_action_blocks() -> void:
	for action_name in _input_blocked_until_release.keys():
		if not _action_is_held(String(action_name)):
			_input_blocked_until_release.erase(action_name)


func _action_is_held(action_name: String) -> bool:
	if Input.is_action_pressed(action_name):
		return true
	# A new scene can register its InputMap entries after a physical key went
	# down. Read device state too, so a held title-screen accept or movement
	# control cannot become a battle command when this scene registers actions.
	var connected_pads: Array[int] = []
	if _gamepad_input_active():
		connected_pads = Input.get_connected_joypads()
	for binding in InputMap.action_get_events(action_name):
		if binding is InputEventKey \
				and Input.is_physical_key_pressed((binding as InputEventKey).physical_keycode):
			return true
		if binding is InputEventJoypadButton:
			var button := binding as InputEventJoypadButton
			for device in connected_pads:
				if button.device < 0 or button.device == device:
					if Input.is_joy_button_pressed(device, button.button_index):
						return true
		elif binding is InputEventJoypadMotion:
			var motion := binding as InputEventJoypadMotion
			var deadzone := InputMap.action_get_deadzone(action_name)
			for device in connected_pads:
				if motion.device >= 0 and motion.device != device:
					continue
				var value := Input.get_joy_axis(device, motion.axis)
				if (motion.axis_value > 0.0 and value >= deadzone) \
						or (motion.axis_value < 0.0 and value <= -deadzone):
					return true
	return false


func _gameplay_ui_has_focus() -> bool:
	var focus: Control = get_viewport().gui_get_focus_owner()
	if _gamepad_input_active():
		return focus != null and is_ancestor_of(focus)
	return focus != null and (draft_panel.is_ancestor_of(focus) or prepared_queue.is_ancestor_of(focus)
		or party_orders.is_ancestor_of(focus) or pause_button == focus)


func _causeway_action_ui_has_focus() -> bool:
	if state.is_empty() or paused or String(state.get("phase", "")) != "action" \
			or not String(state.get("terminal_result", "")).is_empty():
		return false
	var focus: Control = get_viewport().gui_get_focus_owner()
	return focus != null and is_ancestor_of(focus)


func _toggle_causeway_ui_focus() -> void:
	if state.is_empty() or paused or String(state.get("phase", "")) != "action" \
			or not String(state.get("terminal_result", "")).is_empty() \
			or help_overlay.visible:
		return
	var focus: Control = get_viewport().gui_get_focus_owner()
	if focus != null and is_ancestor_of(focus):
		focus.release_focus()
	elif compact_board.visible and not compact_board.disabled:
		compact_board.grab_focus()


func _setup_input_actions() -> void:
	_register_key("rt08_up", KEY_W)
	_register_key("rt08_up", KEY_UP)
	_register_key("rt08_down", KEY_S)
	_register_key("rt08_down", KEY_DOWN)
	_register_key("rt08_left", KEY_A)
	_register_key("rt08_left", KEY_LEFT)
	_register_key("rt08_right", KEY_D)
	_register_key("rt08_right", KEY_RIGHT)
	_register_key("rt08_attack", KEY_J)
	_register_key("rt08_guard", KEY_K)
	_register_key("rt08_play", KEY_L)
	_register_key("rt08_discard", KEY_U)
	_register_key("rt08_target_prev", KEY_Q)
	_register_key("rt08_target_next", KEY_E)
	_register_key("rt08_pause", KEY_SPACE)
	_register_key("rt09_mode", KEY_M)
	_register_key("rt13_burst", KEY_B)


func _register_key(action_name: String, keycode: Key) -> void:
	if not InputMap.has_action(action_name):
		InputMap.add_action(action_name)
		_owns_actions.append(action_name)
	var event := InputEventKey.new()
	event.physical_keycode = keycode
	InputMap.action_add_event(action_name, event)


func _gamepad_input_active() -> bool:
	return causeway_gamepad_input_preview or gamepad_input_enabled


## A host may keep its old screen alive until this session restores. Reclaim
## only missing bindings after that screen exits; preserve borrowed bindings.
func refresh_gamepad_bindings() -> void:
	if is_inside_tree() and _gamepad_input_active():
		_setup_gamepad_actions()


func _setup_gamepad_actions() -> void:
	# D-pad steps and stick threshold crossings share the existing grid commands.
	_register_controller_button("ui_accept", JOY_BUTTON_A)
	_register_controller_button("ui_cancel", JOY_BUTTON_B)
	_register_controller_button("rt08_up", JOY_BUTTON_DPAD_UP)
	_register_controller_button("rt08_down", JOY_BUTTON_DPAD_DOWN)
	_register_controller_button("rt08_left", JOY_BUTTON_DPAD_LEFT)
	_register_controller_button("rt08_right", JOY_BUTTON_DPAD_RIGHT)
	_register_controller_axis("rt08_up", JOY_AXIS_LEFT_Y, -1.0)
	_register_controller_axis("rt08_down", JOY_AXIS_LEFT_Y, 1.0)
	_register_controller_axis("rt08_left", JOY_AXIS_LEFT_X, -1.0)
	_register_controller_axis("rt08_right", JOY_AXIS_LEFT_X, 1.0)
	_register_controller_button("rt08_attack", JOY_BUTTON_A)
	_register_controller_axis("rt08_guard", JOY_AXIS_TRIGGER_LEFT, 1.0)
	_register_controller_button("rt08_play", JOY_BUTTON_X)
	_register_controller_button("rt08_discard", JOY_BUTTON_Y)
	_register_controller_button("rt08_target_prev", JOY_BUTTON_LEFT_SHOULDER)
	_register_controller_button("rt08_target_next", JOY_BUTTON_RIGHT_SHOULDER)
	_register_controller_axis("rt13_burst", JOY_AXIS_TRIGGER_RIGHT, 1.0)
	_register_controller_button("rt09_mode", JOY_BUTTON_RIGHT_STICK)
	_register_controller_button("rt08_pause", JOY_BUTTON_START)
	_register_controller_button(CAUSEWAY_UI_FOCUS_ACTION, JOY_BUTTON_BACK)


func _register_controller_button(action_name: String, button_index: int) -> void:
	_ensure_controller_action(action_name)
	var event := InputEventJoypadButton.new()
	event.device = -1
	event.button_index = button_index as JoyButton
	_add_owned_controller_event(action_name, event)


func _register_controller_axis(action_name: String, axis_index: int,
		axis_value: float) -> void:
	_ensure_controller_action(action_name)
	if not _owns_actions.has(action_name) and not _controller_deadzone_before.has(action_name):
		_controller_deadzone_before[action_name] = InputMap.action_get_deadzone(action_name)
	InputMap.action_set_deadzone(action_name, 0.55)
	var event := InputEventJoypadMotion.new()
	event.device = -1
	event.axis = axis_index as JoyAxis
	event.axis_value = axis_value
	_add_owned_controller_event(action_name, event)


func _ensure_controller_action(action_name: String) -> void:
	if not InputMap.has_action(action_name):
		InputMap.add_action(action_name)
		_owns_actions.append(action_name)


func _add_owned_controller_event(action_name: String, event: InputEvent) -> void:
	if InputMap.action_has_event(action_name, event):
		return
	InputMap.action_add_event(action_name, event)
	_owned_controller_events.append({"action": action_name, "event": event})
