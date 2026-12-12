class_name RtBoardCanvas
extends Control
## Canvas owned by RtBoardView. Optional board picking proposes an order only.

const UI = preload("res://assets/themes/jianghu_ui.gd")

signal order_cell_clicked(cell: Vector2i)
signal order_actor_clicked(actor_id: String)
signal combat_target_actor_clicked(actor_id: String)

var board_width: int = 0
var board_height: int = 0
var terrain_rows: Array[String] = []
var path_cost_facts: Array[Dictionary] = []
var actor_facts: Array[Dictionary] = []
var projectile_facts: Array[Dictionary] = []
var impact_facts: Array[Dictionary] = []
var selected_target_id := ""
var scenario_objective := ""
var compact := false
var qinghe_c01_environment_art := false
var d01_mass_grave_wide_art_preview := false
var d01_mass_grave_surround_art_preview := false
var group_enemy_windup_lanes := false
var group_readout_active := false
var compact_group_art := false
var group_readout_suspended := false
var group_compact_order_text := ""
var group_target_text := ""
var group_companion_text := ""
var group_next_card_text := ""
var order_cell_selection_enabled := false
var order_cell_preview := Vector2i(-1, -1)
var order_actor_selection_enabled := false
var order_actor_preview_id := ""
var combat_target_selection_enabled := false
var causeway_art_preview := false
var qinghe_spar_art := false
var causeway_bolt_action_preview := false
var causeway_bolt_recovery_preview := false
var causeway_walk_cycle_preview := false
var causeway_floor_variation_preview := false
var causeway_floor_polish_preview := false
var causeway_quiet_floor_preview := false
var causeway_calm_floor_preview := false
var causeway_calm_floor_v2_preview := false
var causeway_target_brackets_preview := false
var causeway_rear_active_arc_preview := false
var causeway_compact_windup_preview := false
var causeway_grounded_recovery_preview := false
var causeway_enemy_windup_cells_preview := false
var causeway_downed_guard_pose_preview := false
var causeway_release_name_preview := false
var causeway_guard_west_thrust_preview := false
var causeway_showcase_hero_motion_preview := false
var causeway_windup_direction_preview := false
var causeway_melee_contact_preview := false
var causeway_contact_reaction_preview := false
var causeway_defense_result_preview := false
var causeway_river_gutter_preview := false
var causeway_full_board_preview := false
var combat_tick := 0

const CELL_GAP := 8.0
const BOARD_INSET := Vector2(28.0, 28.0)
const CAUSEWAY_CONTACT_REACTION_FRAMES := 6
const QINGHE_HERO = preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_chen_yu.png")
const GROUP_COMPANION = preload("res://labs/skeleton_lab/assets/sprites/bailian_veteran.png")
const GROUP_BLADE = preload("res://labs/skeleton_lab/assets/sprites/escort_looter.png")
const GROUP_ARCHER = preload("res://labs/skeleton_lab/assets/sprites/bailian_crossbow.png")
const GROUP_NETTER = preload("res://labs/skeleton_lab/assets/sprites/bailian_netter.png")
const QINGHE_RIVAL = preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_rival.png")
const QINGHE_HERO_PALM = preload("res://labs/combat_rt_lab/assets/qinghe_action/chen_yu_palm_4dir.png")
const QINGHE_RIVAL_PUNCH = preload("res://labs/combat_rt_lab/assets/qinghe_action/rival_punch_4dir.png")
const QINGHE_HERO_HEAVY_PALM = preload("res://labs/combat_rt_lab/assets/qinghe_action/chen_yu_heavy_palm_4dir.png")
const QINGHE_HERO_JING_HONG_PALM = preload("res://labs/combat_rt_lab/assets/qinghe_action/chen_yu_jing_hong_palm_4dir.png")
const QINGHE_RIVAL_HEAVY_KICK = preload("res://labs/combat_rt_lab/assets/qinghe_action/rival_heavy_kick_4dir.png")
const QINGHE_HERO_RECOIL = preload("res://labs/combat_rt_lab/assets/qinghe_action/chen_yu_hit_4dir.png")
const QINGHE_RIVAL_RECOIL = preload("res://labs/combat_rt_lab/assets/qinghe_action/rival_hit_4dir.png")
const QINGHE_HERO_ATTACK = preload("res://labs/skeleton_lab/assets/sprites/chen_yu_attack.png")
const QINGHE_HERO_DOWN = preload("res://labs/skeleton_lab/assets/sprites/chen_yu_down.png")
const QINGHE_RIVAL_BATTLE = preload("res://labs/skeleton_lab/assets/qinghe_town/rival_sheet.png")
const QINGHE_JINGANG_IDLE = preload("res://labs/skeleton_lab/assets/sprites/jingang_zunzhe.png")
const QINGHE_JINGANG_ATTACK = preload("res://labs/skeleton_lab/assets/sprites/jingang_zunzhe_attack.png")
const QINGHE_JINGANG_HIT = preload("res://labs/skeleton_lab/assets/sprites/jingang_zunzhe_hit.png")
const QINGHE_JINGANG_DOWN = preload("res://labs/skeleton_lab/assets/sprites/jingang_zunzhe_down.png")
const D01_GRAVE_ROBBER_IDLE = preload("res://labs/skeleton_lab/assets/sprites/grave_robber.png")
const D01_GRAVE_ROBBER_ATTACK = preload("res://labs/skeleton_lab/assets/sprites/grave_robber_attack.png")
const D01_GRAVE_ROBBER_DOWN = preload("res://labs/skeleton_lab/assets/sprites/grave_robber_down.png")
const QINGHE_YARD_BACKDROP = preload("res://labs/skeleton_lab/assets/backdrops/qinghe_yard.png")
const D01_MASS_GRAVE_WORLD = preload("res://labs/skeleton_lab/assets/encounter_tiles/mass_grave_wilderness_688x384.png")
const QINGHE_WALK_HOLD_TICKS := 4
const QINGHE_RECOIL_FRAMES := [2, 3, 4, 3, 2, 1, 0, 0]
const QINGHE_RECOIL_EAST_RIVAL_FRAMES := [2, 3, 3, 2, 1, 0, 0, 0]
const CAUSEWAY_FLOOR = preload("res://labs/combat_rt_lab/assets/rt18_causeway/stone_floor_56.png")
const CAUSEWAY_FLOOR_D = preload("res://labs/combat_rt_lab/assets/rt18_causeway/stone_floor_d_56.png")
const CAUSEWAY_FLOOR_E = preload("res://labs/combat_rt_lab/assets/rt18_causeway/stone_floor_e_56.png")
const CAUSEWAY_FLOOR_A2 = preload("res://labs/combat_rt_lab/assets/rt18_causeway/floor_variation/stone_floor_a2_56.png")
const CAUSEWAY_FLOOR_D2 = preload("res://labs/combat_rt_lab/assets/rt18_causeway/floor_variation/stone_floor_d2_56.png")
const CAUSEWAY_FLOOR_E2 = preload("res://labs/combat_rt_lab/assets/rt18_causeway/floor_variation/stone_floor_e2_56.png")
const CAUSEWAY_FLOOR_A3 = preload("res://labs/combat_rt_lab/assets/rt18_causeway/floor_polish_preview/floor_polish_a3_56.png")
const CAUSEWAY_FLOOR_D3 = preload("res://labs/combat_rt_lab/assets/rt18_causeway/floor_polish_preview/floor_polish_d3_56.png")
const CAUSEWAY_FLOOR_E3 = preload("res://labs/combat_rt_lab/assets/rt18_causeway/floor_polish_preview/floor_polish_e3_56.png")
const CAUSEWAY_RIVER_WEST = preload("res://labs/combat_rt_lab/assets/rt18_causeway/river_gutter_preview/west_gutter_68x280.png")
const CAUSEWAY_RIVER_EAST = preload("res://labs/combat_rt_lab/assets/rt18_causeway/river_gutter_preview/east_gutter_68x280.png")
const CAUSEWAY_WALL_SINGLE = preload("res://labs/combat_rt_lab/assets/rt18_causeway/wall_single_56.png")
const CAUSEWAY_WALL_LEFT = preload("res://labs/combat_rt_lab/assets/rt18_causeway/wall_left_end_56.png")
const CAUSEWAY_WALL_RIGHT = preload("res://labs/combat_rt_lab/assets/rt18_causeway/wall_right_end_56.png")
const CAUSEWAY_CALM_FLOOR_DIR := "res://labs/combat_rt_lab/assets/rt18_causeway/calm_floor_preview/tiles/"
const CAUSEWAY_CALM_WALL_SINGLE = preload("res://labs/combat_rt_lab/assets/rt18_causeway/calm_floor_preview/calm_wall_single_cutout_56.png")
const CAUSEWAY_CALM_WALL_LEFT = preload("res://labs/combat_rt_lab/assets/rt18_causeway/calm_floor_preview/calm_wall_left_cutout_56.png")
const CAUSEWAY_CALM_WALL_RIGHT = preload("res://labs/combat_rt_lab/assets/rt18_causeway/calm_floor_preview/calm_wall_right_cutout_56.png")
const CAUSEWAY_CALM_V2_FLOOR_DIR := "res://labs/combat_rt_lab/assets/rt18_causeway/calm_floor_v2_preview/tiles/"
const CAUSEWAY_CALM_V2_WALL_SINGLE = preload("res://labs/combat_rt_lab/assets/rt18_causeway/calm_floor_v2_preview/v2_wall_single_transition_56.png")
const CAUSEWAY_CALM_V2_WALL_LEFT = preload("res://labs/combat_rt_lab/assets/rt18_causeway/calm_floor_v2_preview/v2_wall_left_transition_56.png")
const CAUSEWAY_CALM_V2_WALL_RIGHT = preload("res://labs/combat_rt_lab/assets/rt18_causeway/calm_floor_v2_preview/v2_wall_right_transition_56.png")
const QINGHE_C01_ARENA_V2 = preload("res://labs/combat_rt_lab/assets/c01_qinghe/causeway_arena_v2.png")
var _causeway_calm_tiles: Dictionary = {}
var _causeway_calm_v2_tiles: Dictionary = {}
const CAUSEWAY_HERO = preload("res://labs/combat_rt_lab/assets/rt18_causeway/hero_east_v2_48.png")
const CAUSEWAY_GUARD = preload("res://labs/combat_rt_lab/assets/rt18_causeway/guard_west_v2_48.png")
const CAUSEWAY_GUARD_DOWNED = preload("res://labs/combat_rt_lab/assets/rt18_causeway/downed_guard_preview/downed_guard_authored_48.png")
const CAUSEWAY_HERO_DIRECTIONS = [
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/hero_directions/south.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/hero_directions/south-east.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/hero_directions/east.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/hero_directions/north-east.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/hero_directions/north.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/hero_directions/north-west.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/hero_directions/west.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/hero_directions/south-west.png"),
]
const CAUSEWAY_GUARD_DIRECTIONS = [
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/guard_directions/south.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/guard_directions/south-east.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/guard_directions/east.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/guard_directions/north-east.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/guard_directions/north.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/guard_directions/north-west.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/guard_directions/west.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/guard_directions/south-west.png"),
]
const CAUSEWAY_GUARD_WEST_THRUST = [
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/guard_west_thrust_v3/frame_00.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/guard_west_thrust_v3/frame_01.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/guard_west_thrust_v3/frame_02.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/guard_west_thrust_v3/frame_03.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/guard_west_thrust_v3/frame_04.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/guard_west_thrust_v3/frame_05.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/guard_west_thrust_v3/frame_06.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/guard_west_thrust_v3/frame_07.png"),
]
const CAUSEWAY_HERO_PIERCING_BOLT_EAST = [
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_piercing_bolt_east_v5/f01.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_piercing_bolt_east_v5/f02.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_piercing_bolt_east_v5/f03.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_piercing_bolt_east_v5/f04.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_piercing_bolt_east_v5/f05.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_piercing_bolt_east_v5/f06.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_piercing_bolt_east_v5/f07.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_piercing_bolt_east_v5/f08.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_piercing_bolt_east_v5/f09.png"),
]
const CAUSEWAY_HERO_SWEEPING_CUT_EAST = [
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_sweeping_cut_east_v4/frame_00.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_sweeping_cut_east_v4/frame_01.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_sweeping_cut_east_v4/frame_02.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_sweeping_cut_east_v4/frame_03.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_sweeping_cut_east_v4/frame_04.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_sweeping_cut_east_v4/frame_05.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_sweeping_cut_east_v4/frame_06.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_sweeping_cut_east_v4/frame_07.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_sweeping_cut_east_v4/frame_08.png"),
]
const CAUSEWAY_HERO_BOLT_EAST = [
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_launch_east/frame_0.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_launch_east/frame_1.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_launch_east/frame_2.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_launch_east/frame_3.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_launch_east/frame_4.png"),
]
const CAUSEWAY_HERO_BOLT_ANCHOR_X := [0.0, 4.0, 6.0, 6.0, 5.0]
const CAUSEWAY_HERO_BOLT_RECOVERY_START = [
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_full_recovery_east/frame_0.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_full_recovery_east/frame_1.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_full_recovery_east/frame_2.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_full_recovery_east/frame_3.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_full_recovery_east/frame_4.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_full_recovery_east/frame_5.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_full_recovery_east/frame_6.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_full_recovery_east/frame_7.png"),
]
const CAUSEWAY_HERO_BOLT_RECOVERY_END = [
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_recovery_bridge_east/frame_0.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_recovery_bridge_east/frame_1.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_recovery_bridge_east/frame_2.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_recovery_bridge_east/frame_3.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_recovery_bridge_east/frame_4.png"),
]
const CAUSEWAY_HERO_BOLT_WEST_START = [
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_west_launch_v2/frame_0.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_west_launch_v2/frame_1.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_west_launch_v2/frame_2.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_west_launch_v2/frame_3.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_west_launch_v2/frame_4.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_west_launch_v2/frame_5.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_west_launch_v2/frame_6.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_west_launch_v2/frame_7.png"),
]
const CAUSEWAY_HERO_BOLT_WEST_END = [
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_west_recovery_bridge_v2/frame_0.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_west_recovery_bridge_v2/frame_1.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_west_recovery_bridge_v2/frame_2.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_west_recovery_bridge_v2/frame_3.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_west_recovery_bridge_v2/frame_4.png"),
]
const CAUSEWAY_HERO_BOLT_NORTH = [
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_north_clean/frame_0.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_north_clean/frame_1.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_north_clean/frame_2.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_north_clean/frame_3.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_north_clean/frame_4.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_north_clean/frame_5.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_north_clean/frame_6.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_north_clean/frame_7.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_north_clean/frame_8.png"),
]
const CAUSEWAY_HERO_BOLT_SOUTH = [
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_south_clean/frame_0.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_south_clean/frame_1.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_south_clean/frame_2.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_south_clean/frame_3.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_south_clean/frame_4.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_south_clean/frame_5.png"),
	preload("res://labs/combat_rt_lab/assets/rt18_causeway/action_source/hero_bolt_south_clean/frame_6.png"),
]
const CAUSEWAY_BOLT_RELEASE_HOLD_TICKS := 8
const CAUSEWAY_WALK_DIRECTIONS := ["south", "south-east", "east", "north-east",
	"north", "north-west", "west", "south-west"]
const CAUSEWAY_WALK_HOLD_TICKS := 3
var _causeway_walk_cache: Dictionary = {}
var _walk_cycle_by_actor: Dictionary = {}
const CAUSEWAY_CONTACT = preload("res://labs/combat_rt_lab/assets/rt18_causeway/wall_contact_48.png")
const CAUSEWAY_BOLT_EAST = preload("res://labs/combat_rt_lab/assets/rt18_causeway/bolt_east_24.png")
const CAUSEWAY_FLOOR_LAYOUT := [
	"021212010",
	"020211212",
	"120020121",
	"102012201",
	"122002110",
]


func present_board(scenario_facts: Dictionary) -> void:
	combat_tick = 0
	_walk_cycle_by_actor.clear()
	scenario_objective = String(scenario_facts.get("objective", ""))
	board_width = int(scenario_facts.get("width", 0))
	board_height = int(scenario_facts.get("height", 0))
	terrain_rows.clear()
	for row in scenario_facts.get("terrain", []):
		terrain_rows.append(String(row))
	_set_path_cost_facts(scenario_facts.get("tile_metadata", {}))
	actor_facts.clear()
	projectile_facts.clear()
	impact_facts.clear()
	selected_target_id = ""
	for actor in scenario_facts.get("units", []):
		actor_facts.append(actor.duplicate(true))
	queue_redraw()


func present_battle(width: int, height: int, terrain: Array, actors: Array[Dictionary],
		selected_id: String = "", projectiles: Array[Dictionary] = [],
		wall_impacts: Array[Dictionary] = [], tick: int = 0, objective: String = "",
		tile_metadata: Dictionary = {}) -> void:
	if tick < combat_tick:
		_walk_cycle_by_actor.clear()
	combat_tick = tick
	scenario_objective = objective
	board_width = width
	board_height = height
	terrain_rows.clear()
	for row in terrain:
		terrain_rows.append(String(row))
	_set_path_cost_facts(tile_metadata)
	actor_facts = actors.duplicate(true)
	if causeway_walk_cycle_preview:
		for actor in actor_facts:
			_update_causeway_walk_cycle(actor)
	projectile_facts = projectiles.duplicate(true)
	impact_facts = wall_impacts.duplicate(true)
	selected_target_id = selected_id
	queue_redraw()


func _set_path_cost_facts(metadata: Variant) -> void:
	path_cost_facts.clear()
	if typeof(metadata) != TYPE_DICTIONARY:
		return
	var entries: Variant = (metadata as Dictionary).get("traversal_costs", [])
	if typeof(entries) != TYPE_ARRAY:
		return
	for entry_value: Variant in entries:
		if typeof(entry_value) != TYPE_DICTIONARY:
			continue
		var entry: Dictionary = entry_value
		var cell: Variant = entry.get("cell", null)
		var cost: Variant = entry.get("cost", null)
		if typeof(cell) != TYPE_ARRAY or (cell as Array).size() != 2 \
				or typeof((cell as Array)[0]) != TYPE_INT \
				or typeof((cell as Array)[1]) != TYPE_INT or typeof(cost) != TYPE_INT:
			continue
		var x := int((cell as Array)[0])
		var y := int((cell as Array)[1])
		if x < 0 or x >= board_width or y < 0 or y >= board_height \
				or y >= terrain_rows.size() or x >= terrain_rows[y].length() \
				or terrain_rows[y].substr(x, 1) == "#" or int(cost) <= 1:
			continue
		path_cost_facts.append({"cell": [x, y], "cost": int(cost)})


func _process(_delta: float) -> void:
	if not causeway_contact_reaction_preview:
		return
	var frame := Engine.get_process_frames()
	for impact in impact_facts:
		if String(impact.get("kind", "")) != "melee_contact":
			continue
		var start := int(impact.get("reaction_frame", -1))
		if start >= 0 and frame - start <= CAUSEWAY_CONTACT_REACTION_FRAMES:
			queue_redraw()
			return

func _causeway_calm_tile(x: int, y: int) -> Texture2D:
	var key := y * 9 + x
	if not _causeway_calm_tiles.has(key):
		var path := CAUSEWAY_CALM_FLOOR_DIR + "calm_x%d_y%d_56.png" % [x, y]
		var texture := load(path) as Texture2D
		assert(texture != null, "Missing native calm-floor source: " + path)
		_causeway_calm_tiles[key] = texture
	return _causeway_calm_tiles[key] as Texture2D


func _causeway_calm_v2_tile(x: int, y: int) -> Texture2D:
	var key := y * 9 + x
	if not _causeway_calm_v2_tiles.has(key):
		var path := CAUSEWAY_CALM_V2_FLOOR_DIR + "v2_x%d_y%d_56.png" % [x, y]
		var texture := load(path) as Texture2D
		assert(texture != null, "Missing native calm-floor v2 source: " + path)
		_causeway_calm_v2_tiles[key] = texture
	return _causeway_calm_v2_tiles[key] as Texture2D


func _draw() -> void:
	if board_width <= 0 or board_height <= 0 or terrain_rows.size() != board_height:
		return
	var use_qinghe_c01_environment := qinghe_c01_environment_art \
		and _qinghe_c01_art_matches_board()
	var use_d01_mass_grave_wide := d01_mass_grave_wide_art_preview \
		and board_width == 12 and board_height == 8
	var use_d01_mass_grave_core := d01_mass_grave_surround_art_preview \
		and board_width == 3 and board_height == 6
	var use_d01_mass_grave_art := use_d01_mass_grave_wide or use_d01_mass_grave_core
	if _qinghe_yard_stage_supported():
		_draw_qinghe_yard_stage()
		return
	var full_causeway_board := compact and causeway_art_preview and causeway_full_board_preview \
		and board_width == 9 and board_height == 5 and size.x >= 640.0 and size.y >= 280.0
	var inset: Vector2 = BOARD_INSET
	var gap: float = CELL_GAP
	if compact:
		inset = Vector2(4.0, 4.0)
		gap = 1.0 if causeway_art_preview else 2.0 if qinghe_spar_art else 3.0
	if full_causeway_board:
		inset = Vector2.ZERO
		gap = 0.0
	var available: Vector2 = size - inset * 2.0
	var tile_width: float = (available.x - gap * (board_width - 1)) / board_width
	var tile_height: float = (available.y - gap * (board_height - 1)) / board_height
	var tile: float = 56.0 if full_causeway_board else floor(minf(tile_width, tile_height))
	if use_qinghe_c01_environment:
		gap = 0.0
		tile = floorf(minf(size.x / float(board_width + 2), size.y / float(board_height + 2)))
	if tile < 8.0:
		return
	var grid_size: Vector2 = Vector2(board_width, board_height) * tile + Vector2(board_width - 1, board_height - 1) * gap
	var origin: Vector2 = (size - grid_size) * 0.5
	if use_d01_mass_grave_art:
		# The existing world master fills only the nonplayable margins; opaque
		# authored cells below keep its pictured objects out of collision logic.
		draw_texture_rect(D01_MASS_GRAVE_WORLD, Rect2(Vector2.ZERO, size), false,
			Color("#a3a79c"))
		draw_rect(Rect2(Vector2.ZERO, size), Color("#101b17a8"), true)
	if full_causeway_board:
		origin = Vector2(floorf(origin.x), floorf(origin.y))
	if use_qinghe_c01_environment:
		origin = Vector2(floorf(origin.x), floorf(origin.y))
		draw_texture_rect(QINGHE_C01_ARENA_V2,
			Rect2(origin - Vector2.ONE * tile, Vector2(board_width + 2, board_height + 2) * tile), false)
		_draw_qinghe_c01_grid(origin, grid_size, tile)
	if causeway_art_preview and causeway_river_gutter_preview:
		_draw_causeway_river_gutters(origin, grid_size)
	for y in board_height:
		for x in board_width:
			var cell_origin: Vector2 = origin + Vector2(x, y) * (tile + gap)
			var cell_rect: Rect2 = Rect2(cell_origin, Vector2(tile, tile))
			var glyph: String = terrain_rows[y].substr(x, 1)
			if use_qinghe_c01_environment:
				if _is_escape_glyph(glyph):
					draw_string(UI.BODY_FONT,
						cell_origin + Vector2(7, tile * 0.58), "EXIT", HORIZONTAL_ALIGNMENT_LEFT, -1,
						12, Color("#dcdfa2"))
				continue
			if use_d01_mass_grave_art:
				_draw_d01_mass_grave_cell(cell_rect, x, y, glyph,
					use_d01_mass_grave_wide)
				continue
			if causeway_art_preview:
				if causeway_calm_floor_v2_preview and full_causeway_board:
					# This opt-in source has priority over the inherited v1 calm flag.
					# All art stays at native 56px and wall roles read terrain only.
					draw_texture_rect(_causeway_calm_v2_tile(x, y), cell_rect, false)
					if glyph == "#":
						var v2_left := x > 0 and terrain_rows[y].substr(x - 1, 1) == "#"
						var v2_right := x + 1 < board_width and terrain_rows[y].substr(x + 1, 1) == "#"
						var v2_wall: Texture2D = CAUSEWAY_CALM_V2_WALL_SINGLE
						var shadow_x := cell_origin.x + 6.0
						var shadow_width := 45.0
						if v2_left and not v2_right:
							v2_wall = CAUSEWAY_CALM_V2_WALL_RIGHT
							shadow_x = cell_origin.x
							shadow_width = 56.0
						elif v2_right and not v2_left:
							v2_wall = CAUSEWAY_CALM_V2_WALL_LEFT
							shadow_x = cell_origin.x
							shadow_width = 56.0
						for shadow_y in range(37, 50):
							var alpha := float(maxi(0, 31 - 2 * (shadow_y - 37))) / 255.0
							draw_rect(Rect2(Vector2(shadow_x, cell_origin.y + float(shadow_y)),
								Vector2(shadow_width, 1.0)),
								Color(42.0 / 255.0, 40.0 / 255.0, 36.0 / 255.0, alpha), true)
						draw_texture_rect(v2_wall, cell_rect, false)
					if _is_escape_glyph(glyph):
						draw_string(UI.BODY_FONT, cell_origin + Vector2(7, tile * 0.58), "EXIT", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color("#dcdfa2"))
					continue
				if causeway_calm_floor_preview and full_causeway_board:
					# Coordinate-specific 56px source tiles preserve board-scale courses.
					# Wall roles still come only from the immutable terrain glyphs.
					draw_texture_rect(_causeway_calm_tile(x, y), cell_rect, false)
					if glyph == "#":
						var calm_left := x > 0 and terrain_rows[y].substr(x - 1, 1) == "#"
						var calm_right := x + 1 < board_width and terrain_rows[y].substr(x + 1, 1) == "#"
						var calm_wall: Texture2D = CAUSEWAY_CALM_WALL_SINGLE
						var calm_shadow := Rect2(cell_origin + Vector2(6.0, 36.0), Vector2(45.0, 9.0))
						if calm_left and not calm_right:
							calm_wall = CAUSEWAY_CALM_WALL_RIGHT
							calm_shadow = Rect2(cell_origin + Vector2(0.0, 36.0), Vector2(56.0, 9.0))
						elif calm_right and not calm_left:
							calm_wall = CAUSEWAY_CALM_WALL_LEFT
							calm_shadow = Rect2(cell_origin + Vector2(0.0, 36.0), Vector2(56.0, 9.0))
						draw_rect(calm_shadow, Color(42.0 / 255.0, 40.0 / 255.0, 36.0 / 255.0, 32.0 / 255.0), true)
						draw_texture_rect(calm_wall, cell_rect, false)
					if _is_escape_glyph(glyph):
						draw_string(UI.BODY_FONT, cell_origin + Vector2(7, tile * 0.58), "EXIT", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color("#dcdfa2"))
					continue
				var floor_texture: Texture2D = CAUSEWAY_FLOOR
				var floor_variant: int = int(CAUSEWAY_FLOOR_LAYOUT[y].substr(x, 1)) \
					if board_width == 9 and board_height == 5 else (x + y * 2) % 3
				if floor_variant == 1:
					floor_texture = CAUSEWAY_FLOOR_D
				elif floor_variant == 2:
					floor_texture = CAUSEWAY_FLOOR_E
				if causeway_floor_polish_preview and board_width == 9 and board_height == 5:
					# Keep the authored A/D/E family map; rotate three looks by cell
					# coordinates only. This never consumes combat or visual RNG.
					var polish_phase: int = (x + y * 2) % 3
					if polish_phase == 1:
						if floor_variant == 0:
							floor_texture = CAUSEWAY_FLOOR_A2
						elif floor_variant == 1:
							floor_texture = CAUSEWAY_FLOOR_D2
						else:
							floor_texture = CAUSEWAY_FLOOR_E2
					elif polish_phase == 2:
						if floor_variant == 0:
							floor_texture = CAUSEWAY_FLOOR_A3
						elif floor_variant == 1:
							floor_texture = CAUSEWAY_FLOOR_D3
						else:
							floor_texture = CAUSEWAY_FLOOR_E3
				elif causeway_floor_variation_preview and (x + y) % 2 == 1:
					if floor_variant == 0:
						floor_texture = CAUSEWAY_FLOOR_A2
					elif floor_variant == 1:
						floor_texture = CAUSEWAY_FLOOR_D2
					else:
						floor_texture = CAUSEWAY_FLOOR_E2
				var wall_texture: Texture2D = CAUSEWAY_WALL_SINGLE
				if glyph == "#":
					var art_left := x > 0 and terrain_rows[y].substr(x - 1, 1) == "#"
					var art_right := x + 1 < board_width and terrain_rows[y].substr(x + 1, 1) == "#"
					if art_left and not art_right:
						wall_texture = CAUSEWAY_WALL_RIGHT
					elif art_right and not art_left:
						wall_texture = CAUSEWAY_WALL_LEFT
					# These two authored layouts have no three-cell wall run.
					draw_texture_rect(wall_texture, cell_rect, false)
				else:
					draw_texture_rect(floor_texture, cell_rect, false)
					if causeway_quiet_floor_preview:
						# Mute high-frequency stone contrast beneath actor and event layers.
						# Cell art and authored terrain remain unchanged.
						draw_rect(cell_rect, Color(0.16, 0.23, 0.22, 0.18), true)
				if _is_escape_glyph(glyph):
					draw_string(UI.BODY_FONT, cell_origin + Vector2(7, tile * 0.58), "EXIT", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color("#dcdfa2"))
				continue
			if qinghe_spar_art:
				_draw_qinghe_court_cell(cell_rect, x, y, glyph)
				continue
			var fill: Color = Color("#263e43")
			if glyph == "#":
				fill = Color("#4a4140")
			elif _is_escape_glyph(glyph):
				fill = Color("#596345")
			draw_rect(cell_rect, fill, true)
			draw_rect(cell_rect, Color("#91aaa0"), false, 1.0)
			if glyph == "#":
				var joins_left := x > 0 and terrain_rows[y].substr(x - 1, 1) == "#"
				var joins_right := x + 1 < board_width and terrain_rows[y].substr(x + 1, 1) == "#"
				_draw_wall_silhouette(cell_origin, tile, gap, joins_left, joins_right)
			if _is_escape_glyph(glyph):
				draw_string(UI.BODY_FONT, cell_origin + Vector2(7, tile * 0.58), "EXIT", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color("#dcdfa2"))
	_draw_path_cost_cues(origin, tile, gap)
	if full_causeway_board:
		# The zero-gap stone keeps its native pixels; a faint overlay preserves
		# tactical cell boundaries without black four-way intersections.
		var tactical_line := Color(0.16, 0.23, 0.21,
			0.16 if causeway_calm_floor_preview or causeway_calm_floor_v2_preview else 0.30)
		for x in range(1, board_width):
			var grid_x := origin.x + float(x) * tile
			draw_line(Vector2(grid_x, origin.y),
				Vector2(grid_x, origin.y + grid_size.y), tactical_line, 1.0)
		for y in range(1, board_height):
			var grid_y := origin.y + float(y) * tile
			draw_line(Vector2(origin.x, grid_y),
				Vector2(origin.x + grid_size.x, grid_y), tactical_line, 1.0)
	if (causeway_art_preview and causeway_enemy_windup_cells_preview) \
			or group_enemy_windup_lanes:
		_draw_causeway_enemy_windup_cells(origin, tile, gap)
	var draw_actors: Array[Dictionary] = _group_actor_draw_list() if _compact_group_art_enabled() else actor_facts
	for actor in draw_actors:
		var cell: Array = actor.get("cell", [])
		if cell.size() != 2:
			continue
		var cell_origin: Vector2 = origin + Vector2(int(cell[0]), int(cell[1])) * (tile + gap)
		var center: Vector2 = cell_origin + Vector2.ONE * tile * 0.5
		var color: Color = Color("#76d7c4") if actor.get("side", "") == "player" else Color("#f2a16b")
		var is_downed: bool = bool(actor.get("is_downed", false))
		if _compact_group_art_enabled() and not group_actor_art_facts(String(actor.get("unit_id", ""))).is_empty():
			_draw_compact_group_actor(actor)
			continue
		elif use_d01_mass_grave_art:
			_draw_d01_mass_grave_wide_actor(actor, center, tile)
		elif qinghe_spar_art:
			_draw_qinghe_shadow(center, tile)
			_draw_qinghe_actor(actor, center, tile)
		elif causeway_art_preview:
			var is_player: bool = actor.get("side", "") == "player"
			var direction_index: int = _direction_index(int(actor.get("facing_x", 0)),
				int(actor.get("facing_y", 0)), 2 if is_player else 6)
			var actor_texture: Texture2D = CAUSEWAY_HERO_DIRECTIONS[direction_index] as Texture2D \
				if is_player else CAUSEWAY_GUARD_DIRECTIONS[direction_index] as Texture2D
			var actor_size := minf(tile, 48.0)
			draw_circle(center + Vector2(0, tile * 0.26), tile * 0.25, Color("#17201c99"))
			var actor_rect := Rect2(center - Vector2.ONE * actor_size * 0.5,
				Vector2.ONE * actor_size)
			var bolt_frame := _causeway_bolt_frame(actor) if is_player and direction_index == 2 else -1
			var recovery_texture: Texture2D = _causeway_bolt_recovery_texture(actor, direction_index) \
				if is_player and (direction_index % 2 == 0) else null
			var walk_texture: Texture2D = _causeway_walk_cycle_texture(actor, direction_index)
			var guard_thrust_texture: Texture2D = _causeway_guard_west_thrust_texture(
				actor, direction_index) if not is_player else null
			var showcase_hero_texture: Texture2D = _causeway_showcase_hero_texture(
				actor, direction_index) if is_player else null
			if causeway_downed_guard_pose_preview and is_downed and not is_player:
				draw_texture_rect(CAUSEWAY_GUARD_DOWNED, actor_rect, false)
			elif guard_thrust_texture != null:
				# All eight source frames are native 48px with the idle foot pivot unchanged.
				draw_texture_rect(guard_thrust_texture, actor_rect, false)
			elif showcase_hero_texture != null:
				# These authored action frames share the accepted 48px idle pivot.
				draw_texture_rect(showcase_hero_texture, actor_rect, false)
			elif recovery_texture != null:
				# The source canvases have different transparent padding around the same 48px actor.
				var source_rect := Rect2(6, 10, 48, 48) if direction_index == 4 else \
					Rect2(4, 10, 48, 48) if direction_index == 0 else \
					Rect2(4 if direction_index == 6 else 0, 8, 48, 48)
				draw_texture_rect_region(recovery_texture, actor_rect,
					source_rect)
			elif bolt_frame >= 0:
				# PixelLab padded the 48px character by 8 transparent pixels on every side.
				# Recenter each source pose's lower silhouette without changing combat position.
				var action_rect := Rect2(actor_rect.position +
					Vector2(CAUSEWAY_HERO_BOLT_ANCHOR_X[bolt_frame], 0), actor_rect.size)
				draw_texture_rect_region(CAUSEWAY_HERO_BOLT_EAST[bolt_frame], action_rect,
					Rect2(8, 8, 48, 48))
			elif walk_texture != null:
				draw_texture_rect(walk_texture, actor_rect, false)
			else:
				draw_texture_rect(actor_texture, actor_rect, false)
		else:
			draw_circle(center, tile * 0.28, color)
			draw_arc(center, tile * 0.28, 0.0, TAU, 32, Color("#142122"), 2.0, true)
		if not is_downed:
			var action_phase := String(actor.get("action_phase", "idle"))
			if causeway_art_preview and causeway_bolt_recovery_preview \
					and actor.get("side", "") == "player" \
					and String(actor.get("action_skill_id", "")) == "rt.skill.causeway_bolt" \
					and action_phase == "active":
				_draw_causeway_bolt_active_cue(actor, center, tile)
			elif causeway_art_preview and causeway_rear_active_arc_preview \
					and action_phase == "active":
				_draw_causeway_rear_active_arc(actor, center, tile)
			elif causeway_art_preview and causeway_compact_windup_preview \
					and action_phase == "windup":
				_draw_causeway_compact_windup(actor, center, tile)
			elif causeway_art_preview and causeway_grounded_recovery_preview \
					and action_phase == "recovery":
				_draw_causeway_grounded_recovery(actor, center, tile)
			else:
				_draw_action_cue(center, tile, action_phase,
					causeway_art_preview or qinghe_spar_art or use_d01_mass_grave_art)
		if not is_downed and _root_ticks_remaining(actor) > 0 and tile >= 24.0:
			_draw_root_status_badge(cell_origin, tile)
		if not is_downed and String(actor.get("unit_id", "")) == selected_target_id:
			if causeway_art_preview and causeway_target_brackets_preview:
				_draw_causeway_target_brackets(cell_origin, tile)
			else:
				draw_arc(center, tile * (0.48 if causeway_art_preview else 0.40), 0.0, TAU, 40, Color("#f3d487"), 3.0, true)
		if causeway_art_preview and causeway_windup_direction_preview \
				and not is_downed and String(actor.get("action_phase", "")) == "windup":
			_draw_causeway_windup_direction(actor, center, tile)
		if tile >= 24.0:
			var mark := String(actor.get("label", ""))
			if mark.is_empty():
				mark = String(actor.get("unit_id", "?")).substr(0, 4)
			if causeway_art_preview or qinghe_spar_art or use_d01_mass_grave_art:
				draw_rect(Rect2(cell_origin + Vector2(2, tile - 17), Vector2(17, 15)), color, true)
				draw_string(UI.BODY_FONT, cell_origin + Vector2(4, tile - 5), mark, HORIZONTAL_ALIGNMENT_LEFT, 15, 12, Color("#13201f"))
			else:
				var mark_width := tile * 0.8
				draw_string(get_theme_font("font"),
					center + Vector2(-mark_width * 0.5, tile * 0.14), mark,
					HORIZONTAL_ALIGNMENT_CENTER, mark_width, 12, Color("#13201f"))
		var action_delay_remaining := _action_delay_ticks_remaining(actor)
		if not is_downed and action_delay_remaining > 0:
			_draw_action_delay_badge(center, tile, action_delay_remaining)
		if qinghe_spar_art or use_d01_mass_grave_art:
			_draw_qinghe_hp_bar(cell_origin, tile, int(actor.get("hp", 0)),
				int(actor.get("hp_max", 1)), color)
		if is_downed:
			# Display-only downed fact: dim the piece, keep its cell visible, and
			# avoid suggesting that the fallen target remains selectable.
			var downed_shade := Color("#10171830") if causeway_art_preview \
				and causeway_downed_guard_pose_preview \
				and String(actor.get("unit_id", "")) == "bridge_guard" else Color("#10171899")
			draw_rect(Rect2(cell_origin + Vector2(2, 2), Vector2.ONE * (tile - 4)),
				downed_shade, true)
			if tile >= 24.0:
				var badge_rect := Rect2(cell_origin + Vector2(tile - 20, 2), Vector2(18, 17))
				draw_rect(badge_rect, Color("#1c2424"), true)
				draw_rect(badge_rect, Color("#e8b9a7"), false, 1.0)
				draw_string(UI.BODY_FONT, badge_rect.position + Vector2(3, 13),
					"倒", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color("#f3d2bf"))
	for projectile in projectile_facts:
		var projectile_cell: Array = projectile.get("cell", [])
		if projectile_cell.size() != 2:
			continue
		var projectile_origin: Vector2 = origin + Vector2(int(projectile_cell[0]), int(projectile_cell[1])) * (tile + gap)
		var projectile_center: Vector2 = projectile_origin + Vector2.ONE * tile * 0.5
		var projectile_direction := Vector2(int(projectile.get("facing_x", 0)),
			int(projectile.get("facing_y", 0)))
		if _is_group_archer_projectile(projectile):
			_draw_group_archer_projectile(projectile, projectile_center, tile, gap)
			continue
		if causeway_art_preview and projectile.get("side", "") == "player" \
				and projectile_direction != Vector2.ZERO:
			var heading := projectile_direction.normalized()
			var art_center := projectile_center + heading * tile * 0.24
			var shares_launch_cell := false
			if causeway_bolt_recovery_preview:
				for actor in actor_facts:
					if actor.get("side", "") == "player" \
							and actor.get("cell", []) == projectile_cell \
							and String(actor.get("action_skill_id", "")) == "rt.skill.causeway_bolt":
						shares_launch_cell = true
						break
			draw_line(art_center - heading * 16.0, art_center - heading * 9.0,
				Color("#bce9dc"), 2.0, true)
			if not shares_launch_cell:
				draw_circle(art_center, 10.0, Color("#17201c99"))
				draw_arc(art_center, 13.0, 0.0, TAU, 24, Color("#bce9dcc0"), 1.0, true)
			draw_set_transform(art_center, projectile_direction.angle(), Vector2.ONE)
			draw_texture_rect(CAUSEWAY_BOLT_EAST,
				Rect2(Vector2(-12, -12), Vector2(24, 24)), false)
			draw_set_transform(Vector2.ZERO, 0.0, Vector2.ONE)
			continue
		var projectile_radius := maxf(3.0, tile * 0.11)
		var projectile_color := Color("#ffe49a") if projectile.get("side", "") == "player" else Color("#ffb7a1")
		draw_colored_polygon(PackedVector2Array([projectile_center + Vector2(0, -projectile_radius),
			projectile_center + Vector2(projectile_radius, 0), projectile_center + Vector2(0, projectile_radius),
			projectile_center + Vector2(-projectile_radius, 0)]), projectile_color)
	if causeway_bolt_recovery_preview:
		for actor in actor_facts:
			_draw_causeway_bolt_release(actor, origin, tile, gap)
	for impact in impact_facts:
		var impact_cell: Array = impact.get("cell", [])
		if impact_cell.size() != 2:
			continue
		var impact_origin: Vector2 = origin + Vector2(int(impact_cell[0]), int(impact_cell[1])) * (tile + gap)
		var impact_center: Vector2 = impact_origin + Vector2.ONE * tile * 0.5
		if String(impact.get("kind", "wall")) == "melee_contact":
			if causeway_art_preview and causeway_melee_contact_preview:
				if causeway_defense_result_preview and _causeway_has_defense_result(impact):
					_draw_causeway_defense_reaction(impact, impact_origin, tile)
					_draw_causeway_defense_badge(impact, impact_origin, tile)
					continue
				if causeway_contact_reaction_preview:
					_draw_causeway_contact_reaction(impact, impact_origin, tile)
				_draw_causeway_melee_contact(impact, impact_origin, tile)
			continue
		if String(impact.get("kind", "wall")) == "hit":
			if causeway_art_preview and causeway_defense_result_preview \
					and _causeway_has_defense_result(impact):
				_draw_causeway_defense_reaction(impact, impact_origin, tile)
				_draw_causeway_defense_badge(impact, impact_origin, tile)
				continue
			var hit_color := Color("#ffbd70") if impact.get("side", "") == "player" \
				else Color("#ff8e8e")
			var damage_amount := int(impact.get("damage", 0))
			var damage_text := "-%d" % damage_amount if damage_amount > 0 else "0"
			var badge_width := maxf(22.0, float(damage_text.length() * 8 + 6))
			var badge_position := impact_center + Vector2(tile * 0.08, -tile * 0.48)
			if qinghe_spar_art and int(impact_cell[1]) > 0:
				badge_position = impact_origin + Vector2(tile - badge_width, -19.0)
			var badge_rect := Rect2(badge_position, Vector2(badge_width, 17.0))
			draw_rect(badge_rect, Color("#241b1be6"), true)
			draw_rect(badge_rect, hit_color, false, 1.0)
			draw_string(UI.BODY_FONT, badge_rect.position + Vector2(3.0, 13.0),
				damage_text, HORIZONTAL_ALIGNMENT_LEFT, -1, 13, hit_color)
			continue
		var radius := tile * 0.25
		var color := Color("#ffe49a") if impact.get("side", "") == "player" else Color("#ffb7a1")
		if causeway_art_preview:
			draw_texture_rect(CAUSEWAY_CONTACT, Rect2(impact_center - Vector2(24, 24), Vector2(48, 48)), false)
		draw_arc(impact_center, radius, 0.0, TAU, 24, color, 2.0, true)
		draw_line(impact_center + Vector2(-radius * 0.65, -radius * 0.65),
			impact_center + Vector2(radius * 0.65, radius * 0.65), color, 2.0, true)
		draw_line(impact_center + Vector2(-radius * 0.65, radius * 0.65),
			impact_center + Vector2(radius * 0.65, -radius * 0.65), color, 2.0, true)
	if causeway_art_preview and causeway_release_name_preview and full_causeway_board:
		_draw_causeway_release_name(origin, tile, gap, grid_size)
	if group_readout_active and use_qinghe_c01_environment and compact:
		_draw_group_tactical_readout(origin, tile)
	if order_cell_selection_enabled and use_qinghe_c01_environment and compact \
			and order_cell_preview.x >= 0 and order_cell_preview.y >= 0 \
			and order_cell_preview.x < board_width and order_cell_preview.y < board_height:
		var selected_origin := origin + Vector2(order_cell_preview) * tile
		var selected_rect := Rect2(selected_origin + Vector2.ONE,
			Vector2.ONE * (tile - 2.0))
		draw_rect(selected_rect, Color("#74dbc543"), true)
		draw_rect(selected_rect, Color("#a8f0d8"), false, 2.0)
	if order_actor_selection_enabled and use_qinghe_c01_environment and compact:
		var proposed_actor := _order_actor_fact(order_actor_preview_id)
		if not proposed_actor.is_empty():
			var actor_cell: Array = proposed_actor["cell"]
			var actor_origin := origin + Vector2(int(actor_cell[0]), int(actor_cell[1])) * tile
			var proposal_inset := maxf(2.0, tile * 0.07)
			var arm := maxf(5.0, tile * 0.20)
			var left := actor_origin.x + proposal_inset
			var right := actor_origin.x + tile - proposal_inset
			var top := actor_origin.y + proposal_inset
			var bottom := actor_origin.y + tile - proposal_inset
			var proposal_color := Color("#d9a8ff")
			for corner in [Vector2(left, top), Vector2(right, top),
					Vector2(left, bottom), Vector2(right, bottom)]:
				var x_direction := 1.0 if corner.x == left else -1.0
				var y_direction := 1.0 if corner.y == top else -1.0
				draw_line(corner, corner + Vector2(x_direction * arm, 0),
					proposal_color, 2.0, true)
				draw_line(corner, corner + Vector2(0, y_direction * arm),
					proposal_color, 2.0, true)


func _gui_input(event: InputEvent) -> void:
	if (not order_cell_selection_enabled and not order_actor_selection_enabled \
			and not combat_target_selection_enabled) \
			or not event is InputEventMouseButton:
		return
	var click := event as InputEventMouseButton
	if click.button_index != MOUSE_BUTTON_LEFT or not click.pressed:
		return
	if order_actor_selection_enabled:
		var actor_id := order_actor_at_local_point(click.position)
		if not actor_id.is_empty():
			order_actor_clicked.emit(actor_id)
			accept_event()
		return
	if order_cell_selection_enabled:
		var cell := order_cell_at_local_point(click.position)
		if cell.x < 0:
			return
		order_cell_clicked.emit(cell)
		accept_event()
		return
	var target_actor_id := combat_target_actor_at_local_point(click.position)
	if not target_actor_id.is_empty():
		combat_target_actor_clicked.emit(target_actor_id)
		accept_event()


func order_cell_at_local_point(point: Vector2) -> Vector2i:
	var geometry := _order_cell_geometry()
	if geometry.is_empty():
		return Vector2i(-1, -1)
	var tile: float = geometry["tile"]
	var origin: Vector2 = geometry["origin"]
	var relative := point - origin
	if relative.x < 0.0 or relative.y < 0.0:
		return Vector2i(-1, -1)
	var cell := Vector2i(floori(relative.x / tile), floori(relative.y / tile))
	if cell.x >= board_width or cell.y >= board_height:
		return Vector2i(-1, -1)
	return cell


func order_cell_center_local(cell: Vector2i) -> Vector2:
	var geometry := _order_cell_geometry()
	if geometry.is_empty() or cell.x < 0 or cell.y < 0 \
			or cell.x >= board_width or cell.y >= board_height:
		return Vector2(-1, -1)
	return geometry["origin"] + (Vector2(cell) + Vector2.ONE * 0.5) * float(geometry["tile"])


func order_actor_center_local(actor_id: String) -> Vector2:
	var actor := _order_actor_fact(actor_id)
	if actor.is_empty():
		return Vector2(-1, -1)
	var cell: Array = actor["cell"]
	return order_cell_center_local(Vector2i(int(cell[0]), int(cell[1])))


func order_actor_at_local_point(point: Vector2) -> String:
	if not order_actor_selection_enabled:
		return ""
	return _actor_at_local_point(point)


func combat_target_actor_at_local_point(point: Vector2) -> String:
	if not combat_target_selection_enabled:
		return ""
	return _actor_at_local_point(point)


func _actor_at_local_point(point: Vector2) -> String:
	if _compact_group_art_enabled():
		# Reverse the actual painter order: an overlapping visible front actor
		# intercepts the pointer, even when the owning intent cannot target its side.
		var draw_actors := _group_actor_draw_list()
		for index: int in range(draw_actors.size() - 1, -1, -1):
			var actor: Dictionary = draw_actors[index]
			var art := group_actor_art_facts(String(actor.get("unit_id", "")))
			if not art.is_empty() and (art["rect"] as Rect2).has_point(point):
				return "" if bool(actor.get("is_downed", false)) else String(actor.get("unit_id", ""))
			if art.is_empty() and point.distance_to(_group_actor_feet(actor)) <= float(group_layout_facts()["tile"]) * 0.28:
				return "" if bool(actor.get("is_downed", false)) else String(actor.get("unit_id", ""))
	var cell := order_cell_at_local_point(point)
	if cell.x < 0:
		return ""
	if _compact_group_art_enabled() and terrain_rows[cell.y].substr(cell.x, 1) == "#":
		return ""
	var geometry := _order_cell_geometry()
	var center := order_cell_center_local(cell)
	if point.distance_to(center) > float(geometry["tile"]) * 0.40:
		return ""
	for actor in actor_facts:
		var actor_cell: Array = actor.get("cell", [])
		if actor_cell.size() == 2 and Vector2i(int(actor_cell[0]), int(actor_cell[1])) == cell \
				and not bool(actor.get("is_downed", false)):
			return String(actor.get("unit_id", ""))
	return ""


func _order_actor_fact(actor_id: String) -> Dictionary:
	if actor_id.is_empty():
		return {}
	for actor in actor_facts:
		if String(actor.get("unit_id", "")) == actor_id \
				and not bool(actor.get("is_downed", false)) \
				and (actor.get("cell", []) as Array).size() == 2:
			return actor
	return {}


func _order_cell_geometry() -> Dictionary:
	# This opt-in uses the same playable grid as the 8x7 Qinghe art branch in _draw.
	# The extra one-cell border is scenery and never maps to a selectable cell.
	if (not order_cell_selection_enabled and not order_actor_selection_enabled \
			and not combat_target_selection_enabled) \
			or not qinghe_c01_environment_art \
			or not _qinghe_c01_art_matches_board() or size.x <= 0 or size.y <= 0:
		return {}
	var tile := floorf(minf(size.x / float(board_width + 2),
		size.y / float(board_height + 2)))
	if tile < 8.0:
		return {}
	var grid_size := Vector2(board_width, board_height) * tile
	return {"tile": tile, "origin": Vector2(floorf((size.x - grid_size.x) * 0.5),
		floorf((size.y - grid_size.y) * 0.5))}


func _draw_d01_mass_grave_wide_actor(actor: Dictionary, center: Vector2,
		tile: float) -> void:
	var is_player := String(actor.get("side", "")) == "player"
	var downed := bool(actor.get("is_downed", false))
	var phase := String(actor.get("action_phase", "idle"))
	var actor_height := minf(tile * 1.23, 43.0)
	var foot := center + Vector2(0.0, tile * 0.34)
	draw_circle(foot + Vector2(0.0, -2.0), tile * 0.24, Color("#131c1aa3"))
	if is_player:
		if downed or phase == "active":
			var pose: Texture2D = QINGHE_HERO_DOWN if downed else QINGHE_HERO_ATTACK
			draw_texture_rect(pose, Rect2(foot - Vector2(actor_height * 0.34,
				actor_height), Vector2(actor_height * 0.68, actor_height)), false)
		else:
			var facing_x := int(actor.get("facing_x", 0))
			var facing_y := int(actor.get("facing_y", 0))
			var row := 2 if facing_x > 0 else 1 if facing_x < 0 else 3 if facing_y < 0 else 0
			draw_texture_rect_region(QINGHE_HERO,
				Rect2(foot - Vector2(actor_height * 0.5, actor_height),
					Vector2.ONE * actor_height), Rect2(0, row * 48, 48, 48))
	else:
		var robber: Texture2D = D01_GRAVE_ROBBER_DOWN if downed else \
			D01_GRAVE_ROBBER_ATTACK if phase == "active" else D01_GRAVE_ROBBER_IDLE
		var width := actor_height * (32.0 / 48.0)
		draw_texture_rect(robber, Rect2(foot - Vector2(width * 0.5,
			actor_height), Vector2(width, actor_height)), false)


## Detached D01 presentation studies. Terrain glyphs remain the only obstacle
## authority; the small ground marks and blocked-cell silhouettes are local art.
func _draw_d01_mass_grave_cell(cell_rect: Rect2, x: int, y: int,
		glyph: String, wide: bool) -> void:
	var tile := cell_rect.size.x
	var stone := glyph == "#"
	var path := (x in [0, 5, 11] or (y >= 4 and x >= 3 and x <= 8)) \
		if wide else x == 1 or y >= 3
	var ground := Color("#635747") if path else Color("#3c4d3e")
	var variation := (x * 13 + y * 29 + x * y * 3) % 5
	if variation == 0:
		ground = ground.lightened(0.07)
	elif variation == 3:
		ground = ground.darkened(0.07)
	draw_rect(cell_rect, ground, true)
	var patch_color := Color("#8d7857") if path else Color("#63745a")
	for mark in 4:
		var mx := float((x * 17 + y * 11 + mark * 19) % 23 + 3) / 29.0
		var my := float((x * 7 + y * 23 + mark * 13) % 23 + 3) / 29.0
		draw_rect(Rect2(cell_rect.position + Vector2(mx, my) * tile,
			Vector2.ONE * maxf(1.0, tile * 0.06)), patch_color, true)
	if stone:
		var grave_marker := (y == 3 and x in [4, 6]) if wide else \
			(y == 2 and x in [0, 2])
		if grave_marker:
			# The two owner-approved marker cells stay unmistakably blocked.
			draw_rect(cell_rect.grow(-2.0), Color("#252c2c"), true)
			draw_rect(Rect2(cell_rect.position + Vector2(tile * 0.19, tile * 0.58),
				Vector2(tile * 0.63, tile * 0.23)), Color("#4d4640"), true)
			draw_rect(Rect2(cell_rect.position + Vector2(tile * 0.29, tile * 0.14),
				Vector2(tile * 0.43, tile * 0.52)), Color("#9a9180"), true)
			draw_rect(Rect2(cell_rect.position + Vector2(tile * 0.33, tile * 0.18),
				Vector2(tile * 0.35, tile * 0.44)), Color("#6f756d"), true)
		else:
			# Outer stones and the broken wall read differently from walkable dirt.
			draw_rect(cell_rect.grow(-2.0), Color("#252e2b"), true)
			draw_rect(Rect2(cell_rect.position + Vector2(2.0, tile * 0.27),
				Vector2(tile - 4.0, tile * 0.48)), Color("#657066"), true)
			draw_line(cell_rect.position + Vector2(3.0, tile * 0.53),
				cell_rect.position + Vector2(tile - 3.0, tile * 0.53),
				Color("#303d38"), 1.0)
	draw_rect(cell_rect, Color("#c6b99455") if stone else Color("#b6b69d38"),
		false, 1.0)


func _draw_path_cost_cues(origin: Vector2, tile: float, gap: float) -> void:
	# Traversal cost guides deterministic route choice; it does not lengthen a
	# manual cell step. Keep the cue below actors and above any board artwork.
	for fact: Dictionary in path_cost_facts:
		var cell: Array = fact["cell"]
		var cell_origin := origin + Vector2(int(cell[0]), int(cell[1])) * (tile + gap)
		var cell_rect := Rect2(cell_origin, Vector2.ONE * tile)
		draw_rect(cell_rect.grow(-2.0), Color("#e7b761"), false, 2.0)
		draw_rect(cell_rect.grow(-4.0), Color("#e7b76124"), true)
		if tile >= 32.0:
			var badge := Rect2(cell_origin + Vector2(tile - 29.0, 4.0), Vector2(25.0, 18.0))
			draw_rect(badge, Color("#342b21"), true)
			draw_rect(badge, Color("#e7b761"), false, 1.0)
			draw_string(UI.BODY_FONT, badge.position + Vector2(3.0, 13.0),
				"C%d" % int(fact["cost"]), HORIZONTAL_ALIGNMENT_LEFT, -1,
				12, Color("#fff0c9"))


func _compact_group_art_enabled() -> bool:
	return compact_group_art and qinghe_c01_environment_art and compact \
		and _qinghe_c01_art_matches_board()


func _group_actor_draw_list() -> Array[Dictionary]:
	var ordered: Array[Dictionary] = actor_facts.duplicate()
	ordered.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		var a_feet := _group_actor_feet(a)
		var b_feet := _group_actor_feet(b)
		if not is_equal_approx(a_feet.y, b_feet.y): return a_feet.y < b_feet.y
		if not is_equal_approx(a_feet.x, b_feet.x): return a_feet.x < b_feet.x
		return String(a.get("unit_id", "")) < String(b.get("unit_id", "")))
	return ordered


func _group_actor_feet(actor: Dictionary) -> Vector2:
	var art := group_actor_art_facts(String(actor.get("unit_id", "")))
	if not art.is_empty(): return art["feet"]
	var layout := group_layout_facts()
	var cell: Array = actor.get("cell", [])
	if layout.is_empty() or cell.size() != 2: return Vector2.ZERO
	return layout["origin"] + (Vector2(int(cell[0]), int(cell[1])) + Vector2.ONE * 0.5) * float(layout["tile"])


func group_layout_facts() -> Dictionary:
	if not _compact_group_art_enabled() or size.x <= 0.0 or size.y <= 0.0:
		return {}
	# Exact same unrotated source-cell transform as the retained C01 draw branch.
	var tile := floorf(minf(size.x / float(board_width + 2), size.y / float(board_height + 2)))
	if tile < 8.0: return {}
	var grid_size := Vector2(board_width, board_height) * tile
	var origin := ((size - grid_size) * 0.5).floor()
	var factor := tile / 32.0
	var band := Rect2(8.0 * factor, origin.y + grid_size.y + 4.0 * factor,
		maxf(0.0, size.x - 16.0 * factor), 22.0 * factor)
	return {"board_rect": Rect2(origin, grid_size), "tile": tile, "origin": origin,
		"readout_band_rect": band, "coordinate_space": "board_local"}


func group_actor_art_facts(actor_id: String) -> Dictionary:
	var geometry := group_layout_facts()
	if geometry.is_empty(): return {}
	var actor: Dictionary = {}
	for candidate: Dictionary in actor_facts:
		if String(candidate.get("unit_id", "")) == actor_id:
			actor = candidate
			break
	if actor.is_empty(): return {}
	var texture: Texture2D
	match actor_id:
		"hero": texture = QINGHE_HERO
		"companion": texture = GROUP_COMPANION
		"blade": texture = GROUP_BLADE
		"archer": texture = GROUP_ARCHER
		"netter": texture = GROUP_NETTER
		_: return {}
	var cell: Array = actor.get("cell", [])
	if cell.size() != 2: return {}
	var tile: float = geometry["tile"]
	var position_cell := Vector2(int(cell[0]), int(cell[1]))
	var moving := bool(actor.get("is_moving", false))
	var from_cell: Array = actor.get("move_from", [])
	var to_cell: Array = actor.get("move_to", [])
	var facing := Vector2i(int(actor.get("facing_x", 0)), int(actor.get("facing_y", 1)))
	var phase := String(actor.get("action_phase", "idle"))
	var progress := 0.0
	if moving and from_cell.size() == 2 and to_cell.size() == 2:
		var duration := maxi(1, int(actor.get("move_finish_tick", 0)) - int(actor.get("move_start_tick", 0)))
		progress = clampf(float(combat_tick - int(actor.get("move_start_tick", 0))) / duration, 0.0, 1.0)
		position_cell = Vector2(int(from_cell[0]), int(from_cell[1])).lerp(
			Vector2(int(to_cell[0]), int(to_cell[1])), progress)
		facing = Vector2i(signi(int(to_cell[0]) - int(from_cell[0])),
			signi(int(to_cell[1]) - int(from_cell[1])))
	elif phase in ["windup", "active", "recovery"]:
		facing = Vector2i(int(actor.get("action_facing_x", 0)), int(actor.get("action_facing_y", 0)))
	var source_facing := Vector2i.LEFT
	var frame := 0
	var region := Rect2(0, 0, 32, 48)
	var pivot := Vector2(16, 45)
	var fallback := true
	if actor_id == "hero":
		var row := 3 if facing.y < 0 else 0 if facing.y > 0 else 2 if facing.x > 0 else 1
		source_facing = [Vector2i.DOWN, Vector2i.LEFT, Vector2i.RIGHT, Vector2i.UP][row]
		frame = 1 + mini(1, floori(progress * 2.0)) if moving else 0
		region = Rect2(frame * 48, row * 48, 48, 48)
		pivot = Vector2(24, 45)
		fallback = bool(actor.get("is_downed", false)) or phase not in ["", "idle"]
	var feet: Vector2 = geometry["origin"] + (position_cell + Vector2.ONE * 0.5) * tile
	var uniform_scale := tile / 48.0
	var rect := Rect2(feet - pivot * uniform_scale, region.size * uniform_scale)
	return {"actor_id": actor_id, "source_path": texture.resource_path,
		"region": region, "rect": rect, "feet": feet, "feet_pivot": pivot,
		"uniform_scale": uniform_scale, "facing": facing, "source_facing": source_facing,
		"frame_index": frame, "fallback": fallback,
		"fallback_label": "静帧替代" if fallback else "",
		"pick_rect": rect, "pick_center": rect.get_center(), "pick_radius": 0.0,
		"pick_shape": "sprite_quad_then_source_cell_disc",
		"source_identity": "training_skin", "coordinate_space": "board_local"}


func group_readout_facts() -> Dictionary:
	var layout := group_layout_facts()
	if layout.is_empty(): return {}
	var rect: Rect2 = layout["readout_band_rect"]
	var factor: float = float(layout["tile"]) / 32.0
	var font_size := maxi(10, roundi(10.0 * factor))
	var texts := ["目标 " + group_target_text.replace(" HP", "血"),
		"下式 " + group_next_card_text, "同行 " + group_compact_order_text]
	var columns: Array[Dictionary] = []
	var width := rect.size.x / 3.0
	for index: int in texts.size():
		var text := String(texts[index])
		var column_rect := Rect2(rect.position + Vector2(index * width + 5.0 * factor, 0),
			Vector2(width - 10.0 * factor, rect.size.y))
		columns.append({"text": text, "rect": column_rect, "text_fits": \
			UI.BODY_FONT.get_string_size(text, HORIZONTAL_ALIGNMENT_LEFT, -1, font_size).x <= column_rect.size.x})
	return {"visible": group_readout_active and not group_readout_suspended \
		and Rect2(Vector2.ZERO, size).encloses(rect), "rect": rect,
		"target": group_target_text.replace(" HP", "血"), "next": group_next_card_text,
		"order": group_compact_order_text, "columns": columns, "font_size": font_size,
		"coordinate_space": "board_local"}


func _draw_compact_group_actor(actor: Dictionary) -> void:
	var art := group_actor_art_facts(String(actor.get("unit_id", "")))
	if art.is_empty(): return
	var tile: float = group_layout_facts()["tile"]
	var factor := tile / 32.0
	var feet: Vector2 = art["feet"]
	var downed := bool(actor.get("is_downed", false))
	var color := Color("#83cabc") if String(actor.get("side", "")) == "player" else Color("#dda36e")
	draw_set_transform(feet, 0.0, Vector2(1.0, 0.35))
	draw_circle(Vector2.ZERO, tile * 0.30, Color("#111b19b0"))
	if not downed and String(actor.get("unit_id", "")) == selected_target_id:
		draw_arc(Vector2.ZERO, tile * 0.42, 0.0, TAU, 32, Color("#efd49a"), 2.0 * factor, true)
	draw_set_transform(Vector2.ZERO)
	var texture := load(String(art["source_path"])) as Texture2D
	draw_texture_rect_region(texture, art["rect"], art["region"],
		Color("#8b8b86a0") if downed else Color.WHITE)
	if not downed:
		var direction := Vector2(art["facing"]).normalized()
		if direction != Vector2.ZERO:
			var tip := feet + direction * tile * 0.43
			var normal := Vector2(-direction.y, direction.x)
			draw_line(tip - direction * 5.0 * factor + normal * 3.0 * factor, tip, color, factor, true)
			draw_line(tip, tip - direction * 5.0 * factor - normal * 3.0 * factor, color, factor, true)
	var bar := Rect2(feet + Vector2(-10.0, 4.0) * factor, Vector2(20.0, 2.0) * factor)
	draw_rect(bar, Color("#14221f"))
	var ratio := clampf(float(actor.get("hp", 0)) / maxf(1.0, float(actor.get("hp_max", 1))), 0.0, 1.0)
	draw_rect(Rect2(bar.position, Vector2(bar.size.x * ratio, bar.size.y)), color)
	var phase := String(actor.get("action_phase", ""))
	var cue := "倒" if downed else "起" if phase == "windup" else "出" if phase == "active" \
		else "收" if phase == "recovery" else ""
	if not downed and _root_ticks_remaining(actor) > 0: cue = "缚"
	elif not downed and _action_delay_ticks_remaining(actor) > 0: cue += "滞"
	var identity := String(actor.get("label", ""))
	var caption := identity + ("·" + cue if not cue.is_empty() else "")
	draw_string(UI.BODY_FONT, feet + Vector2(-16.0, 16.0) * factor,
		caption, HORIZONTAL_ALIGNMENT_CENTER, 32.0 * factor,
		maxi(8, roundi((8.0 if caption.length() > 3 else 9.0) * factor)), color)


func _draw_compact_group_readout() -> void:
	var facts := group_readout_facts()
	if facts.is_empty() or not bool(facts["visible"]): return
	var rect: Rect2 = facts["rect"]
	var factor: float = float(group_layout_facts()["tile"]) / 32.0
	draw_rect(rect, Color("#12201fe8"))
	draw_line(rect.position, rect.position + Vector2(rect.size.x, 0), Color("#768375"), factor)
	var colors := [Color("#e5c38c"), Color("#9cd9c8"), Color("#ced5a8")]
	for index: int in 3:
		var column: Dictionary = facts["columns"][index]
		var column_rect: Rect2 = column["rect"]
		draw_string(UI.BODY_FONT, column_rect.position + Vector2(0.0, 15.0 * factor),
			String(column["text"]), HORIZONTAL_ALIGNMENT_LEFT, column_rect.size.x,
			int(facts["font_size"]), colors[index])


func _draw_group_tactical_readout(origin: Vector2, tile: float) -> void:
	if _compact_group_art_enabled():
		_draw_compact_group_readout()
		return
	# The authored arena includes a one-tile border. The readout occupies only
	# the remaining gutters, outside every playable cell and the EXIT marker.
	var west_width := floorf(origin.x - tile - 14.0)
	var east_x := floorf(origin.x + float(board_width + 1) * tile + 8.0)
	var east_width := floorf(size.x - east_x - 8.0)
	if west_width < 96.0 or east_width < 96.0:
		return
	var target_heading := "手动瞄准 / AIM" if combat_target_selection_enabled else "目标 / TARGET"
	_draw_group_readout_plaque(Rect2(Vector2(7.0, 24.0),
		Vector2(west_width, 48.0)), target_heading, group_target_text,
		Color("#edbf73"))
	_draw_group_readout_plaque(Rect2(Vector2(7.0, 82.0),
		Vector2(west_width, 48.0)), "下一招 / NEXT", group_next_card_text,
		Color("#82d8c9"))
	_draw_group_readout_plaque(Rect2(Vector2(east_x, 24.0),
		Vector2(east_width, 48.0)), "同伴 / ORDER", group_companion_text,
		Color("#c8d7a5"))


func _draw_group_readout_plaque(rect: Rect2, heading: String, value: String,
		accent: Color) -> void:
	draw_rect(rect, Color(UI.SURFACE, 0.94), true)
	draw_rect(rect, accent.darkened(0.22), false, 1.0)
	draw_rect(Rect2(rect.position + Vector2(3.0, 4.0), Vector2(3.0, rect.size.y - 8.0)),
		accent, true)
	draw_string(UI.BODY_FONT, rect.position + Vector2(11.0, 17.0),
		heading, HORIZONTAL_ALIGNMENT_LEFT, rect.size.x - 18.0, 10,
		accent)
	draw_string(UI.BODY_FONT, rect.position + Vector2(11.0, 36.0),
		value, HORIZONTAL_ALIGNMENT_LEFT, rect.size.x - 18.0, 13,
		UI.TEXT)


func _qinghe_c01_art_matches_board() -> bool:
	return board_width == 8 and board_height == 7 and terrain_rows == [
		".......E", "..#.....", "........", "...#....", "........", "....#...", "........"]


func _draw_qinghe_c01_grid(origin: Vector2, grid_size: Vector2, tile: float) -> void:
	var grid_ink := Color(0.035, 0.075, 0.065, 0.32)
	for x in range(board_width + 1):
		var grid_x := origin.x + float(x) * tile
		draw_line(Vector2(grid_x, origin.y), Vector2(grid_x, origin.y + grid_size.y),
			grid_ink, 1.0, false)
	for y in range(board_height + 1):
		var grid_y := origin.y + float(y) * tile
		draw_line(Vector2(origin.x, grid_y), Vector2(origin.x + grid_size.x, grid_y),
			grid_ink, 1.0, false)


func _draw_causeway_release_name(origin: Vector2, tile: float, gap: float,
		grid_size: Vector2) -> void:
	# An accepted card action gets a short name beat in the non-playable west
	# gutter. It never paints a threatened cell, projectile or contact shape.
	if origin.x < 68.0 or grid_size.y > 280.0:
		return
	for actor in actor_facts:
		if String(actor.get("side", "")) != "player":
			continue
		var skill_name := String(actor.get("action_skill_name", ""))
		if skill_name.is_empty() or String(actor.get("action_skill_id", "")).is_empty():
			continue
		var phase := String(actor.get("action_phase", ""))
		if phase != "active" and phase != "recovery":
			continue
		var release_tick := int(actor.get("action_start_tick", -1)) \
			+ int(actor.get("action_windup_ticks", 0))
		var age := combat_tick - release_tick
		if age < 0 or age >= 16:
			continue
		var cell: Array = actor.get("cell", [])
		if cell.size() != 2:
			continue
		var center_y := origin.y + (float(int(cell[1])) + 0.5) * (tile + gap)
		var panel_y := clampf(floorf(center_y - 10.0), origin.y + 2.0,
			origin.y + grid_size.y - 22.0)
		var panel := Rect2(Vector2(origin.x - 65.0, panel_y), Vector2(62.0, 20.0))
		var skill_id := String(actor.get("action_skill_id", ""))
		var accent := Color("#cfa16a") if skill_id == "rt.skill.causeway_piercing_bolt" \
			else Color("#e2c785") if skill_id == "rt.skill.causeway_heart_arrow" \
			else Color("#87d9c6") if skill_id == "rt.skill.causeway_bolt" \
			else Color("#a8916a")
		var alpha := 1.0 if age < 10 else float(16 - age) / 6.0
		draw_rect(panel, Color("#122321ee") * Color(1, 1, 1, alpha), true)
		draw_rect(panel, accent * Color(1, 1, 1, alpha), false, 1.0)
		draw_rect(Rect2(panel.position + Vector2(2.0, 2.0), Vector2(2.0, 16.0)),
			accent * Color(1, 1, 1, alpha), true)
		draw_string(UI.BODY_FONT, panel.position + Vector2(7.0, 14.0),
			skill_name, HORIZONTAL_ALIGNMENT_LEFT, -1, 10,
			Color("#f3e9cc") * Color(1, 1, 1, alpha))
		return


func _draw_causeway_river_gutters(origin: Vector2, grid_size: Vector2) -> void:
	# The source is 1:1 presentation art outside the kernel's 9x5 footprint.
	# Crop equal height from its two ends when the compact board is shorter.
	if board_width != 9 or board_height != 5 or grid_size.y > 280.0 \
			or origin.x < 68.0 or origin.x + grid_size.x + 68.0 > size.x:
		return
	var source_y := floorf((280.0 - grid_size.y) * 0.5)
	var source_rect := Rect2(0.0, source_y, 68.0, grid_size.y)
	draw_texture_rect_region(CAUSEWAY_RIVER_WEST,
		Rect2(origin.x - 68.0, origin.y, 68.0, grid_size.y), source_rect)
	draw_texture_rect_region(CAUSEWAY_RIVER_EAST,
		Rect2(origin.x + grid_size.x, origin.y, 68.0, grid_size.y), source_rect)


func _qinghe_yard_stage_supported() -> bool:
	if not qinghe_spar_art or not compact or board_width != 7 or board_height != 5:
		return false
	for row in terrain_rows:
		if row != ".......":
			return false
	return true


func _qinghe_yard_cell_center(cell: Array) -> Vector2:
	return Vector2(
		lerpf(size.x * 0.125, size.x * 0.875, float(int(cell[0])) / 6.0),
		lerpf(size.y * 0.52, size.y * 0.85, float(int(cell[1])) / 4.0))


func _draw_qinghe_yard_stage() -> void:
	# The original Qinghe yard art is scenery only. The 7x5 kernel board remains
	# authoritative; this projection maps its open cells to the illustrated floor.
	draw_texture_rect_region(QINGHE_YARD_BACKDROP, Rect2(Vector2.ZERO, size),
		Rect2(0, 64, 688, 320))
	draw_rect(Rect2(Vector2.ZERO, size), Color("#151b172e"), true)
	for y in board_height:
		for x in board_width:
			var center := _qinghe_yard_cell_center([x, y])
			var tint := Color("#e4d4a938") if (x + y) % 2 == 0 else Color("#e4d4a926")
			draw_colored_polygon(PackedVector2Array([
				center + Vector2(0, -6), center + Vector2(12, 0),
				center + Vector2(0, 6), center + Vector2(-12, 0)]), tint)
			if x < board_width - 1:
				draw_line(center, _qinghe_yard_cell_center([x + 1, y]),
					Color("#f5e1b01a"), 1.0, true)
			if y < board_height - 1:
				draw_line(center, _qinghe_yard_cell_center([x, y + 1]),
					Color("#f5e1b01a"), 1.0, true)
	var actor_draw_order: Array[Dictionary] = []
	for actor in actor_facts:
		_draw_qinghe_windup_intent(actor)
		var depth_cell: Array = actor.get("cell", [])
		if depth_cell.size() != 2:
			continue
		var depth_center := _qinghe_walking_center(actor, _qinghe_yard_cell_center(depth_cell))
		actor_draw_order.append({
			"actor": actor,
			"center": depth_center,
			"foot_y": depth_center.y,
			"order": actor_draw_order.size(),
		})
	actor_draw_order.sort_custom(_qinghe_actor_depth_less)
	for draw_entry in actor_draw_order:
		var actor: Dictionary = draw_entry["actor"]
		var cell: Array = actor.get("cell", [])
		var occupied_center := _qinghe_yard_cell_center(cell)
		var center: Vector2 = draw_entry["center"]
		var sprite_center := center + _qinghe_clinch_presentation_offset(draw_entry, actor_draw_order)
		var color := Color("#76d7c4") if actor.get("side", "") == "player" else Color("#f2a16b")
		if bool(actor.get("is_moving", false)):
			# Occupancy remains at the source until the reducer completes the step.
			draw_arc(occupied_center, 11.0, 0.0, TAU, 20, color.darkened(0.08), 2.0, true)
			var destination: Array = actor.get("move_to", [])
			if destination.size() == 2:
				var destination_center := _qinghe_yard_cell_center(destination)
				draw_circle(destination_center, 4.0, Color(color, 0.55))
		_draw_qinghe_shadow(sprite_center, 48.0)
		_draw_qinghe_actor(actor, sprite_center, 48.0)
	# Screen-space cues stay above both sprites, independent of their depth order.
	for draw_entry in actor_draw_order:
		var actor: Dictionary = draw_entry["actor"]
		var center: Vector2 = draw_entry["center"]
		var color := Color("#76d7c4") if actor.get("side", "") == "player" else Color("#f2a16b")
		var is_player := String(actor.get("side", "")) == "player"
		var is_downed := bool(actor.get("is_downed", false))
		var crowded := _qinghe_actor_is_crowded(draw_entry, actor_draw_order)
		if not is_downed:
			var phase := String(actor.get("action_phase", "idle"))
			# Qinghe has a timed windup arc and ground intent already; a second
			# windup halo obscures the authored pose during close exchanges.
			if phase != "windup":
				_draw_action_cue(center, 48.0, phase, true)
			if phase == "windup":
				var windup := maxi(1, int(actor.get("action_windup_ticks", 0)))
				var elapsed := clampi(combat_tick - int(actor.get("action_start_tick", 0)), 0, windup)
				var sweep := TAU * float(elapsed) / float(windup)
				draw_arc(center, 27.0, -PI * 0.5, -PI * 0.5 + sweep, 28,
					Color("#78d8c4") if actor.get("side", "") == "player" \
					else Color("#ff9b7e"), 2.0, true)
			if not crowded and String(actor.get("unit_id", "")) == selected_target_id:
				draw_arc(center, 22.0, 0.0, TAU, 40, Color("#f3d487"), 2.0, true)
		var hp_origin := center + Vector2(-24, -36)
		if crowded:
			hp_origin = center + (Vector2(-58, -36) if is_player else Vector2(10, -36))
		_draw_qinghe_hp_bar(hp_origin, 48.0, int(actor.get("hp", 0)),
			int(actor.get("hp_max", 1)), color)
		var label := String(actor.get("label", "?"))
		var label_offset := Vector2(12, 10) if crowded and not is_player else Vector2(-24, 10)
		draw_rect(Rect2(center + label_offset, Vector2(17, 15)), color, true)
		draw_string(UI.BODY_FONT, center + label_offset + Vector2(2, 12), label,
			HORIZONTAL_ALIGNMENT_LEFT, 15, 12, Color("#13201f"))
		if is_downed:
			var badge := Rect2(center + Vector2(7, -24), Vector2(18, 17))
			draw_rect(badge, Color("#1c2424"), true)
			draw_rect(badge, Color("#e8b9a7"), false, 1.0)
			draw_string(UI.BODY_FONT, badge.position + Vector2(3, 13),
				"倒", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color("#f3d2bf"))
	for projectile in projectile_facts:
		var cell: Array = projectile.get("cell", [])
		if cell.size() != 2:
			continue
		var center := _qinghe_yard_cell_center(cell)
		var color := Color("#ffe49a") if projectile.get("side", "") == "player" else Color("#ffb7a1")
		draw_colored_polygon(PackedVector2Array([
			center + Vector2(0, -6), center + Vector2(6, 0),
			center + Vector2(0, 6), center + Vector2(-6, 0)]), color)
		draw_arc(center, 9.0, 0.0, TAU, 20, Color("#25302c"), 1.0, true)
	for impact in impact_facts:
		if String(impact.get("kind", "")) != "hit":
			continue
		var cell: Array = impact.get("cell", [])
		if cell.size() != 2:
			continue
		var damage := int(impact.get("damage", 0))
		var text_value := "-%d" % damage if damage > 0 else "0"
		var center := _qinghe_yard_cell_center(cell)
		_draw_qinghe_contact(impact, center)
		var badge := Rect2(center + Vector2(6, -54), Vector2(maxf(22.0,
			float(text_value.length() * 8 + 6)), 17))
		var hit_color := Color("#ffbd70") if impact.get("side", "") == "player" else Color("#ff8e8e")
		draw_rect(badge, Color("#241b1be6"), true)
		draw_rect(badge, hit_color, false, 1.0)
		draw_string(UI.BODY_FONT, badge.position + Vector2(3, 13),
			text_value, HORIZONTAL_ALIGNMENT_LEFT, -1, 13, hit_color)
		var special := String(impact.get("special", ""))
		if special == "counter" or special == "guard_break":
			var status_text := "破势" if special == "guard_break" else "破招"
			var status_color := Color("#b8dbea") if special == "guard_break" \
				else Color("#f3d487")
			var status_badge := Rect2(center + Vector2(-19, -76), Vector2(38, 18))
			draw_rect(status_badge, Color("#17211fef"), true)
			draw_rect(status_badge, status_color, false, 1.0)
			draw_string(UI.BODY_FONT, status_badge.position + Vector2(3, 13),
				status_text, HORIZONTAL_ALIGNMENT_LEFT, -1, 12, status_color)
	_draw_qinghe_jing_hong_plaque()
	_draw_qinghe_rival_heavy_plaque()


func _root_ticks_remaining(actor: Dictionary) -> int:
	return maxi(0, int(actor.get("root_until_tick", 0)) - combat_tick)


func _draw_root_status_badge(cell_origin: Vector2, tile: float) -> void:
	var wide_badge := tile >= 42.0
	var badge_width := minf(tile - 4.0, 38.0 if wide_badge else 20.0)
	var badge_y := -13.0 if cell_origin.y >= 13.0 else 2.0
	var badge := Rect2(cell_origin + Vector2(2.0, badge_y), Vector2(badge_width, 13.0))
	var accent := Color("#e5c77b")
	draw_rect(badge, Color("#142021f0"), true)
	draw_rect(badge, accent, false, 1.0)
	draw_string(UI.BODY_FONT, badge.position + Vector2(0.0, 10.0),
		"ROOT" if wide_badge else "缚", HORIZONTAL_ALIGNMENT_CENTER,
		badge_width, 10 if wide_badge else 11, accent)


func _action_delay_ticks_remaining(actor: Dictionary) -> int:
	return maxi(0, int(actor.get("action_delay_until_tick", 0)) - combat_tick)


func _draw_action_delay_badge(center: Vector2, tile: float, remaining_ticks: int) -> void:
	if remaining_ticks <= 0 or tile < 24.0:
		return
	var wide_badge := tile >= 42.0
	var badge_width := minf(tile - 4.0, 48.0 if wide_badge else 20.0)
	var badge_height := 14.0
	var badge := Rect2(center + Vector2(-badge_width * 0.5, tile * 0.5 - badge_height),
		Vector2(badge_width, badge_height))
	var accent := Color("#a8dce8")
	draw_rect(badge, Color("#142021f0"), true)
	draw_rect(badge, accent, false, 1.0)
	var status_text := "迟 %d" % remaining_ticks if wide_badge else "迟"
	draw_string(UI.BODY_FONT, badge.position + Vector2(0.0, 10.0), status_text,
		HORIZONTAL_ALIGNMENT_CENTER, badge_width, 9 if wide_badge else 10, accent)


func _draw_qinghe_jing_hong_plaque() -> void:
	# The named ultimate can be hidden behind its target in a close exchange.
	# This brief yard overlay reads action facts; it does not affect the move.
	for actor in actor_facts:
		if String(actor.get("side", "")) != "player" \
				or String(actor.get("action_skill_id", "")) != "rt.skill.qinghe_jing_hong" \
				or bool(actor.get("is_downed", false)):
			continue
		var phase := String(actor.get("action_phase", "idle"))
		if phase != "windup" and phase != "active" and phase != "recovery":
			continue
		var windup := maxi(1, int(actor.get("action_windup_ticks", 0)))
		var release_tick := int(actor.get("action_start_tick", -1)) + windup
		var release_age := combat_tick - release_tick
		if phase == "recovery" and release_age > 18:
			continue
		var alpha := clampf((18.0 - float(release_age)) / 9.0, 0.0, 1.0) \
			if phase == "recovery" else 1.0
		var panel := Rect2(Vector2(size.x - 120.0, 11.0), Vector2(108.0, 36.0))
		draw_rect(panel, Color("#121b19e8") * Color(1, 1, 1, alpha), true)
		draw_rect(panel, Color("#ddbd77") * Color(1, 1, 1, alpha), false, 1.0)
		draw_string(UI.BODY_FONT, panel.position + Vector2(8.0, 13.0),
			"清河绝式", HORIZONTAL_ALIGNMENT_LEFT, -1, 8,
			Color("#b9d0bd") * Color(1, 1, 1, alpha))
		draw_string(UI.BODY_FONT, panel.position + Vector2(8.0, 29.0),
			"惊鸿掌", HORIZONTAL_ALIGNMENT_LEFT, -1, 15,
			Color("#f4dda1") * Color(1, 1, 1, alpha))
		var progress := clampf(float(combat_tick - int(actor.get("action_start_tick", 0))) \
			/ float(windup), 0.0, 1.0)
		draw_rect(Rect2(panel.position + Vector2(1.0, 33.0),
			Vector2((panel.size.x - 2.0) * progress, 2.0)),
			Color("#e8c97a") * Color(1, 1, 1, alpha), true)
		return


func _draw_qinghe_rival_heavy_plaque() -> void:
	# Opponent's named heavy move stays readable when the fighters overlap.
	for actor in actor_facts:
		if String(actor.get("side", "")) != "enemy" \
				or String(actor.get("action_skill_id", "")) != "rt.skill.yard_ying_men" \
				or bool(actor.get("is_downed", false)):
			continue
		var phase := String(actor.get("action_phase", "idle"))
		if phase != "windup" and phase != "active" and phase != "recovery":
			continue
		var windup := maxi(1, int(actor.get("action_windup_ticks", 0)))
		var release_tick := int(actor.get("action_start_tick", -1)) + windup
		var release_age := combat_tick - release_tick
		if phase == "recovery" and release_age > 18:
			continue
		var alpha := clampf((18.0 - float(release_age)) / 9.0, 0.0, 1.0) \
			if phase == "recovery" else 1.0
		var panel := Rect2(Vector2(12.0, 11.0), Vector2(108.0, 36.0))
		draw_rect(panel, Color("#211817e8") * Color(1, 1, 1, alpha), true)
		draw_rect(panel, Color("#f2a16b") * Color(1, 1, 1, alpha), false, 1.0)
		draw_string(UI.BODY_FONT, panel.position + Vector2(8.0, 13.0),
			"对手重式", HORIZONTAL_ALIGNMENT_LEFT, -1, 8,
			Color("#f0b8a4") * Color(1, 1, 1, alpha))
		draw_string(UI.BODY_FONT, panel.position + Vector2(8.0, 29.0),
			"迎门重击", HORIZONTAL_ALIGNMENT_LEFT, -1, 15,
			Color("#ffe2bc") * Color(1, 1, 1, alpha))
		var progress := clampf(float(combat_tick - int(actor.get("action_start_tick", 0))) \
			/ float(windup), 0.0, 1.0)
		draw_rect(Rect2(panel.position + Vector2(1.0, 33.0),
			Vector2((panel.size.x - 2.0) * progress, 2.0)),
			Color("#ff9b7e") * Color(1, 1, 1, alpha), true)
		return


func _qinghe_actor_depth_less(left: Dictionary, right: Dictionary) -> bool:
	var left_y := float(left.get("foot_y", 0.0))
	var right_y := float(right.get("foot_y", 0.0))
	if not is_equal_approx(left_y, right_y):
		return left_y < right_y
	return int(left.get("order", 0)) < int(right.get("order", 0))


func _qinghe_actor_is_crowded(entry: Dictionary, draw_order: Array[Dictionary]) -> bool:
	var center: Vector2 = entry["center"]
	for other in draw_order:
		if other["order"] == entry["order"]:
			continue
		var other_center: Vector2 = other["center"]
		if absf(center.x - other_center.x) < 48.0 \
				and absf(center.y - other_center.y) < 64.0:
			return true
	return false


func _qinghe_clinch_presentation_offset(entry: Dictionary,
		draw_order: Array[Dictionary]) -> Vector2:
	# Ease close silhouettes apart, including a downed fighter at the finish.
	# Occupancy, depth, attack intent, HP and hit cues stay at their facts.
	var actor: Dictionary = entry["actor"]
	var side := String(actor.get("side", ""))
	if side != "player" and side != "enemy":
		return Vector2.ZERO
	var center: Vector2 = entry["center"]
	var weight := 0.0
	var push_sign := -1.0 if side == "player" else 1.0
	for other in draw_order:
		if other["order"] == entry["order"] \
				or String(other["actor"].get("side", "")) == side:
			continue
		var other_center: Vector2 = other["center"]
		var horizontal := clampf((64.0 - absf(center.x - other_center.x)) / 32.0, 0.0, 1.0)
		var vertical := clampf((80.0 - absf(center.y - other_center.y)) / 40.0, 0.0, 1.0)
		var proximity := horizontal * vertical
		if proximity > weight:
			weight = proximity
			if not is_equal_approx(center.x, other_center.x):
				push_sign = -1.0 if center.x < other_center.x else 1.0
	return Vector2(22.0 * push_sign * weight, 0.0)


func _draw_qinghe_contact(impact: Dictionary, cell_center: Vector2) -> void:
	var age := combat_tick - int(impact.get("tick", -1))
	if age < 0 or age >= 8:
		return
	var opacity := 1.0 - float(age) / 8.0
	var center := cell_center + Vector2(0, -11)
	var attacker_cell: Array = impact.get("attacker_cell", [])
	if attacker_cell.size() == 2:
		var incoming := _qinghe_yard_cell_center(attacker_cell) - cell_center
		if incoming.length_squared() > 0.01:
			center += incoming.normalized() * 24.0
	if bool(impact.get("guarded", false)):
		var shield := Color("#b6d8e8")
		shield.a = 0.85 * opacity
		var radius := 11.0 + float(age) * 0.5
		for segment in [
			[Vector2(-radius * 0.7, -radius * 0.8), Vector2(-radius, 1)],
			[Vector2(-radius, 1), Vector2(0, radius)],
			[Vector2(0, radius), Vector2(radius, 1)],
			[Vector2(radius, 1), Vector2(radius * 0.7, -radius * 0.8)],
		]:
			draw_line(center + segment[0], center + segment[1], shield, 2.0, true)
		return
	if int(impact.get("damage", 0)) <= 0:
		return
	var spark := Color("#ffd189") if String(impact.get("side", "")) == "player" \
		else Color("#ff9a83")
	spark.a = 0.8 * opacity
	var inner := 9.0 + float(age) * 0.7
	var outer := inner + 7.0
	for direction in [Vector2(-1, -1).normalized(), Vector2(1, -1).normalized(),
			Vector2(-1, 1).normalized(), Vector2(1, 1).normalized()]:
		draw_line(center + direction * inner, center + direction * outer, spark, 2.0, true)
	draw_arc(center, inner - 3.0, -PI * 0.7, -PI * 0.3, 8, spark, 1.0, true)
	draw_arc(center, inner - 3.0, PI * 0.3, PI * 0.7, 8, spark, 1.0, true)


func _draw_qinghe_windup_intent(actor: Dictionary) -> void:
	if bool(actor.get("is_downed", false)) \
			or String(actor.get("action_phase", "")) != "windup":
		return
	var shape := String(actor.get("action_shape", ""))
	if shape != "single_adjacent" and shape != "line_projectile":
		return
	var from: Array = actor.get("cell", [])
	if from.size() != 2:
		return
	var facing := Vector2i(int(actor.get("action_facing_x", 0)),
		int(actor.get("action_facing_y", 0)))
	if absi(facing.x) + absi(facing.y) != 1:
		return
	var length := mini(4, maxi(1, int(actor.get("action_range_cells", 1)))) \
		if shape == "line_projectile" else 1
	var source := Vector2i(int(from[0]), int(from[1]))
	var tint := Color("#78d8c4") if actor.get("side", "") == "player" else Color("#ff9b7e")
	for step in range(1, length + 1):
		var target := source + facing * step
		if target.x < 0 or target.y < 0 or target.x >= board_width or target.y >= board_height:
			break
		var center := _qinghe_yard_cell_center([target.x, target.y])
		var points := PackedVector2Array([
			center + Vector2(0, -9), center + Vector2(18, 0),
			center + Vector2(0, 9), center + Vector2(-18, 0)])
		var fill := tint
		fill.a = 0.18 if step == 1 else 0.07
		draw_colored_polygon(points, fill)
		var outline := tint
		outline.a = 0.75 if step == 1 else 0.35
		for edge in 4:
			draw_line(points[edge], points[(edge + 1) % 4], outline, 1.0, true)


func _draw_qinghe_court_cell(cell_rect: Rect2, x: int, y: int, glyph: String) -> void:
	# Existing Qinghe characters sit on a deterministic court projection. Only
	# terrain_rows controls passability; these flagstones have no rule authority.
	if glyph == "#":
		draw_rect(cell_rect, Color("#4b4540"), true)
		draw_rect(cell_rect.grow(-3.0), Color("#786b59"), true)
		draw_line(cell_rect.position + Vector2(3, 3),
			cell_rect.position + Vector2(cell_rect.size.x - 3, 3), Color("#ab9878"), 2.0)
		return
	draw_rect(cell_rect, Color("#645c51"), true)
	var paver_height := cell_rect.size.y / 3.0
	for row in range(3):
		for column in range(2):
			var edge := 2.0
			var paver := Rect2(cell_rect.position + Vector2(
				column * cell_rect.size.x * 0.5 + edge,
				row * paver_height + edge),
				Vector2(cell_rect.size.x * 0.5 - edge * 2.0, paver_height - edge * 2.0))
			var shade := (x * 17 + y * 23 + row * 11 + column * 7) % 4
			var stone := Color("#a99c83") if shade == 0 else Color("#988e7a") \
				if shade == 1 else Color("#8b8372") if shade == 2 else Color("#9d927c")
			draw_rect(paver, stone, true)
			draw_line(paver.position, paver.position + Vector2(paver.size.x, 0),
				stone.lightened(0.13), 1.0)
	if _is_escape_glyph(glyph):
		draw_rect(cell_rect.grow(-3.0), Color("#746c49a8"), false, 2.0)
		draw_string(UI.BODY_FONT, cell_rect.position + Vector2(7, cell_rect.size.y * 0.6),
			"EXIT", HORIZONTAL_ALIGNMENT_LEFT, -1, 12, Color("#fff0b5"))


func _is_escape_glyph(glyph: String) -> bool:
	return scenario_objective in ["escape", "defeat_or_escape"] and glyph == "E"


func _draw_qinghe_shadow(center: Vector2, tile: float) -> void:
	draw_circle(center + Vector2(0, tile * 0.30), tile * 0.22, Color("#342f29a0"))


func _qinghe_walking_center(actor: Dictionary, occupied_center: Vector2) -> Vector2:
	if not bool(actor.get("is_moving", false)):
		return occupied_center
	var origin: Array = actor.get("move_from", [])
	var destination: Array = actor.get("move_to", [])
	if origin.size() != 2 or destination.size() != 2 or origin != actor.get("cell", []):
		return occupied_center
	var start_tick := int(actor.get("move_start_tick", -1))
	var finish_tick := int(actor.get("move_finish_tick", -1))
	if start_tick < 0 or finish_tick <= start_tick:
		return occupied_center
	var progress := clampf(float(combat_tick - start_tick) / float(finish_tick - start_tick), 0.0, 1.0)
	return occupied_center.lerp(_qinghe_yard_cell_center(destination), progress)


func _qinghe_walk_column(actor: Dictionary) -> int:
	if bool(actor.get("is_downed", false)) or String(actor.get("action_phase", "idle")) != "idle":
		return 0
	var origin: Array = actor.get("move_from", [])
	var destination: Array = actor.get("move_to", [])
	if origin.size() != 2 or destination.size() != 2 or origin == destination:
		return 0
	var start_tick := int(actor.get("move_start_tick", -1))
	var finish_tick := int(actor.get("move_finish_tick", -1))
	if start_tick < 0 or finish_tick <= start_tick:
		return 0
	if not bool(actor.get("is_moving", false)):
		if combat_tick < finish_tick or combat_tick - finish_tick >= QINGHE_WALK_HOLD_TICKS \
				or actor.get("cell", []) != destination:
			return 0
	# Adjacent cells alternate parity, so accepted consecutive steps alternate feet.
	return 1 + posmod(int(origin[0]) + int(origin[1]), 2)


func _qinghe_action_pose_offset(actor: Dictionary) -> Vector2:
	if bool(actor.get("is_downed", false)) or bool(actor.get("is_moving", false)):
		return Vector2.ZERO
	var phase := String(actor.get("action_phase", "idle"))
	if phase != "windup" and phase != "active" and phase != "recovery":
		return Vector2.ZERO
	var direction := Vector2(float(actor.get("action_facing_x", 0)),
		float(actor.get("action_facing_y", 0)))
	if not is_equal_approx(direction.length_squared(), 1.0):
		return Vector2.ZERO
	var start_tick := int(actor.get("action_start_tick", -1))
	var windup_ticks := int(actor.get("action_windup_ticks", 0))
	var active_ticks := int(actor.get("action_active_ticks", 0))
	if start_tick < 0 or windup_ticks <= 0 or active_ticks <= 0:
		return Vector2.ZERO
	var strike_distance := 4.0 if String(actor.get("action_shape", "")) == "line_projectile" else 8.0
	if phase == "windup":
		var progress := clampf(float(combat_tick - start_tick) / float(windup_ticks), 0.0, 1.0)
		return direction * (-strike_distance * 0.5 * progress)
	if phase == "active":
		return direction * strike_distance
	var recovery_start := start_tick + windup_ticks + active_ticks
	var settle_ticks := mini(8, maxi(1, int(actor.get("action_recovery_ticks", 0))))
	var settle := clampf(float(combat_tick - recovery_start) / float(settle_ticks), 0.0, 1.0)
	return direction * (strike_distance * (1.0 - settle))


func _draw_qinghe_actor(actor: Dictionary, center: Vector2, tile: float) -> void:
	var is_player := String(actor.get("side", "")) == "player"
	var is_jingang := String(actor.get("unit_id", "")) == "world_boss_jingang"
	var pose := 0 # idle; old battle sources remain for projectile attack and down.
	var hit_age := _qinghe_recent_unblocked_hit_age(String(actor.get("unit_id", "")))
	if bool(actor.get("is_downed", false)):
		pose = 3
	elif hit_age >= 0:
		pose = 2
	else:
		var phase := String(actor.get("action_phase", "idle"))
		var release_tick := int(actor.get("action_start_tick", -1)) + int(actor.get("action_windup_ticks", 0))
		if phase == "active" or (phase == "recovery" and combat_tick >= release_tick \
				and combat_tick - release_tick < 6):
			pose = 1
	var sprite_center := center + (_qinghe_action_pose_offset(actor) if pose < 2 else Vector2.ZERO)
	if is_jingang:
		var jingang_texture: Texture2D = QINGHE_JINGANG_IDLE
		if pose == 3:
			jingang_texture = QINGHE_JINGANG_DOWN
		elif pose == 2:
			jingang_texture = QINGHE_JINGANG_HIT
		elif pose == 1:
			jingang_texture = QINGHE_JINGANG_ATTACK
		var boss_rect := Rect2(sprite_center - Vector2(16.0, 24.0), Vector2(32.0, 48.0))
		if int(actor.get("facing_x", 0)) < 0:
			draw_set_transform(sprite_center, 0.0, Vector2(-1.0, 1.0))
			draw_texture_rect(jingang_texture, Rect2(-16.0, -24.0, 32.0, 48.0), false)
			draw_set_transform(Vector2.ZERO)
		else:
			draw_texture_rect(jingang_texture, boss_rect, false)
		return
	if pose == 2:
		var hit_texture: Texture2D = QINGHE_HERO_RECOIL if is_player else QINGHE_RIVAL_RECOIL
		var hit_x := int(actor.get("facing_x", 0))
		var hit_y := int(actor.get("facing_y", 0))
		var hit_row := 2 if hit_x > 0 else 1 if hit_x < 0 else 3 if hit_y < 0 else 0
		var hit_frame := _qinghe_hit_reaction_frame(hit_age, is_player, hit_row)
		draw_texture_rect_region(hit_texture,
			Rect2(sprite_center - Vector2(40.0, 40.0), Vector2(80.0, 80.0)),
			Rect2(hit_frame * 80, hit_row * 80, 80, 80))
		return
	var action_frame := _qinghe_melee_action_frame(actor) if pose < 2 else -1
	if action_frame >= 0:
		var skill_id := String(actor.get("action_skill_id", ""))
		var action_texture: Texture2D = QINGHE_HERO_PALM if is_player else QINGHE_RIVAL_PUNCH
		if is_player and skill_id == "rt.skill.qinghe_po_gang":
			action_texture = QINGHE_HERO_HEAVY_PALM
		elif is_player and skill_id == "rt.skill.qinghe_jing_hong":
			action_texture = QINGHE_HERO_JING_HONG_PALM
		elif not is_player and skill_id == "rt.skill.yard_ying_men":
			action_texture = QINGHE_RIVAL_HEAVY_KICK
		var facing_x := int(actor.get("action_facing_x", actor.get("facing_x", 0)))
		var facing_y := int(actor.get("action_facing_y", actor.get("facing_y", 0)))
		var row := 2 if facing_x > 0 else 1 if facing_x < 0 else 3 if facing_y < 0 else 0
		draw_texture_rect_region(action_texture,
			Rect2(sprite_center - Vector2(34.0, 34.0), Vector2(68.0, 68.0)),
			Rect2(action_frame * 68, row * 68, 68, 68))
		return
	if pose == 0:
		var idle_texture: Texture2D = QINGHE_HERO if is_player else QINGHE_RIVAL
		var facing_x := int(actor.get("facing_x", 0))
		var facing_y := int(actor.get("facing_y", 0))
		var row := 2 if facing_x > 0 else 1 if facing_x < 0 else 3 if facing_y < 0 else 0
		var actor_size := minf(tile, 48.0)
		draw_texture_rect_region(idle_texture,
			Rect2(sprite_center - Vector2.ONE * actor_size * 0.5, Vector2.ONE * actor_size),
			Rect2(_qinghe_walk_column(actor) * 48, row * 48, 48, 48))
		return
	var battle_rect := Rect2(sprite_center - Vector2(16.0, 24.0), Vector2(32.0, 48.0))
	if is_player:
		var hero_texture: Texture2D = QINGHE_HERO_ATTACK if pose == 1 else QINGHE_HERO_DOWN
		draw_texture_rect(hero_texture, battle_rect, false)
	else:
		draw_texture_rect_region(QINGHE_RIVAL_BATTLE, battle_rect,
			Rect2(pose * 32, 0, 32, 48))


func _qinghe_melee_action_frame(actor: Dictionary) -> int:
	if String(actor.get("action_shape", "")) != "single_adjacent":
		return -1
	var phase := String(actor.get("action_phase", "idle"))
	var start_tick := int(actor.get("action_start_tick", -1))
	if start_tick < 0:
		return -1
	var windup := maxi(1, int(actor.get("action_windup_ticks", 0)))
	var active := maxi(1, int(actor.get("action_active_ticks", 0)))
	if phase == "windup":
		var elapsed := clampi(combat_tick - start_tick, 0, windup - 1)
		return mini(3, floori(float(elapsed * 4) / float(windup)))
	if phase == "active":
		return 4
	if phase == "recovery":
		var recovery := maxi(1, int(actor.get("action_recovery_ticks", 0)))
		var elapsed := clampi(combat_tick - start_tick - windup - active, 0, recovery - 1)
		var hold_ticks := mini(3, recovery)
		if elapsed < hold_ticks:
			return 4
		# The generated tail is inconsistent between directions. Reverse the
		# stable startup poses so every authored recovery lands on its idle pivot.
		var settle_elapsed := elapsed - hold_ticks + 1
		return clampi(4 - ceili(float(settle_elapsed * 4) /
			float(maxi(1, recovery - hold_ticks))), 0, 3)
	return -1


func _qinghe_recent_unblocked_hit_age(unit_id: String) -> int:
	var newest_age := 8
	for impact in impact_facts:
		if String(impact.get("kind", "")) == "hit" \
				and String(impact.get("target_id", "")) == unit_id \
				and int(impact.get("damage", 0)) > 0 \
				and not bool(impact.get("guarded", false)):
			var age := combat_tick - int(impact.get("tick", -1))
			if age >= 0 and age < newest_age:
				newest_age = age
	return newest_age if newest_age < 8 else -1


func _qinghe_hit_reaction_frame(age: int, is_player: bool, row: int) -> int:
	# The original PixelLab east/west hit groups have their own complete settle.
	if (is_player and row == 2) or (not is_player and row == 1):
		return mini(5, age + 2)
	# A generated east rival frame contains an unrelated blue effect; skip it.
	if not is_player and row == 2:
		return QINGHE_RECOIL_EAST_RIVAL_FRAMES[clampi(age, 0, 7)]
	# New v3 directions peak quickly, then return through stable early poses.
	return QINGHE_RECOIL_FRAMES[clampi(age, 0, 7)]


func _draw_qinghe_hp_bar(cell_origin: Vector2, tile: float, hp: int,
		hp_max: int, color: Color) -> void:
	var bar := Rect2(cell_origin + Vector2(5, 3), Vector2(tile - 10, 6))
	draw_rect(bar, Color("#1b211f"), true)
	var fraction := clampf(float(hp) / float(maxi(hp_max, 1)), 0.0, 1.0)
	if fraction > 0.0:
		draw_rect(Rect2(bar.position + Vector2.ONE, Vector2(
			maxf(0.0, (bar.size.x - 2.0) * fraction), bar.size.y - 2.0)),
			color if fraction > 0.25 else Color("#d96353"), true)
	draw_rect(bar, Color("#e5dbbc"), false, 1.0)


func _draw_wall_silhouette(cell_origin: Vector2, tile: float, gap: float,
		joins_left: bool, joins_right: bool) -> void:
	# Only the authored terrain decides solidity. These bands are a read-only visual cue.
	var cap := maxf(3.0, floorf(tile * 0.09))
	var top_y: float = floorf(tile * 0.18)
	var top_height := maxf(5.0, floorf(tile * 0.18))
	var face_height := maxf(7.0, floorf(tile * 0.28))
	var left := cell_origin.x + (0.0 if joins_left else cap)
	var right := cell_origin.x + tile + (gap if joins_right else -cap)
	var top_rect := Rect2(Vector2(left, cell_origin.y + top_y),
		Vector2(right - left, top_height))
	var face_rect := Rect2(Vector2(left, top_rect.end.y),
		Vector2(right - left, face_height))
	draw_rect(Rect2(face_rect.position + Vector2(1.0, 2.0), face_rect.size),
		Color("#312c2a"), true)
	draw_rect(face_rect, Color("#62524a"), true)
	draw_rect(top_rect, Color("#a69477"), true)
	draw_line(top_rect.position, Vector2(right, top_rect.position.y), Color("#d0ba91"), 1.0)
	draw_line(Vector2(left, top_rect.end.y), Vector2(right, top_rect.end.y),
		Color("#382f2b"), 1.0)
	if not joins_left:
		draw_rect(Rect2(Vector2(left, top_rect.position.y), Vector2(cap, top_height)),
			Color("#b3a083"), true)
		draw_line(Vector2(left, face_rect.position.y), Vector2(left, face_rect.end.y),
			Color("#302a28"), 1.0)
	if not joins_right:
		draw_rect(Rect2(Vector2(right - cap, top_rect.position.y), Vector2(cap, top_height)),
			Color("#8a7965"), true)
		draw_line(Vector2(right, face_rect.position.y), Vector2(right, face_rect.end.y),
			Color("#302a28"), 1.0)


func _draw_causeway_target_brackets(cell_origin: Vector2, tile: float) -> void:
	# Mark the authoritative target cell without sharing the circular language
	# used by windup, active, and resolved-contact cues.
	var left := cell_origin.x + 3.0
	var right := cell_origin.x + tile - 3.0
	var top := cell_origin.y + 3.0
	var bottom := cell_origin.y + tile - 3.0
	var length := minf(9.0, tile * 0.20)
	var keyline := Color("#172322")
	var bronze := Color("#e1c38a")
	for x in [left, right]:
		var inward_x := length if x == left else -length
		for y in [top, bottom]:
			var inward_y := length if y == top else -length
			draw_line(Vector2(x, y), Vector2(x + inward_x, y), keyline, 4.0, false)
			draw_line(Vector2(x, y), Vector2(x, y + inward_y), keyline, 4.0, false)
			draw_line(Vector2(x, y), Vector2(x + inward_x, y), bronze, 2.0, false)
			draw_line(Vector2(x, y), Vector2(x, y + inward_y), bronze, 2.0, false)


func _draw_causeway_melee_contact(impact: Dictionary, cell_origin: Vector2, tile: float) -> void:
	# The badge stays at the event-time cell. It marks resolved damage or guard,
	# never a live strike shape or the target's later position.
	var damage := maxi(0, int(impact.get("damage", 0)))
	var text_value := "-%d" % damage if damage > 0 else "0"
	var guarded := bool(impact.get("guarded", false))
	var accent := Color("#8ec8ed") if guarded else \
		Color("#ffd189") if String(impact.get("side", "")) == "player" else Color("#f28c7c")
	var badge_width := minf(tile - 4.0, maxf(23.0, float(text_value.length() * 7 + 11)))
	var cell: Array = impact.get("cell", [])
	var badge_position := cell_origin + Vector2(2.0, -13.0)
	if cell.size() == 2 and int(cell[1]) == 0:
		badge_position = cell_origin + Vector2(tile - badge_width - 2.0, tile - 14.0)
	var badge := Rect2(badge_position, Vector2(badge_width, 13.0))
	draw_rect(badge, Color("#1a2321eb"), true)
	draw_rect(badge, accent, false, 1.0)
	var icon_origin := badge.position + Vector2(2.0, 2.0)
	if guarded:
		draw_rect(Rect2(icon_origin, Vector2(5.0, 7.0)), accent, false, 1.0)
	else:
		draw_line(icon_origin + Vector2(0.0, 7.0), icon_origin + Vector2(5.0, 0.0),
			accent, 1.0, false)
	draw_string(UI.BODY_FONT, badge.position + Vector2(9.0, 10.0),
		text_value, HORIZONTAL_ALIGNMENT_LEFT, -1, 10, accent)


func _causeway_has_defense_result(impact: Dictionary) -> bool:
	return bool(impact.get("guarded", false)) \
		or String(impact.get("special", "")) in ["counter", "guard_break"]


func _causeway_defense_kind(impact: Dictionary) -> String:
	var special := String(impact.get("special", ""))
	if special == "guard_break" or special == "counter":
		return special
	return "precise_guard" if bool(impact.get("precise_guard", false)) else "guard"


func _draw_causeway_defense_badge(impact: Dictionary,
		cell_origin: Vector2, tile: float) -> void:
	# The badge records an already-resolved event at its frozen target cell.
	# Its short label and silhouette keep defense separate from an ordinary hit.
	var kind := _causeway_defense_kind(impact)
	var label := "破势" if kind == "guard_break" else "破招" if kind == "counter" else \
		"精防" if kind == "precise_guard" else "格挡"
	var accent := Color("#d5e8f2") if kind == "guard_break" else \
		Color("#f3d487") if kind == "counter" else \
		Color("#85e4db") if kind == "precise_guard" else Color("#8ec8ed")
	var cell: Array = impact.get("cell", [])
	var badge_y := tile - 14.0 if cell.size() == 2 and int(cell[1]) == 0 else -13.0
	var badge := Rect2(cell_origin + Vector2(2.0, badge_y), Vector2(tile - 4.0, 13.0))
	draw_rect(badge, Color("#142021f0"), true)
	draw_rect(badge, accent, false, 1.0)
	var icon := badge.position + Vector2(3.0, 2.0)
	match kind:
		"guard_break":
			draw_line(icon + Vector2(0.0, 1.0), icon + Vector2(2.0, 5.0), accent, 1.0, false)
			draw_line(icon + Vector2(2.0, 5.0), icon + Vector2(1.0, 7.0), accent, 1.0, false)
			draw_line(icon + Vector2(6.0, 0.0), icon + Vector2(4.0, 3.0), accent, 1.0, false)
			draw_line(icon + Vector2(4.0, 3.0), icon + Vector2(6.0, 7.0), accent, 1.0, false)
		"counter":
			draw_line(icon + Vector2(0.0, 7.0), icon + Vector2(7.0, 0.0), accent, 1.0, false)
			draw_line(icon + Vector2(0.0, 0.0), icon + Vector2(7.0, 7.0), accent, 1.0, false)
		"precise_guard":
			draw_colored_polygon(PackedVector2Array([icon + Vector2(3.0, 0.0),
			icon + Vector2(7.0, 4.0), icon + Vector2(3.0, 8.0),
			icon + Vector2(-1.0, 4.0)]), accent)
			draw_circle(icon + Vector2(3.0, 4.0), 1.0, Color("#142021"))
		_:
			draw_line(icon + Vector2(0.0, 0.0), icon + Vector2(7.0, 0.0), accent, 1.0, false)
			draw_line(icon + Vector2(0.0, 0.0), icon + Vector2(1.0, 7.0), accent, 1.0, false)
			draw_line(icon + Vector2(7.0, 0.0), icon + Vector2(6.0, 7.0), accent, 1.0, false)
			draw_line(icon + Vector2(1.0, 7.0), icon + Vector2(6.0, 7.0), accent, 1.0, false)
	draw_string(UI.BODY_FONT, badge.position + Vector2(13.0, 10.0),
		label, HORIZONTAL_ALIGNMENT_LEFT, 22.0, 10, accent)
	var damage := maxi(0, int(impact.get("damage", 0)))
	draw_string(UI.BODY_FONT, badge.position + Vector2(33.0, 10.0),
		"-%d" % damage if damage > 0 else "0", HORIZONTAL_ALIGNMENT_LEFT,
		badge.size.x - 34.0, 10, accent)


func _draw_causeway_defense_reaction(impact: Dictionary,
		cell_origin: Vector2, tile: float) -> void:
	# Six render frames, detached from the resolved hit; no active collision shape.
	var age := Engine.get_process_frames() - int(impact.get("reaction_frame", -1000))
	if age < 0 or age >= CAUSEWAY_CONTACT_REACTION_FRAMES:
		return
	var incoming := Vector2.ZERO
	var facing: Array = impact.get("reaction_facing", [])
	if facing.size() == 2:
		incoming = -Vector2(int(facing[0]), int(facing[1]))
	else:
		var attacker_cell: Array = impact.get("attacker_cell", [])
		var cell: Array = impact.get("cell", [])
		if attacker_cell.size() == 2 and cell.size() == 2:
			var dx := int(attacker_cell[0]) - int(cell[0])
			var dy := int(attacker_cell[1]) - int(cell[1])
			if (dx == 0) != (dy == 0):
				incoming = Vector2(signi(dx), signi(dy))
	if incoming.length_squared() < 0.9:
		return
	var cross := Vector2(-incoming.y, incoming.x)
	var center := cell_origin + Vector2(tile * 0.5, tile * 0.42) + incoming * tile * 0.18
	var opacity := 1.0 if age < 4 else 0.65 if age == 4 else 0.35
	var kind := _causeway_defense_kind(impact)
	var accent := Color("#d5e8f2") if kind == "guard_break" else \
		Color("#f3d487") if kind == "counter" else \
		Color("#85e4db") if kind == "precise_guard" else Color("#8ec8ed")
	accent.a = opacity
	var left := center + cross * 8.0
	var right := center - cross * 8.0
	var nose := center + incoming * 9.0
	var heel := center - incoming * 5.0
	match kind:
		"guard_break":
			# Two separated shield halves communicate a broken Poise defense.
			draw_line(left, nose - cross * 2.0, accent, 3.0, false)
			draw_line(left, heel + cross * 3.0, accent, 2.0, false)
			draw_line(right, nose + cross * 2.0, accent, 3.0, false)
			draw_line(right, heel - cross * 3.0, accent, 2.0, false)
		"counter":
			# Crossing angled strokes differ from the ordinary triangular hit.
			draw_line(left - incoming * 3.0, right + incoming * 7.0, accent, 3.0, false)
			draw_line(right - incoming * 3.0, left + incoming * 7.0, accent, 3.0, false)
		"precise_guard":
			draw_colored_polygon(PackedVector2Array([nose, left, heel, right]), accent)
			draw_circle(center, 3.0, Color("#214251"))
		_:
			draw_line(left, nose, accent, 3.0, false)
			draw_line(nose, right, accent, 3.0, false)
			draw_line(right, heel, accent, 2.0, false)
			draw_line(heel, left, accent, 2.0, false)


func _draw_causeway_contact_reaction(impact: Dictionary,
		cell_origin: Vector2, tile: float) -> void:
	# A six-render-frame mark beside the defender's torso, attached to the
	# resolved event cell and frozen approach; it is never an active hit shape.
	var facing: Array = impact.get("reaction_facing", [])
	if facing.size() != 2:
		return
	var heading := Vector2(int(facing[0]), int(facing[1]))
	if heading.length_squared() != 1.0:
		return
	var age := Engine.get_process_frames() - int(impact.get("reaction_frame", -1000))
	if age < 0 or age >= CAUSEWAY_CONTACT_REACTION_FRAMES:
		return
	var opacity := 1.0 if age < 4 else 0.65 if age == 4 else 0.35
	var incoming := -heading
	var cross := Vector2(-incoming.y, incoming.x)
	var center := cell_origin + Vector2(tile * 0.5, tile * 0.42) + incoming * tile * 0.18
	var reach := tile * 0.15
	var keyline := Color("#142024")
	keyline.a = 0.95 * opacity
	if bool(impact.get("guarded", false)):
		var shield := Color("#b9e8ff")
		shield.a = 0.95 * opacity
		var fill := Color("#214251")
		fill.a = 0.75 * opacity
		var shield_left := center + cross * reach - incoming * reach * 0.25
		var shield_right := center - cross * reach - incoming * reach * 0.25
		var nose := center + incoming * reach * 0.9
		var heel := center - incoming * reach * 0.65
		draw_colored_polygon(PackedVector2Array([shield_left, nose, shield_right, heel]), fill)
		draw_line(shield_left, nose, keyline, 5.0, false)
		draw_line(nose, shield_right, keyline, 5.0, false)
		draw_line(shield_right, heel, keyline, 4.0, false)
		draw_line(heel, shield_left, keyline, 4.0, false)
		draw_line(shield_left, nose, shield, 3.0, false)
		draw_line(nose, shield_right, shield, 3.0, false)
		draw_line(shield_right, heel, shield, 2.0, false)
		draw_line(heel, shield_left, shield, 2.0, false)
		return
	if int(impact.get("damage", 0)) <= 0:
		return
	var strike := Color("#ffe6ad") if String(impact.get("side", "")) == "player" \
		else Color("#ffb3a2")
	strike.a = 0.95 * opacity
	var shadow := Color("#321d1b")
	shadow.a = 0.8 * opacity
	var strike_center := cell_origin + Vector2(tile * 0.5, tile * 0.62) + incoming * tile * 0.26
	var strike_reach := tile * 0.10
	var tip := strike_center - incoming * strike_reach
	var strike_left := strike_center + incoming * strike_reach * 0.48 + cross * strike_reach * 0.78
	var strike_right := strike_center + incoming * strike_reach * 0.48 - cross * strike_reach * 0.78
	draw_colored_polygon(PackedVector2Array([tip, strike_left, strike_right]), shadow)
	draw_line(strike_left, tip, keyline, 3.0, false)
	draw_line(strike_right, tip, keyline, 3.0, false)
	draw_line(strike_left, tip, strike, 2.0, false)
	draw_line(strike_right, tip, strike, 2.0, false)
	draw_circle(tip, 2.0, strike)


func _draw_causeway_rear_active_arc(actor: Dictionary, center: Vector2, tile: float) -> void:
	# This replaces only the actor's phase-bound active ring. Resolved contact
	# marks still come from impact facts and keep their separate render lifetime.
	var facing_x := int(actor.get("action_facing_x", 0))
	var facing_y := int(actor.get("action_facing_y", 0))
	if absi(facing_x) + absi(facing_y) != 1:
		_draw_action_cue(center, tile, "active", true)
		return
	var rear := -Vector2(facing_x, facing_y)
	var rear_angle := rear.angle()
	var radius := tile * 0.36
	var sweep := PI * 0.20
	var flash := Color("#ff7770")
	draw_arc(center, radius, rear_angle - sweep, rear_angle + sweep,
		12, flash, 2.0, false)
	draw_line(center + rear * (radius + 1.0),
		center + rear * (radius + 5.0), flash, 2.0, false)


func _draw_causeway_compact_windup(actor: Dictionary, center: Vector2, tile: float) -> void:
	# Phase-bound warning shoulders keep the fighter and target corners clear.
	# The separate forward triangle still shows the locked action direction.
	var facing_x := int(actor.get("action_facing_x", 0))
	var facing_y := int(actor.get("action_facing_y", 0))
	if absi(facing_x) + absi(facing_y) != 1:
		_draw_action_cue(center, tile, "windup", true)
		return
	var heading := Vector2(facing_x, facing_y)
	var cross := Vector2(-heading.y, heading.x)
	var ink := Color("#231c2b")
	var warning := Color("#e0b9ee")
	for side in [-1.0, 1.0]:
		var shoulder: Vector2 = center + cross * side * tile * 0.34
		var tip: Vector2 = shoulder + heading * tile * 0.24
		var hook: Vector2 = tip - cross * side * tile * 0.08
		draw_line(shoulder, tip, ink, 5.0, false)
		draw_line(tip, hook, ink, 5.0, false)
		draw_line(shoulder, tip, warning, 2.0, false)
		draw_line(tip, hook, warning, 2.0, false)


func _is_group_archer_projectile(projectile: Dictionary) -> bool:
	return group_enemy_windup_lanes and String(projectile.get("owner_id", "")) == "archer" \
		and String(projectile.get("side", "")) == "enemy" \
		and absi(int(projectile.get("facing_x", 0))) \
			+ absi(int(projectile.get("facing_y", 0))) == 1


func _group_archer_projectile_center(projectile: Dictionary,
		cell_center: Vector2, tile: float, gap: float) -> Vector2:
	if not _is_group_archer_projectile(projectile):
		return cell_center
	var ticks_per_cell := int(projectile.get("ticks_per_cell", 1))
	var next_tick := int(projectile.get("next_tick", combat_tick + 1))
	if ticks_per_cell <= 1 or next_tick <= combat_tick:
		return cell_center
	# Only the projectile's encoded interval moves the image. No target or
	# future collision fact is inferred from the current firing direction.
	var interval_start := next_tick - ticks_per_cell
	var progress := clampf(float(combat_tick - interval_start) \
		/ float(ticks_per_cell), 0.0, 1.0)
	var heading := Vector2(int(projectile.get("facing_x", 0)),
		int(projectile.get("facing_y", 0)))
	return cell_center + heading * (tile + gap) * progress


func _draw_group_archer_projectile(projectile: Dictionary,
		cell_center: Vector2, tile: float, gap: float) -> void:
	var center := _group_archer_projectile_center(projectile, cell_center, tile, gap)
	var heading := Vector2(int(projectile.get("facing_x", 0)),
		int(projectile.get("facing_y", 0)))
	var cross := Vector2(-heading.y, heading.x)
	var length := clampf(tile * 0.40, 12.0, 26.0)
	var half_width := clampf(tile * 0.12, 4.0, 8.0)
	var back := center - heading * length * 0.45
	var trail_start := back - heading * minf(tile * 0.26, 16.0)
	var ink := Color("#34241c")
	var shine := Color("#ffe29c")
	draw_line(trail_start, back, ink, 5.0, false)
	draw_line(trail_start, back, Color("#f3a45f"), 2.0, false)
	var tip := center + heading * length * 0.55
	var shoulder := center + heading * length * 0.02
	var tail := center - heading * length * 0.38
	var points := PackedVector2Array([tip, shoulder + cross * half_width,
		tail + cross * half_width * 0.42, tail - cross * half_width * 0.42,
		shoulder - cross * half_width])
	draw_colored_polygon(points, shine)
	points.append(tip)
	draw_polyline(points, ink, 2.0, false)


func _draw_causeway_enemy_windup_cells(origin: Vector2, tile: float, gap: float) -> void:
	# The mark follows only the frozen attack geometry while the canonical actor
	# remains in windup. It is a pre-release lane cue, never a live hitbox.
	if tile < 24.0:
		return
	for actor in actor_facts:
		if String(actor.get("side", "")) != "enemy" \
				or bool(actor.get("is_downed", false)) \
				or String(actor.get("action_phase", "")) != "windup":
			continue
		var shape: String = String(actor.get("action_shape", ""))
		if shape != "single_adjacent" and shape != "line_projectile":
			continue
		var source_cell: Array = actor.get("cell", [])
		if source_cell.size() != 2:
			continue
		var source: Vector2i = Vector2i(int(source_cell[0]), int(source_cell[1]))
		var facing: Vector2i = Vector2i(int(actor.get("action_facing_x", 0)),
			int(actor.get("action_facing_y", 0)))
		if absi(facing.x) + absi(facing.y) != 1:
			continue
		var reach: int = mini(int(actor.get("action_range_cells", 0)),
			maxi(board_width, board_height))
		if reach <= 0:
			continue
		var windup_ticks: int = maxi(1, int(actor.get("action_windup_ticks", 0)))
		var progress: float = clampf(float(combat_tick - int(actor.get("action_start_tick", 0)))
			/ float(windup_ticks), 0.0, 1.0)
		var group_archer := group_enemy_windup_lanes \
			and String(actor.get("unit_id", "")) == "archer" and shape == "line_projectile"
		for step in range(1, reach + 1):
			var cell: Vector2i = source + facing * step
			if cell.x < 0 or cell.y < 0 or cell.x >= board_width or cell.y >= board_height:
				break
			# Projectile movement stops at the first non-walkable cell. Melee
			# rules retain their own locked-target/range check at release.
			if terrain_rows[cell.y].substr(cell.x, 1) == "#":
				if shape == "line_projectile":
					break
				continue
			var cell_origin: Vector2 = origin + Vector2(cell.x, cell.y) * (tile + gap)
			_draw_causeway_windup_cell(cell_origin, tile, shape, facing,
				progress, step, group_archer)


func _draw_causeway_windup_cell(cell_origin: Vector2, tile: float, shape: String,
		facing: Vector2i, progress: float, step: int, group_archer: bool = false) -> void:
	# A low fill and two forward rails stay visible around an occupied cell.
	# The rail silhouette also differs from the selected target's corner marks.
	var rect: Rect2 = Rect2(cell_origin + Vector2.ONE * 4.0,
		Vector2.ONE * (tile - 8.0))
	var distance_fade: float = 1.0 if step == 1 else 0.72
	var fill: Color = Color("#59452a") if group_archer else Color("#4b2824")
	fill.a = (0.10 + 0.05 * progress) * distance_fade
	draw_rect(rect, fill, true)
	var ink: Color = Color("#49331d") if group_archer else Color("#432725")
	ink.a = 0.84 * distance_fade
	var warning: Color = Color("#ffdb8a") if group_archer else \
		Color("#f3b479") if shape == "single_adjacent" else Color("#f18878")
	warning.a = (0.77 + 0.18 * progress) * distance_fade
	var heading: Vector2 = Vector2(facing.x, facing.y)
	var center: Vector2 = rect.get_center()
	var cross: Vector2 = Vector2(-heading.y, heading.x)
	var rail_reach: float = tile * (0.24 if shape == "single_adjacent" else 0.31)
	for side in [-1.0, 1.0]:
		var side_offset: Vector2 = cross * float(side) * tile * 0.39
		var back: Vector2 = center + side_offset - heading * rail_reach
		var front: Vector2 = center + side_offset + heading * rail_reach
		var barb: Vector2 = front - heading * 6.0 - cross * float(side) * 5.0
		draw_line(back, front, ink, 4.0, false)
		draw_line(back, front, warning, 2.0, false)
		draw_line(front, barb, ink, 4.0, false)
		draw_line(front, barb, warning, 2.0, false)
	# The source-facing notch marks where the announced attack enters the cell.
	var notch: Vector2 = center - heading * (tile * 0.40)
	var notch_wing: Vector2 = cross * 4.0
	draw_line(notch - notch_wing, notch, warning, 2.0, false)
	draw_line(notch + notch_wing, notch, warning, 2.0, false)
	if group_archer:
		# The amber chevron names an archer commitment, not a guaranteed hit.
		var arrow_tip: Vector2 = center + heading * tile * 0.13
		var arrow_wing: Vector2 = center - heading * tile * 0.04
		draw_line(arrow_wing + cross * tile * 0.08, arrow_tip, ink, 4.0, false)
		draw_line(arrow_wing - cross * tile * 0.08, arrow_tip, ink, 4.0, false)
		draw_line(arrow_wing + cross * tile * 0.08, arrow_tip, warning, 2.0, false)
		draw_line(arrow_wing - cross * tile * 0.08, arrow_tip, warning, 2.0, false)


func _draw_causeway_grounded_recovery(actor: Dictionary, center: Vector2, tile: float) -> void:
	# A small underfoot rail replaces the broad arc only during canonical recovery.
	# Its fill reads existing action ticks and cannot keep an actor in recovery.
	var start_tick := int(actor.get("action_start_tick", -1))
	var recovery_ticks := int(actor.get("action_recovery_ticks", 0))
	if start_tick < 0 or recovery_ticks <= 0:
		_draw_action_cue(center, tile, "recovery", true)
		return
	var recovery_start := start_tick + int(actor.get("action_windup_ticks", 0)) \
		+ int(actor.get("action_active_ticks", 0))
	var remaining := clampf(float(recovery_ticks - (combat_tick - recovery_start)) \
		/ float(recovery_ticks), 0.0, 1.0)
	var rail_origin := Vector2(floorf(center.x - tile * 0.14),
		floorf(center.y + tile * 0.38))
	var rail_width := floorf(tile * 0.36)
	draw_rect(Rect2(rail_origin, Vector2(rail_width, 4.0)), Color("#17282c"), true)
	draw_rect(Rect2(rail_origin + Vector2.ONE,
		Vector2(maxf(1.0, floorf((rail_width - 2.0) * remaining)), 2.0)),
		Color("#8fc4d4"), true)


func _draw_action_cue(center: Vector2, tile: float, phase: String, outside_sprite: bool = false) -> void:
	var radius := tile * (0.45 if outside_sprite else 0.34)
	match phase:
		"windup":
			draw_arc(center, radius, -PI * 0.85, PI * 0.65, 24,
				Color("#dca6ff"), 3.0, true)
		"active":
			var flash := Color("#ff6660")
			draw_arc(center, radius, 0.0, TAU, 32, flash, 3.0, true)
			for direction in [Vector2.UP, Vector2.RIGHT, Vector2.DOWN, Vector2.LEFT]:
				draw_line(center + direction * (radius + 1.0),
					center + direction * (radius + tile * 0.09), flash, 2.0, true)
		"recovery":
			var cooldown := Color("#7cb8d6")
			draw_arc(center, radius, -PI * 0.75, -PI * 0.25, 10, cooldown, 2.0, true)
			draw_arc(center, radius, PI * 0.25, PI * 0.75, 10, cooldown, 2.0, true)


func _draw_causeway_windup_direction(actor: Dictionary, center: Vector2, tile: float) -> void:
	# A phase-bound direction marker, not a projected hitbox or extra active frame.
	var facing_x := int(actor.get("action_facing_x", 0))
	var facing_y := int(actor.get("action_facing_y", 0))
	if absi(facing_x) + absi(facing_y) != 1:
		return
	var heading := Vector2(facing_x, facing_y)
	var cross := Vector2(-heading.y, heading.x)
	var tip := center + heading * tile * 0.46
	var base := center + heading * tile * 0.31
	var wing := cross * tile * 0.09
	draw_colored_polygon(PackedVector2Array([tip, base + wing, base - wing]),
		Color("#261d2e"))
	draw_line(base + wing * 0.65, tip - heading * 1.0, Color("#f1c9ff"), 2.0, true)
	draw_line(base - wing * 0.65, tip - heading * 1.0, Color("#f1c9ff"), 2.0, true)


func _draw_causeway_bolt_active_cue(actor: Dictionary, center: Vector2, tile: float) -> void:
	# Keep the one-tick phase visible behind the authored release, away from the
	# projectile and sword on the facing side. This reads existing action facts.
	var heading := Vector2(int(actor.get("action_facing_x", actor.get("facing_x", 1))),
		int(actor.get("action_facing_y", actor.get("facing_y", 0))))
	if heading == Vector2.ZERO:
		heading = Vector2.RIGHT
	heading = heading.normalized()
	var rear_angle := (-heading).angle()
	var radius := tile * 0.45
	var flash := Color("#ff6660")
	draw_arc(center, radius, rear_angle - PI * 0.5, rear_angle + PI * 0.5,
		20, flash, 3.0, true)
	draw_line(center - heading * (radius + 1.0),
		center - heading * (radius + tile * 0.09), flash, 2.0, true)


func _causeway_bolt_frame(actor: Dictionary) -> int:
	if not causeway_bolt_action_preview \
			or String(actor.get("unit_id", "")) != "hero" \
			or String(actor.get("action_skill_id", "")) != "rt.skill.causeway_bolt":
		return -1
	var phase := String(actor.get("action_phase", ""))
	var start_tick := int(actor.get("action_start_tick", -1))
	var windup_ticks := int(actor.get("action_windup_ticks", 0))
	var active_ticks := int(actor.get("action_active_ticks", 0))
	var recovery_ticks := int(actor.get("action_recovery_ticks", 0))
	var elapsed := combat_tick - start_tick
	if start_tick < 0 or elapsed < 0:
		return -1
	match phase:
		"windup":
			if windup_ticks <= 0:
				return -1
			return clampi(int(float(elapsed) * 4.0 / float(windup_ticks)), 0, 3)
		"active":
			return 4
		"recovery":
			if recovery_ticks <= 0:
				return -1
			var recovery_elapsed := elapsed - windup_ticks - active_ticks
			# Reversing the original poses supplies a preview return to the exact idle frame.
			return clampi(4 - int(float(recovery_elapsed) * 5.0 / float(recovery_ticks)), 0, 4)
	return -1


func _causeway_showcase_hero_texture(actor: Dictionary, direction_index: int) -> Texture2D:
	if not causeway_showcase_hero_motion_preview \
			or String(actor.get("unit_id", "")) != "hero" \
			or bool(actor.get("is_downed", false)) \
			or direction_index != 2 \
			or int(actor.get("action_facing_x", 0)) != 1 \
			or int(actor.get("action_facing_y", 0)) != 0:
		return null
	var frames: Array = []
	var sweep := false
	match String(actor.get("action_skill_id", "")):
		"rt.skill.causeway_piercing_bolt":
			frames = CAUSEWAY_HERO_PIERCING_BOLT_EAST
		"rt.skill.causeway_sweeping_cut":
			frames = CAUSEWAY_HERO_SWEEPING_CUT_EAST
			sweep = true
		_:
			return null
	var phase := String(actor.get("action_phase", ""))
	var start_tick := int(actor.get("action_start_tick", -1))
	if start_tick < 0 or combat_tick < start_tick:
		return null
	var windup_ticks := int(actor.get("action_windup_ticks", 0))
	var active_ticks := int(actor.get("action_active_ticks", 0))
	var recovery_ticks := int(actor.get("action_recovery_ticks", 0))
	match phase:
		"windup":
			if windup_ticks <= 0:
				return null
			var elapsed := clampi(combat_tick - start_tick, 0, windup_ticks - 1)
			return frames[clampi(int(float(elapsed) * 4.0 / float(windup_ticks)), 0, 3)]
		"active":
			if active_ticks <= 0:
				return null
			if sweep:
				var elapsed := clampi(combat_tick - start_tick - windup_ticks, 0,
					active_ticks - 1)
				return frames[4 + clampi(int(float(elapsed + 1) * 2.0 / float(active_ticks)),
					0, 1)]
			return frames[4]
		"recovery":
			if recovery_ticks <= 0:
				return null
			var elapsed := clampi(combat_tick - start_tick - windup_ticks - active_ticks,
				0, recovery_ticks - 1)
			if sweep:
				return frames[6 + clampi(int(float(elapsed) * 3.0 / float(recovery_ticks)),
					0, 2)]
			# Piercing frame 6 holds the release pose during recovery; it is not a hitbox.
			return frames[5 + clampi(int(float(elapsed) * 4.0 / float(recovery_ticks)), 0, 3)]
	return null


func _causeway_guard_west_thrust_texture(actor: Dictionary, direction_index: int) -> Texture2D:
	if not causeway_guard_west_thrust_preview \
			or String(actor.get("unit_id", "")) != "bridge_guard" \
			or bool(actor.get("is_downed", false)) \
			or direction_index != 6 \
			or int(actor.get("action_facing_x", 0)) != -1 \
			or int(actor.get("action_facing_y", 0)) != 0 \
			or String(actor.get("action_shape", "")) != "single_adjacent":
		return null
	var phase := String(actor.get("action_phase", ""))
	var start_tick := int(actor.get("action_start_tick", -1))
	if start_tick < 0 or combat_tick < start_tick:
		return null
	var windup_ticks := int(actor.get("action_windup_ticks", 0))
	var active_ticks := int(actor.get("action_active_ticks", 0))
	var recovery_ticks := int(actor.get("action_recovery_ticks", 0))
	match phase:
		"windup":
			if windup_ticks <= 0:
				return null
			# Source frames 0–2 total 320 ms; sample their centers against the
			# canonical windup duration without advancing the combat clock.
			var windup_elapsed := clampi(combat_tick - start_tick, 0, windup_ticks - 1)
			var windup_source_ms := (float(windup_elapsed) + 0.5) * 320.0 / float(windup_ticks)
			return CAUSEWAY_GUARD_WEST_THRUST[0] if windup_source_ms < 120.0 else \
				CAUSEWAY_GUARD_WEST_THRUST[1] if windup_source_ms < 220.0 else \
				CAUSEWAY_GUARD_WEST_THRUST[2]
		"active":
			if active_ticks <= 0:
				return null
			# Frames 3 and 4 share the same contact pixels (60 + 90 ms).
			var active_elapsed := clampi(combat_tick - start_tick - windup_ticks, 0,
				active_ticks - 1)
			var active_source_ms := (float(active_elapsed) + 0.5) * 150.0 / float(active_ticks)
			return CAUSEWAY_GUARD_WEST_THRUST[3] if active_source_ms < 60.0 else \
				CAUSEWAY_GUARD_WEST_THRUST[4]
		"recovery":
			if recovery_ticks <= 0:
				return null
			# Source frames 5–7 total 320 ms and settle onto the accepted idle.
			var recovery_elapsed := clampi(combat_tick - start_tick - windup_ticks - active_ticks,
				0, recovery_ticks - 1)
			var recovery_source_ms := (float(recovery_elapsed) + 0.5) * 320.0 / float(recovery_ticks)
			return CAUSEWAY_GUARD_WEST_THRUST[5] if recovery_source_ms < 100.0 else \
				CAUSEWAY_GUARD_WEST_THRUST[6] if recovery_source_ms < 200.0 else \
				CAUSEWAY_GUARD_WEST_THRUST[7]
	return null


func _causeway_bolt_recovery_texture(actor: Dictionary, direction_index: int) -> Texture2D:
	if not causeway_bolt_recovery_preview \
			or String(actor.get("unit_id", "")) != "hero" \
			or String(actor.get("action_skill_id", "")) != "rt.skill.causeway_bolt" \
			or direction_index % 2 != 0:
		return null
	if direction_index == 0:
		return _causeway_south_bolt_texture(actor)
	if direction_index == 4:
		return _causeway_north_bolt_texture(actor)
	var start_frames: Array = CAUSEWAY_HERO_BOLT_WEST_START if direction_index == 6 \
		else CAUSEWAY_HERO_BOLT_RECOVERY_START
	var end_frames: Array = CAUSEWAY_HERO_BOLT_WEST_END if direction_index == 6 \
		else CAUSEWAY_HERO_BOLT_RECOVERY_END
	var phase := String(actor.get("action_phase", ""))
	var start_tick := int(actor.get("action_start_tick", -1))
	var windup_ticks := int(actor.get("action_windup_ticks", 0))
	var active_ticks := int(actor.get("action_active_ticks", 0))
	var recovery_ticks := int(actor.get("action_recovery_ticks", 0))
	var elapsed := combat_tick - start_tick
	if start_tick < 0 or elapsed < 0:
		return null
	match phase:
		"windup":
			if windup_ticks > 0:
				var frame := clampi(int(float(elapsed) * 7.0 / float(windup_ticks)), 0, 6)
				return start_frames[frame]
		"active":
			return start_frames[7]
		"recovery":
			if recovery_ticks > 0:
				var recovery_elapsed := elapsed - windup_ticks - active_ticks
				var frame := clampi(int(float(recovery_elapsed) * 5.0 / float(recovery_ticks)), 0, 4)
				return end_frames[frame]
	return null


func _causeway_north_bolt_texture(actor: Dictionary) -> Texture2D:
	var phase := String(actor.get("action_phase", ""))
	var start_tick := int(actor.get("action_start_tick", -1))
	var windup_ticks := int(actor.get("action_windup_ticks", 0))
	var active_ticks := int(actor.get("action_active_ticks", 0))
	var recovery_ticks := int(actor.get("action_recovery_ticks", 0))
	var elapsed := combat_tick - start_tick
	if start_tick < 0 or elapsed < 0:
		return null
	match phase:
		"windup":
			if windup_ticks > 0:
				var frame := clampi(int(float(elapsed) * 4.0 / float(windup_ticks)), 0, 3)
				return CAUSEWAY_HERO_BOLT_NORTH[frame]
		"active":
			return CAUSEWAY_HERO_BOLT_NORTH[4]
		"recovery":
			if recovery_ticks > 0:
				var recovery_elapsed := elapsed - windup_ticks - active_ticks
				var frame := clampi(int(float(recovery_elapsed) * 4.0 / float(recovery_ticks)), 0, 3)
				return CAUSEWAY_HERO_BOLT_NORTH[frame + 5]
	return null


func _causeway_south_bolt_texture(actor: Dictionary) -> Texture2D:
	var phase := String(actor.get("action_phase", ""))
	var start_tick := int(actor.get("action_start_tick", -1))
	var windup_ticks := int(actor.get("action_windup_ticks", 0))
	var active_ticks := int(actor.get("action_active_ticks", 0))
	var recovery_ticks := int(actor.get("action_recovery_ticks", 0))
	var elapsed := combat_tick - start_tick
	if start_tick < 0 or elapsed < 0:
		return null
	match phase:
		"windup":
			if windup_ticks > 0:
				var frame := clampi(int(float(elapsed) * 3.0 / float(windup_ticks)), 0, 2)
				return CAUSEWAY_HERO_BOLT_SOUTH[frame]
		"active":
			return CAUSEWAY_HERO_BOLT_SOUTH[3]
		"recovery":
			if recovery_ticks > 0:
				var recovery_elapsed := elapsed - windup_ticks - active_ticks
				var frame := clampi(int(float(recovery_elapsed) * 3.0 / float(recovery_ticks)), 0, 2)
				return CAUSEWAY_HERO_BOLT_SOUTH[frame + 4]
	return null


func _draw_causeway_bolt_release(actor: Dictionary, origin: Vector2,
		tile: float, gap: float) -> void:
	var direction_index := _direction_index(int(actor.get("facing_x", 0)),
		int(actor.get("facing_y", 0)), 2)
	if String(actor.get("unit_id", "")) != "hero" \
			or String(actor.get("action_skill_id", "")) != "rt.skill.causeway_bolt" \
			or direction_index % 2 != 0:
		return
	var start_tick := int(actor.get("action_start_tick", -1))
	var windup_ticks := int(actor.get("action_windup_ticks", 0))
	var active_ticks := int(actor.get("action_active_ticks", 0))
	var release_age := combat_tick - start_tick - windup_ticks
	if start_tick < 0 or active_ticks <= 0 \
			or release_age < 0 or release_age >= CAUSEWAY_BOLT_RELEASE_HOLD_TICKS:
		return
	var phase := String(actor.get("action_phase", ""))
	if phase != "active" and phase != "recovery":
		return
	var cell: Array = actor.get("cell", [])
	if cell.size() != 2:
		return
	var center := origin + Vector2(int(cell[0]), int(cell[1])) * (tile + gap) \
		+ Vector2.ONE * tile * 0.5
	var heading := Vector2.DOWN if direction_index == 0 else \
		Vector2.RIGHT if direction_index == 2 else \
		Vector2.UP if direction_index == 4 else Vector2.LEFT
	var perpendicular := Vector2(-heading.y, heading.x)
	var tip := center + heading * tile * 0.52
	var wing_a := tip - heading * 7.0 + perpendicular * 5.0
	var wing_b := tip - heading * 7.0 - perpendicular * 5.0
	var tail_start := tip - heading * 13.0
	var tail_end := tip - heading * 6.0
	var fade := 1.0 - float(release_age) / float(CAUSEWAY_BOLT_RELEASE_HOLD_TICKS)
	var backing := Color(0.04, 0.12, 0.11, fade * 0.82)
	var edge := Color(0.45, 0.96, 0.87, fade)
	for segment in [[wing_a, tip], [wing_b, tip], [tail_start, tail_end]]:
		draw_line(segment[0], segment[1], backing, 4.0, true)
		draw_line(segment[0], segment[1], edge, 2.0, true)


func _causeway_walk_cycle_texture(actor: Dictionary, direction_index: int) -> Texture2D:
	if not causeway_walk_cycle_preview or bool(actor.get("is_downed", false)):
		return null
	var actor_id := String(actor.get("unit_id", ""))
	var actor_name := ""
	match actor_id:
		"hero":
			actor_name = "hero"
		"bridge_guard":
			actor_name = "guard"
	if actor_name.is_empty():
		return null
	var previous: Dictionary = _walk_cycle_by_actor.get(actor_id, {})
	var frame := 0
	if bool(actor.get("is_moving", false)):
		var start_tick := int(actor.get("move_start_tick", -1))
		if previous.is_empty() or int(previous.get("start_tick", -1)) != start_tick:
			return null
		frame = int(previous.get("frame", 0))
	else:
		var finish_tick := int(previous.get("finish_tick", -1))
		if previous.is_empty() or String(actor.get("action_phase", "idle")) != "idle" \
				or combat_tick < finish_tick \
				or combat_tick - finish_tick >= CAUSEWAY_WALK_HOLD_TICKS \
				or direction_index != int(previous.get("direction_index", -1)) \
				or actor.get("cell", []) != previous.get("destination", []):
			return null
		frame = int(previous.get("frame", 0))
		direction_index = int(previous.get("direction_index", direction_index))
	var key := "%s/%s/frame_%03d.png" % [actor_name,
		CAUSEWAY_WALK_DIRECTIONS[direction_index], frame]
	if not _causeway_walk_cache.has(key):
		_causeway_walk_cache[key] = load("res://labs/combat_rt_lab/assets/rt18_causeway/walk_source/" + key)
	return _causeway_walk_cache[key] as Texture2D


func _update_causeway_walk_cycle(actor: Dictionary) -> void:
	if not bool(actor.get("is_moving", false)) or bool(actor.get("is_downed", false)):
		return
	var actor_id := String(actor.get("unit_id", ""))
	if actor_id != "hero" and actor_id != "bridge_guard":
		return
	var start_tick := int(actor.get("move_start_tick", -1))
	var finish_tick := int(actor.get("move_finish_tick", -1))
	if start_tick < 0 or finish_tick <= start_tick:
		return
	var direction_index := _direction_index(int(actor.get("facing_x", 0)),
		int(actor.get("facing_y", 0)), 2 if actor_id == "hero" else 6)
	var previous: Dictionary = _walk_cycle_by_actor.get(actor_id, {})
	if int(previous.get("start_tick", -1)) == start_tick:
		return
	# One pose per canonical step; consecutive same-direction steps advance
	# the cycle, while turning or a long gap restarts at frame zero.
	var frame := 0
	if not previous.is_empty() and start_tick > int(previous.get("start_tick", -1)) \
			and start_tick - int(previous.get("finish_tick", -1)) <= 4 \
			and int(previous.get("direction_index", -1)) == direction_index:
		frame = (int(previous.get("frame", 0)) + 1) % 4
	_walk_cycle_by_actor[actor_id] = {"start_tick": start_tick,
		"finish_tick": finish_tick, "direction_index": direction_index,
		"destination": actor.get("move_to", []), "frame": frame}


func _direction_index(facing_x: int, facing_y: int, default_index: int) -> int:
	if facing_y > 0:
		if facing_x > 0:
			return 1
		if facing_x < 0:
			return 7
		return 0
	if facing_y < 0:
		if facing_x > 0:
			return 3
		if facing_x < 0:
			return 5
		return 4
	if facing_x > 0:
		return 2
	if facing_x < 0:
		return 6
	return default_index
