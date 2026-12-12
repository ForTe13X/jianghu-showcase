class_name SkeletonBattleReplay
extends RefCounted
## BattleReport + EncounterSetup -> versioned, fail-closed presentation replay.
##
## This is a skeleton-private derived projection.  It never resolves combat, never reads
## final_state as a public outcome, never mutates state, and never consumes RNG.  The screen
## may animate the fixed-shape beats but must not infer movement cells, damage, or deaths.

const SCHEMA_VERSION: int = 1
const REPORT_KEYS: PackedStringArray = [
	"schema_version", "encounter_id", "topology_id", "seed", "result", "turns",
	"objective_result", "final_state_hash", "summary", "outcome", "events", "final_state",
]
const OUTCOME_KEYS: PackedStringArray = [
	"schema_version", "result", "objective_result", "turns", "units", "casualties", "kills",
]
const OUTCOME_UNIT_KEYS: PackedStringArray = [
	"id", "side", "character_id", "alive", "onfield", "hp", "hp_start", "hp_max",
	"hp_lost", "qi", "qi_max", "statuses", "escaped", "killed_by",
]
const EVENT_TYPES: PackedStringArray = [
	"turn_start", "decision", "hit", "miss", "damage", "death", "shield",
	"status_applied", "status_resisted", "status_removed", "damage_immune",
	"reflect_damage", "status_tick", "status_expired", "status_dot", "stunned",
	"passive", "reaction_charge_spent", "escape_progress", "escape", "reinforce",
	"move", "idle", "buff_used", "result",
]
const RESULTS: PackedStringArray = ["win", "lose", "escape", "timeout"]
const BEAT_KEYS: PackedStringArray = [
	"seq", "turn", "kind", "actor_id", "target_id", "skill_id", "amount", "text",
	"source_event_refs", "unit_updates", "position_updates",
]
const UPDATE_KEYS: PackedStringArray = ["unit_id", "hp_after", "gesture"]
const POSITION_UPDATE_KEYS: PackedStringArray = ["unit_id", "zone", "cell"]
const TOP_BREAKDOWN: int = 2
const SPATIAL_REPORT_VERSION: int = 3
const SPATIAL_ARENA_VERSION: int = 2
const SPATIAL_TYPES: PackedStringArray = [
	"deploy", "path", "move", "reinforce", "obstacle_use", "contact", "technique", "obstacle_effect",
]
const ADMITTED_ANIMATION_CUES: PackedStringArray = [
	"basic_attack", "fist_sweeping_arc", "palm_cold_wave", "hidden_knife_flight",
	"blade_wind_cleave", "blade_pudao_chop", "fist_thunder_pulse",
	"blade_thunder_strike",
]
const SPATIAL_BEAT_KEYS: PackedStringArray = [
	"seq", "turn", "kind", "actor_id", "target_id", "skill_id", "amount", "text",
	"source_event_refs", "unit_updates", "position_updates", "animation_cue",
	"planned_positions", "obstacle_key", "use_kind",
]
const DEPLOY_KEYS: PackedStringArray = [
	"seq", "turn", "type", "unit_id", "side", "position", "deployment_band_index",
]
const PATH_KEYS: PackedStringArray = [
	"seq", "turn", "type", "decision_event_seq", "decision_kind", "actor", "target_id",
	"intended_action_kind", "from", "goal_position", "planned_positions", "executed_positions",
	"total_cost", "executed_cost", "steps", "executed_steps", "obstacle_refs_avoided",
	"planned_obstacle_use",
]
const MOVE_V3_KEYS: PackedStringArray = [
	"seq", "turn", "type", "movement_schema_version", "decision_event_seq", "actor",
	"from_zone", "from_cell", "to_zone", "to_cell", "path_event_seq",
]
const REINFORCE_V3_KEYS: PackedStringArray = [
	"seq", "turn", "type", "actor", "wave", "zone", "position",
]
const IDLE_V3_KEYS: PackedStringArray = ["seq", "turn", "type", "actor"]
const PASSIVE_V3_KEYS: PackedStringArray = [
	"seq", "turn", "type", "actor", "passive", "event", "fired",
]
const REACTION_CHARGE_V3_KEYS: PackedStringArray = [
	"seq", "turn", "type", "actor", "passive",
]
const DECISION_V3_KEYS: PackedStringArray = [
	"seq", "turn", "type", "actor", "source", "row_id", "slot_index", "skill_id",
	"target_rule", "target_ids", "rule_fire",
]
const DECISION_TRACE_KEYS: PackedStringArray = [
	"row_id", "slot_index", "skill_id", "target_rule", "outcome", "reason", "detail",
]
const OBSTACLE_USE_KEYS: PackedStringArray = [
	"seq", "turn", "type", "actor", "obstacle_key", "use_kind", "use_cell", "reason",
	"source_event_seq",
]
const CONTACT_KEYS: PackedStringArray = [
	"seq", "turn", "type", "decision_event_seq", "actor", "target", "actor_position",
	"target_position", "range", "reason", "prior_contact_event_seq",
]
const TECHNIQUE_KEYS: PackedStringArray = [
	"seq", "turn", "type", "decision_event_seq", "actor", "action_kind", "skill_id",
	"target_ids", "contact_event_seqs", "animation_cue",
]
const OBSTACLE_EFFECT_KEYS: PackedStringArray = [
	"seq", "turn", "type", "decision_event_seq", "technique_event_seq", "actor", "target",
	"beneficiary", "obstacle_key", "use_kind", "position", "obstacle_use_event_seq", "field",
	"base", "modifier", "result",
]


static func project(report: Dictionary, source: Variant) -> Variant:
	if _is_int(report.get("schema_version")) and int(report["schema_version"]) == SPATIAL_REPORT_VERSION:
		if source is not TacticalMapSpec:
			return _fail("BattleReport v3 requires TacticalMapSpec v2")
		return _project_spatial(report, source as TacticalMapSpec)
	if source is not EncounterSetup:
		return _fail("BattleReport v2 requires EncounterSetup")
	var setup: EncounterSetup = source
	if setup == null:
		return _fail("setup is required")
	if not _exact(report, REPORT_KEYS):
		return _fail("BattleReport top-level keys do not match schema v1")
	if not _is_int(report["schema_version"]) or int(report["schema_version"]) != BattleSim.REPORT_SCHEMA_VERSION:
		return _fail("BattleReport schema_version is incompatible")
	if not _is_nonempty_string(report["encounter_id"]) or String(report["encounter_id"]) != setup.id:
		return _fail("BattleReport encounter_id does not match setup")
	if not _is_nonempty_string(report["topology_id"]) or String(report["topology_id"]) != setup.topology_id:
		return _fail("BattleReport topology_id does not match setup")
	if not _is_int(report["seed"]) or not _is_int(report["turns"]):
		return _fail("BattleReport seed/turns must be integers")
	if not _is_nonempty_string(report["result"]) or not RESULTS.has(String(report["result"])):
		return _fail("BattleReport result is invalid")
	if typeof(report["objective_result"]) != TYPE_STRING or not _is_nonempty_string(report["final_state_hash"]):
		return _fail("BattleReport objective_result/final_state_hash is invalid")
	if typeof(report["summary"]) != TYPE_DICTIONARY or typeof(report["final_state"]) != TYPE_DICTIONARY:
		return _fail("BattleReport summary/final_state must be dictionaries")
	if typeof(report["outcome"]) != TYPE_DICTIONARY or typeof(report["events"]) != TYPE_ARRAY:
		return _fail("BattleReport outcome/events have invalid types")

	var outcome: Dictionary = report["outcome"]
	var prepared: Variant = _prepare_units(outcome, setup, report)
	if prepared == null:
		return null
	var prep: Dictionary = prepared
	var arena := BattleAssembler.load_arena(setup.topology_id)
	if arena == null:
		return _fail("BattleReport topology arena is unavailable")
	var replayed: Variant = _project_events(report["events"], prep["ledger"], prep["hp_max"], prep["outcomes"],
		String(report["result"]), prep["units"], arena)
	if replayed == null:
		return null
	var beats: Array = replayed
	if not _reconcile_final_positions(report["final_state"], prep["units"]):
		return null
	for beat_v in beats:
		if not _exact(beat_v as Dictionary, BEAT_KEYS):
			return _fail("internal beat shape drift")
		for update_v in (beat_v as Dictionary)["unit_updates"]:
			if typeof(update_v) != TYPE_DICTIONARY or not _exact(update_v as Dictionary, UPDATE_KEYS):
				return _fail("internal unit update shape drift")
		for position_v in (beat_v as Dictionary)["position_updates"]:
			if typeof(position_v) != TYPE_DICTIONARY or not _exact(position_v as Dictionary, POSITION_UPDATE_KEYS):
				return _fail("internal position update shape drift")
	return {
		"schema_version": SCHEMA_VERSION,
		"source": {
			"report_schema_version": int(report["schema_version"]),
			"encounter_id": String(report["encounter_id"]),
			"topology_id": String(report["topology_id"]),
			"seed": int(report["seed"]),
			"final_state_hash": String(report["final_state_hash"]),
		},
		"units": prep["units"],
		"beats": beats,
	}


static func _project_spatial(report: Dictionary, arena: TacticalMapSpec) -> Variant:
	if arena == null or arena.schema_version != SPATIAL_ARENA_VERSION:
		return _fail("BattleReport v3 requires TacticalMapSpec v2")
	if not _exact(report, REPORT_KEYS):
		return _fail("BattleReport v3 top-level keys do not match schema")
	if not _is_nonempty_string(report["topology_id"]) or String(report["topology_id"]) != arena.id:
		return _fail("BattleReport v3 topology_id does not match arena")
	if not _is_nonempty_string(report["encounter_id"]) or not _is_int(report["seed"]) \
			or not _is_int(report["turns"]):
		return _fail("BattleReport v3 identity/seed/turns are invalid")
	if not _is_nonempty_string(report["result"]) or not RESULTS.has(String(report["result"])):
		return _fail("BattleReport v3 result is invalid")
	if typeof(report["objective_result"]) != TYPE_STRING or not _is_nonempty_string(report["final_state_hash"]):
		return _fail("BattleReport v3 objective_result/final_state_hash is invalid")
	if typeof(report["summary"]) != TYPE_DICTIONARY or typeof(report["final_state"]) != TYPE_DICTIONARY \
			or typeof(report["outcome"]) != TYPE_DICTIONARY or typeof(report["events"]) != TYPE_ARRAY:
		return _fail("BattleReport v3 dictionaries/events are invalid")
	var prepared_v: Variant = _prepare_spatial_units(report["outcome"], report)
	if prepared_v == null:
		return null
	var prepared: Dictionary = prepared_v
	var checked_v: Variant = _validate_spatial_events(report["events"], prepared["units"],
			prepared["hp_start"], prepared["outcome_onfield"], arena)
	if checked_v == null:
		return null
	if not _spatial_outcome_matches_final(report):
		return _fail("BattleReport v3 outcome/final-state consequence mismatch")
	var checked: Dictionary = checked_v
	var normal_beats_v: Variant = _project_events(checked["normal_events"], prepared["ledger"],
			prepared["hp_max"], prepared["outcomes"], String(report["result"]), prepared["units"], arena)
	if normal_beats_v == null:
		return null
	var beats: Array = checked["beats"]
	var event_map: Array = checked["normal_event_map"]
	for raw_beat_v in normal_beats_v:
		var normal_beat: Dictionary = (raw_beat_v as Dictionary).duplicate(true)
		var mapped_refs: Array = []
		for filtered_ref_v in normal_beat["source_event_refs"]:
			var filtered_ref := int(filtered_ref_v)
			if filtered_ref < 0 or filtered_ref >= event_map.size():
				return _fail("internal v3 normal event reference drift")
			mapped_refs.append(int(event_map[filtered_ref]))
		normal_beat["source_event_refs"] = mapped_refs
		_upgrade_spatial_beat(normal_beat)
		beats.append(normal_beat)
	beats.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return _beat_first_ref(a) < _beat_first_ref(b))
	for index in range(beats.size()):
		(beats[index] as Dictionary)["seq"] = index
		if not _exact(beats[index], SPATIAL_BEAT_KEYS):
			return _fail("internal v3 beat shape drift")
	if not _reconcile_final_positions(report["final_state"], prepared["units"]):
		return null
	return {
		"schema_version": SCHEMA_VERSION,
		"source": {
			"report_schema_version": SPATIAL_REPORT_VERSION,
			"encounter_id": String(report["encounter_id"]),
			"topology_id": String(report["topology_id"]),
			"seed": int(report["seed"]),
			"final_state_hash": String(report["final_state_hash"]),
		},
		"units": prepared["units"],
		"beats": beats,
	}


static func _prepare_spatial_units(outcome: Dictionary, report: Dictionary) -> Variant:
	if not _exact(outcome, OUTCOME_KEYS):
		return _fail("BattleReport v3 outcome keys do not match schema")
	if not _is_int(outcome["schema_version"]) or int(outcome["schema_version"]) != BattleSim.OUTCOME_SCHEMA_VERSION:
		return _fail("BattleReport v3 outcome schema_version is incompatible")
	if String(outcome["result"]) != String(report["result"]) \
			or String(outcome["objective_result"]) != String(report["objective_result"]) \
			or not _is_int(outcome["turns"]) or int(outcome["turns"]) != int(report["turns"]):
		return _fail("BattleReport v3 and outcome metadata disagree")
	if typeof(outcome["units"]) != TYPE_ARRAY or typeof(outcome["casualties"]) != TYPE_DICTIONARY \
			or typeof(outcome["kills"]) != TYPE_DICTIONARY:
		return _fail("BattleReport v3 outcome collections are invalid")
	var seen: Dictionary = {}
	var units: Array = []
	var ledger: Dictionary = {}
	var hp_start: Dictionary = {}
	var hp_max: Dictionary = {}
	var outcomes: Dictionary = {}
	var outcome_onfield: Dictionary = {}
	for raw_v in outcome["units"]:
		if typeof(raw_v) != TYPE_DICTIONARY:
			return _fail("BattleReport v3 outcome unit must be a dictionary")
		var raw: Dictionary = raw_v
		if not _exact(raw, OUTCOME_UNIT_KEYS):
			return _fail("BattleReport v3 outcome unit keys do not match schema")
		var uid := String(raw.get("id", ""))
		var side := String(raw.get("side", ""))
		if uid.is_empty() or seen.has(uid) or not ["player", "enemy"].has(side):
			return _fail("BattleReport v3 outcome unit identity is invalid")
		for key in ["hp", "hp_start", "hp_max"]:
			if not _is_int(raw.get(key)):
				return _fail("BattleReport v3 outcome hp fields must be integers")
		for key in ["alive", "onfield", "escaped"]:
			if typeof(raw.get(key)) != TYPE_BOOL:
				return _fail("BattleReport v3 outcome life-cycle fields must be booleans")
		if int(raw["hp_start"]) < 0 or int(raw["hp_max"]) <= 0:
			return _fail("BattleReport v3 outcome hp bounds are invalid")
		seen[uid] = true
		ledger[uid] = int(raw["hp_start"])
		hp_start[uid] = int(raw["hp_start"])
		hp_max[uid] = int(raw["hp_max"])
		outcomes[uid] = maxi(int(raw["hp"]), 0)
		outcome_onfield[uid] = bool(raw["onfield"])
		units.append({"unit_id": uid, "character_id": String(raw.get("character_id", "")),
			"side": side, "zone": "", "cell": [], "wave": 0,
			"hp_start": int(raw["hp_start"]), "hp_max": int(raw["hp_max"])})
	return {"units": units, "ledger": ledger, "hp_start": hp_start,
		"hp_max": hp_max, "outcomes": outcomes, "outcome_onfield": outcome_onfield}


static func _validate_spatial_events(events: Array, units: Array, hp_start: Dictionary,
		outcome_onfield: Dictionary, arena: TacticalMapSpec) -> Variant:
	var beats: Array = []
	var normal_events: Array = []
	var normal_event_map: Array = []
	var unit_by_id: Dictionary = {}
	var unit_rank: Dictionary = {}
	var positions: Dictionary = {}
	var initialized: Dictionary = {}
	var hp: Dictionary = hp_start.duplicate()
	var decisions: Dictionary = {}
	var paths: Dictionary = {}
	var path_by_decision: Dictionary = {}
	var consumed_paths: Dictionary = {}
	var idle_by_decision: Dictionary = {}
	var cover_acquire_by_decision: Dictionary = {}
	var active_uses: Dictionary = {}
	var contacts: Dictionary = {}
	var contact_by_seq: Dictionary = {}
	var contact_by_binding: Dictionary = {}
	var consumed_contacts: Dictionary = {}
	var technique_by_seq: Dictionary = {}
	var technique_by_decision: Dictionary = {}
	var cue_owner: Dictionary = {}
	var cue_by_owner: Dictionary = {}
	var effects_by_action_target: Dictionary = {}
	var resolved_action_targets: Dictionary = {}
	var buff_used_techniques: Dictionary = {}
	var passive_events: Dictionary = {}
	var consumed_passive_events: Dictionary = {}
	var passive_fires: Dictionary = {}
	var last_move_target: Dictionary = {}
	var active_technique_seq := -1
	for unit_index in range(units.size()):
		var unit_v: Variant = units[unit_index]
		var unit: Dictionary = unit_v
		unit_by_id[String(unit["unit_id"])] = unit
		unit_rank[String(unit["unit_id"])] = unit_index
	for index in range(events.size()):
		if typeof(events[index]) != TYPE_DICTIONARY:
			return _fail("BattleReport v3 event must be a dictionary")
		var event: Dictionary = events[index]
		if not _is_int(event.get("seq")) or int(event["seq"]) != index \
				or not _is_int(event.get("turn")) or int(event["turn"]) < 0 \
				or typeof(event.get("type")) != TYPE_STRING:
			return _fail("BattleReport v3 seq/turn/type stream is invalid")
		var kind := String(event["type"])
		if ["decision", "turn_start", "result"].has(kind):
			active_technique_seq = -1
		if kind == "skill_move" or (not EVENT_TYPES.has(kind) and not SPATIAL_TYPES.has(kind)):
			return _fail("BattleReport v3 contains forbidden or unknown event type '%s'" % kind)
		if not passive_fires.is_empty() \
				and not _event_matches_open_passive_run(event, passive_fires):
			passive_fires.clear()
		if not _validate_refs(event, unit_by_id):
			return null
		if event.has("technique_event_seq"):
			if not _is_int(event["technique_event_seq"]) \
					or not technique_by_seq.has(int(event["technique_event_seq"])) \
					or int(event["technique_event_seq"]) != active_technique_seq \
					or int(event["turn"]) != int((technique_by_seq[active_technique_seq] as Dictionary)["turn"]):
				return _fail("BattleReport v3 consequence cites a stale/non-current technique")
			if kind != "obstacle_effect" and not _validate_consequence_binding(event,
					technique_by_seq, unit_by_id,
					resolved_action_targets, buff_used_techniques, passive_fires):
				return null
		elif ["hit", "miss", "damage", "buff_used"].has(kind):
			return _fail("BattleReport v3 action consequence lacks technique_event_seq")
		elif ["shield", "status_applied", "status_resisted", "status_removed"].has(kind):
			if not _validate_unscoped_passive_consequence(event, passive_fires):
				return null
		if ["hit", "miss"].has(kind) and not _validate_obstacle_effect_closure(event,
				active_uses, effects_by_action_target, arena):
			return null
		match kind:
			"deploy":
				if not _validate_deploy_event(event, unit_by_id, initialized, positions, arena):
					return null
				var deployed_id := String(event["unit_id"])
				var deployed_unit: Dictionary = unit_by_id[deployed_id]
				_add_spatial_beat(beats, event, "deploy", deployed_id, "", "", "", [],
					[{
						"unit_id": deployed_id, "zone": deployed_unit["zone"],
						"cell": (deployed_unit["cell"] as Array).duplicate(),
					}])
			"reinforce":
				if not _exact(event, REINFORCE_V3_KEYS) or not _validate_reinforce_event(event,
						unit_by_id, initialized, positions, arena):
					return _fail("BattleReport v3 reinforce payload is invalid")
				var reinforced_id := String(event["actor"])
				var reinforced_unit: Dictionary = unit_by_id[reinforced_id]
				_add_spatial_beat(beats, event, "reinforce", reinforced_id, "", "", "", [],
					[{
						"unit_id": reinforced_id, "zone": reinforced_unit["zone"],
						"cell": (reinforced_unit["cell"] as Array).duplicate(),
					}])
			"decision":
				var actor := String(event.get("actor", ""))
				if not _exact(event, DECISION_V3_KEYS) or not initialized.has(actor) or decisions.has(index) \
						or int(hp.get(actor, 0)) <= 0 or not _position_owned_by(positions,
								_unit_dto_position(unit_by_id[actor]), actor, arena) \
						or not _validate_decision_payload(event, unit_by_id):
					return _fail("BattleReport v3 decision actor/reference is invalid")
				decisions[index] = event
			"path":
				if not _validate_path_event(event, unit_by_id, initialized, positions, hp,
						active_uses, decisions, arena):
					return null
				var path_decision_seq := int(event["decision_event_seq"])
				if path_by_decision.has(path_decision_seq):
					return _fail("BattleReport v3 decision emits more than one path")
				path_by_decision[path_decision_seq] = index
				paths[index] = event
				var path_beat := _spatial_beat(event, "path", String(event["actor"]),
					String(event["target_id"]), "", "")
				path_beat["planned_positions"] = (event["planned_positions"] as Array).duplicate(true)
				beats.append(path_beat)
			"move":
				if not _validate_move_v3(event, unit_by_id, positions, paths, consumed_paths,
						active_uses, contacts, arena):
					return null
				last_move_target[String(event["actor"])] = String((paths[int(event["path_event_seq"])] as Dictionary)["target_id"])
				_add_spatial_beat(beats, event, "move_cue", String(event["actor"]), "", "", "", [],
					[{"unit_id": String(event["actor"]), "zone": String(event["to_zone"]),
						"cell": (event["to_cell"] as Array).duplicate()}])
			"obstacle_use":
				if not _validate_obstacle_use_event(event, unit_by_id, initialized, active_uses,
						decisions, paths, events, arena):
					return null
				if String(event["reason"]) == "cover_acquire":
					var acquire_decision := int(event["source_event_seq"])
					if cover_acquire_by_decision.has(acquire_decision):
						return _fail("BattleReport v3 decision emits duplicate cover acquisition")
					cover_acquire_by_decision[acquire_decision] = index
				var use_beat := _spatial_beat(event, "obstacle_use", String(event["actor"]), "", "", "")
				use_beat["obstacle_key"] = String(event["obstacle_key"])
				use_beat["use_kind"] = String(event["use_kind"])
				beats.append(use_beat)
			"contact":
				if not _validate_contact_event(event, unit_by_id, hp, positions, decisions, contacts,
						contact_by_seq, contact_by_binding, last_move_target, arena):
					return null
				_add_spatial_beat(beats, event, "contact", String(event["actor"]),
					String(event["target"]), "", "", [], [])
			"technique":
				if not _validate_technique_event(event, unit_by_id, decisions, contact_by_seq,
						contacts, consumed_contacts, positions, hp, technique_by_seq,
						technique_by_decision, cue_owner, cue_by_owner, unit_rank, arena):
					return null
				active_technique_seq = index
				last_move_target.erase(String(event["actor"]))
				var skill_id := "" if event["skill_id"] == null else String(event["skill_id"])
				var target_id := String((event["target_ids"] as Array)[0])
				_add_spatial_beat(beats, event, "technique", String(event["actor"]), target_id,
					skill_id, String(event["animation_cue"]), [], [])
			"obstacle_effect":
				if not _validate_obstacle_effect_event(event, unit_by_id, active_uses,
						technique_by_seq, effects_by_action_target, arena):
					return null
				var effect_beat := _spatial_beat(event, "obstacle_effect", String(event["actor"]),
					String(event["target"]), "", "")
				effect_beat["obstacle_key"] = String(event["obstacle_key"])
				effect_beat["use_kind"] = String(event["use_kind"])
				beats.append(effect_beat)
			"damage":
				if not _is_int(event.get("hp_loss")) or int(event["hp_loss"]) < 0:
					return _fail("BattleReport v3 damage hp_loss is invalid")
				var damaged := String(event.get("target", ""))
				hp[damaged] = int(hp[damaged]) - int(event["hp_loss"])
				if int(hp[damaged]) <= 0:
					_release_replay_unit(damaged, unit_by_id, positions, active_uses, contacts, arena)
				_append_normal_v3(event, index, normal_events, normal_event_map)
			"death":
				var dead := String(event.get("actor", ""))
				if int(hp.get(dead, 1)) > 0:
					return _fail("BattleReport v3 death precedes non-positive replay HP")
				_release_replay_unit(dead, unit_by_id, positions,
						active_uses, contacts, arena)
				_append_normal_v3(event, index, normal_events, normal_event_map)
			"escape":
				_release_replay_unit(String(event.get("actor", "")), unit_by_id, positions,
						active_uses, contacts, arena)
				_append_normal_v3(event, index, normal_events, normal_event_map)
			"reflect_damage":
				if not _is_int(event.get("hp_loss")) or int(event["hp_loss"]) < 0:
					return _fail("BattleReport v3 reflect_damage hp_loss is invalid")
				var reflected := String(event.get("target", ""))
				hp[reflected] = int(hp[reflected]) - int(event["hp_loss"])
				if int(hp[reflected]) <= 0:
					_release_replay_unit(reflected, unit_by_id, positions, active_uses, contacts, arena)
				_append_normal_v3(event, index, normal_events, normal_event_map)
			"idle":
				if not _exact(event, IDLE_V3_KEYS) or index <= 0:
					return _fail("BattleReport v3 idle payload is invalid")
				var idle_decision_seq := index - 1
				if not decisions.has(idle_decision_seq):
					return _fail("BattleReport v3 idle lacks its immediately preceding decision")
				var idle_decision: Dictionary = decisions[idle_decision_seq]
				if String(idle_decision["actor"]) != String(event["actor"]) \
						or int(idle_decision["turn"]) != int(event["turn"]) \
						or not ["move", "idle"].has(String(idle_decision["row_id"])) \
						or idle_by_decision.has(idle_decision_seq):
					return _fail("BattleReport v3 idle does not bind one move/idle decision")
				idle_by_decision[idle_decision_seq] = index
				_append_normal_v3(event, index, normal_events, normal_event_map)
			"passive":
				if not _validate_passive_event(event, unit_by_id, initialized):
					return null
				passive_events[index] = event
				_append_normal_v3(event, index, normal_events, normal_event_map)
			"reaction_charge_spent":
				if not _validate_reaction_charge_event(event, index, passive_events):
					return null
				consumed_passive_events[index - 1] = true
				passive_fires.clear()
				passive_fires[_passive_ledger_key(String(event["actor"]),
						String(event["passive"]), int(event.get("technique_event_seq", -1)))] = index + 1
				_append_normal_v3(event, index, normal_events, normal_event_map)
			"status_dot":
				if not _is_int(event.get("amount")) or int(event["amount"]) < 0:
					return _fail("BattleReport v3 status_dot amount is invalid")
				var dotted := String(event.get("actor", ""))
				hp[dotted] = int(hp[dotted]) - int(event["amount"])
				if int(hp[dotted]) <= 0:
					_release_replay_unit(dotted, unit_by_id, positions, active_uses, contacts, arena)
				_append_normal_v3(event, index, normal_events, normal_event_map)
			_:
				_append_normal_v3(event, index, normal_events, normal_event_map)
	for uid_v in unit_by_id:
		var uid := String(uid_v)
		if not initialized.has(uid) and bool(outcome_onfield.get(uid, false)):
			return _fail("BattleReport v3 lacks deploy/reinforce for unit '%s'" % String(uid_v))
	for path_seq_v in paths:
		if not consumed_paths.has(int(path_seq_v)):
			return _fail("BattleReport v3 contains an unconsumed path")
	for passive_seq_v in passive_events:
		if not consumed_passive_events.has(int(passive_seq_v)):
			return _fail("BattleReport v3 passive lacks its reaction charge")
	for decision_seq_v in decisions:
		var decision_seq := int(decision_seq_v)
		var decision: Dictionary = decisions[decision_seq]
		var row_id := String(decision.get("row_id", ""))
		var has_path := path_by_decision.has(decision_seq)
		var has_idle := idle_by_decision.has(decision_seq)
		var has_acquire := cover_acquire_by_decision.has(decision_seq)
		var has_technique := technique_by_decision.has(decision_seq)
		if row_id == "move":
			if int(has_path) + int(has_idle) + int(has_acquire) != 1 or has_technique:
				return _fail("BattleReport v3 move decision lacks one exclusive movement/idle/cover resolution")
		elif row_id == "idle":
			if not has_idle or has_path or has_acquire or has_technique:
				return _fail("BattleReport v3 idle decision lacks its idle resolution")
		elif not has_technique or has_path or has_idle or has_acquire:
			return _fail("BattleReport v3 executable decision lacks its technique or has a conflicting resolution")
	for decision_seq_v in technique_by_decision:
		if path_by_decision.has(int(decision_seq_v)):
			return _fail("BattleReport v3 decision cannot emit both movement and technique")
	if not effects_by_action_target.is_empty():
		return _fail("BattleReport v3 obstacle_effect was not consumed by hit/miss")
	for technique_seq_v in technique_by_seq:
		var technique: Dictionary = technique_by_seq[technique_seq_v]
		var action_kind := String(technique["action_kind"])
		if ["buff", "heal"].has(action_kind):
			if not buff_used_techniques.has(int(technique_seq_v)):
				return _fail("BattleReport v3 buff/heal technique lacks buff_used closure")
			continue
		for target_v in technique["target_ids"]:
			var result_key := "%d\u001f%s" % [int(technique_seq_v), String(target_v)]
			if not resolved_action_targets.has(result_key):
				return _fail("BattleReport v3 hostile technique target lacks hit/miss closure")
	if not _validate_contact_consumption_closure(contact_by_seq, consumed_contacts):
		return null
	return {"beats": beats, "normal_events": normal_events, "normal_event_map": normal_event_map}


static func _validate_deploy_event(event: Dictionary, unit_by_id: Dictionary,
		initialized: Dictionary, positions: Dictionary, arena: TacticalMapSpec) -> bool:
	if not _exact(event, DEPLOY_KEYS) or int(event["turn"]) != 0:
		_fail("BattleReport v3 deploy payload is invalid")
		return false
	var uid := String(event.get("unit_id", ""))
	if not unit_by_id.has(uid) or initialized.has(uid):
		_fail("BattleReport v3 deploy unit is unknown or duplicated")
		return false
	var unit: Dictionary = unit_by_id[uid]
	if String(event.get("side", "")) != String(unit["side"]):
		_fail("BattleReport v3 deploy side does not match outcome")
		return false
	var position_v: Variant = _normalized_spatial_position(event.get("position"), arena)
	if position_v == null:
		return false
	var position: Dictionary = position_v
	var band_index_v: Variant = event.get("deployment_band_index")
	if not _is_int(band_index_v) or int(band_index_v) < 0 \
			or int(band_index_v) >= arena.deployment_bands.size():
		_fail("BattleReport v3 deploy band index is invalid")
		return false
	var band: Dictionary = arena.deployment_bands[int(band_index_v)]
	if String(band["side"]) != String(unit["side"]) or not _position_in_band(position, band):
		_fail("BattleReport v3 deploy position is outside the declared side band")
		return false
	if not arena.obstacle_at(position).is_empty():
		_fail("BattleReport v3 deploy position is blocked")
		return false
	var key := arena.position_key(position)
	if positions.has(key):
		_fail("BattleReport v3 deploy positions overlap")
		return false
	positions[key] = uid
	initialized[uid] = int(event["seq"])
	unit["zone"] = String(position["zone"])
	unit["cell"] = (position["cell"] as Array).duplicate()
	return true


static func _validate_reinforce_event(event: Dictionary, unit_by_id: Dictionary,
		initialized: Dictionary, positions: Dictionary, arena: TacticalMapSpec) -> bool:
	var uid := String(event.get("actor", ""))
	if not unit_by_id.has(uid) or initialized.has(uid) or not _is_int(event.get("wave")) \
			or int(event["wave"]) <= 0:
		return false
	var unit: Dictionary = unit_by_id[uid]
	if String(unit.get("side", "")) != "enemy":
		return false
	var position_v: Variant = _normalized_spatial_position(event.get("position"), arena)
	if position_v == null:
		return false
	var position: Dictionary = position_v
	if String(event.get("zone", "")) != String(position["zone"]) \
			or not arena.reinforce_zones.has(String(position["zone"])) \
			or not arena.obstacle_at(position).is_empty() or positions.has(arena.position_key(position)):
		return false
	unit["zone"] = String(position["zone"])
	unit["cell"] = (position["cell"] as Array).duplicate()
	unit["wave"] = int(event["wave"])
	positions[arena.position_key(position)] = uid
	initialized[uid] = int(event["seq"])
	return true


static func _validate_decision_payload(event: Dictionary, unit_by_id: Dictionary) -> bool:
	for key in ["source", "row_id", "skill_id", "target_rule"]:
		if typeof(event.get(key)) != TYPE_STRING:
			return false
	if not _is_int(event.get("slot_index")) or typeof(event.get("target_ids")) != TYPE_ARRAY \
			or typeof(event.get("rule_fire")) != TYPE_ARRAY:
		return false
	var targets: Array = event["target_ids"]
	var seen_targets: Dictionary = {}
	for target_v in targets:
		if typeof(target_v) != TYPE_STRING or not unit_by_id.has(String(target_v)) \
				or seen_targets.has(String(target_v)):
			return false
		seen_targets[String(target_v)] = true
	var source := String(event["source"])
	var row_id := String(event["row_id"])
	var slot_index := int(event["slot_index"])
	var skill_id := String(event["skill_id"])
	var target_rule := String(event["target_rule"])
	match source:
		"move":
			if row_id != "move" or slot_index != -1 or not skill_id.is_empty() \
					or not target_rule.is_empty() or not targets.is_empty():
				return false
		"idle":
			if row_id != "idle" or slot_index != -1 or not skill_id.is_empty() \
					or not target_rule.is_empty() or not targets.is_empty():
				return false
		"basic_attack":
			if row_id != "basic_attack" or slot_index != -1 or not skill_id.is_empty() \
					or target_rule != "nearest_enemy" or targets.is_empty():
				return false
		"stance_fallback":
			if row_id != "breakout_blocker" or slot_index != -1 or not skill_id.is_empty() \
					or target_rule != "blocker_enemy" or targets.is_empty():
				return false
		"slot":
			if slot_index < 0 or row_id != "slot_%d" % slot_index or skill_id.is_empty() \
					or target_rule.is_empty() or targets.is_empty():
				return false
		"stance_hidden":
			if row_id != "breakout_cleanse" or slot_index < 0 or skill_id.is_empty() \
					or target_rule.is_empty() or targets.is_empty():
				return false
		_:
			return false
	var trace: Array = event["rule_fire"]
	if trace.is_empty():
		return false
	for trace_v in trace:
		if typeof(trace_v) != TYPE_DICTIONARY:
			return false
		var row: Dictionary = trace_v
		if not _exact(row, DECISION_TRACE_KEYS) or not _is_int(row.get("slot_index")):
			return false
		for key in ["row_id", "skill_id", "target_rule", "outcome", "reason", "detail"]:
			if typeof(row.get(key)) != TYPE_STRING:
				return false
		if not ["fired", "skipped"].has(String(row["outcome"])):
			return false
	var selected: Dictionary = trace.back()
	return String(selected["outcome"]) == "fired" \
			and String(selected["row_id"]) == row_id \
			and int(selected["slot_index"]) == slot_index \
			and String(selected["skill_id"]) == skill_id \
			and String(selected["target_rule"]) == target_rule


static func _validate_path_event(event: Dictionary, unit_by_id: Dictionary,
		initialized: Dictionary, positions: Dictionary, hp: Dictionary,
		active_uses: Dictionary, decisions: Dictionary, arena: TacticalMapSpec) -> bool:
	if not _exact(event, PATH_KEYS):
		_fail("BattleReport v3 path keys do not match schema")
		return false
	var actor := String(event.get("actor", ""))
	var target := String(event.get("target_id", ""))
	var decision_seq_v: Variant = event.get("decision_event_seq")
	if not initialized.has(actor) or not initialized.has(target) or actor == target \
			or not _is_int(decision_seq_v) or not decisions.has(int(decision_seq_v)) \
			or int(decision_seq_v) >= int(event["seq"]):
		_fail("BattleReport v3 path references are invalid")
		return false
	var actor_unit: Dictionary = unit_by_id[actor]
	var target_unit: Dictionary = unit_by_id[target]
	var actor_position := _unit_dto_position(actor_unit)
	var target_position := _unit_dto_position(target_unit)
	if int(hp.get(actor, 0)) <= 0 or int(hp.get(target, 0)) <= 0 \
			or not _position_owned_by(positions, actor_position, actor, arena) \
			or not _position_owned_by(positions, target_position, target, arena):
		_fail("BattleReport v3 path actor/target is dead or off-field")
		return false
	var decision: Dictionary = decisions[int(decision_seq_v)]
	if String(actor_unit["side"]) == String(target_unit["side"]) \
			or String(decision.get("actor", "")) != actor or int(decision["turn"]) != int(event["turn"]) \
			or String(decision.get("row_id", "")) != "move" \
			or not String(decision.get("skill_id", "")).is_empty() \
			or not (decision.get("target_ids", []) as Array).is_empty():
		_fail("BattleReport v3 path decision/target binding is invalid")
		return false
	var decision_kind := String(event.get("decision_kind", ""))
	if not ["auto_move", "cover_reposition"].has(decision_kind) \
			or String(event.get("intended_action_kind", "")) != "basic_contact":
		_fail("BattleReport v3 path action kind is invalid")
		return false
	var from_v: Variant = _normalized_spatial_position(event.get("from"), arena)
	var goal_v: Variant = _normalized_spatial_position(event.get("goal_position"), arena)
	if from_v == null or goal_v == null:
		return false
	var from: Dictionary = from_v
	var goal: Dictionary = goal_v
	if from != actor_position or not arena.positions_adjacent(goal, target_position):
		_fail("BattleReport v3 path endpoints do not bind actor/basic-contact target")
		return false
	var planned_v: Variant = _normalize_position_sequence(event.get("planned_positions"), arena)
	var executed_v: Variant = _normalize_position_sequence(event.get("executed_positions"), arena)
	if planned_v == null or executed_v == null:
		return false
	var planned: Array = planned_v
	var executed: Array = executed_v
	if planned.size() < 2 or executed.size() != 2 or planned[0] != from or planned.back() != goal \
			or executed[0] != planned[0] or executed[1] != planned[1]:
		_fail("BattleReport v3 planned/executed path prefix is invalid")
		return false
	if not _path_edges_are_legal(planned, arena):
		return false
	for position_v in planned:
		var position: Dictionary = position_v
		var occupied_by := String(positions.get(arena.position_key(position), ""))
		if not occupied_by.is_empty() and occupied_by != actor and position != from:
			_fail("BattleReport v3 path crosses an occupied cell")
			return false
	if not _is_int(event.get("total_cost")) or not _is_int(event.get("executed_cost")) \
			or arena.path_cost(planned) < 0 or arena.path_cost(executed) < 0 \
			or not _is_int(event.get("steps")) or not _is_int(event.get("executed_steps")) \
			or int(event["steps"]) != planned.size() - 1 or int(event["executed_steps"]) != 1 \
			or int(event["total_cost"]) != arena.path_cost(planned) \
			or int(event["executed_cost"]) != arena.path_cost(executed):
		_fail("BattleReport v3 path cost/step closure is invalid")
		return false
	if not _validate_declared_avoided_refs(event.get("obstacle_refs_avoided"), planned, arena):
		return false
	var planned_use: Variant = event.get("planned_obstacle_use")
	if decision_kind == "auto_move":
		if planned_use != null:
			_fail("BattleReport v3 auto_move cannot plan obstacle use")
			return false
	else:
		if typeof(planned_use) != TYPE_DICTIONARY or not _exact(planned_use, PackedStringArray(["key", "use_kind", "use_cell"])):
			_fail("BattleReport v3 cover_reposition planned use is invalid")
			return false
		var planned_use_position_v: Variant = _normalized_spatial_position(planned_use["use_cell"], arena)
		if planned_use_position_v == null or planned_use_position_v != goal \
				or String(planned_use["use_kind"]) != "cover":
			_fail("BattleReport v3 cover_reposition goal/use binding is invalid")
			return false
		var cover := arena.obstacle_use_at(goal, "cover")
		if cover.is_empty() or String(cover["key"]) != String(planned_use["key"]):
			_fail("BattleReport v3 cover_reposition references no authored cover")
			return false
	return true


static func _validate_move_v3(event: Dictionary, unit_by_id: Dictionary,
		positions: Dictionary, paths: Dictionary, consumed_paths: Dictionary,
		active_uses: Dictionary, contacts: Dictionary, arena: TacticalMapSpec) -> bool:
	if not _exact(event, MOVE_V3_KEYS) or not _is_int(event.get("movement_schema_version")) \
			or int(event["movement_schema_version"]) != SPATIAL_REPORT_VERSION:
		_fail("BattleReport v3 move payload is invalid")
		return false
	var path_seq_v: Variant = event.get("path_event_seq")
	if not _is_int(path_seq_v) or not paths.has(int(path_seq_v)) or consumed_paths.has(int(path_seq_v)):
		_fail("BattleReport v3 move path reference is invalid or already consumed")
		return false
	var path: Dictionary = paths[int(path_seq_v)]
	var actor := String(event.get("actor", ""))
	if not unit_by_id.has(actor) or String(path["actor"]) != actor \
			or int(path["decision_event_seq"]) != int(event.get("decision_event_seq", -1)):
		_fail("BattleReport v3 move actor/decision binding is invalid")
		return false
	var executed: Array = path["executed_positions"]
	var from := {"zone": String(event.get("from_zone", "")), "cell": _cell_array(event.get("from_cell"))}
	var to := {"zone": String(event.get("to_zone", "")), "cell": _cell_array(event.get("to_cell"))}
	if from["cell"].is_empty() or to["cell"].is_empty() or not arena.is_position(from) or not arena.is_position(to) \
			or from != executed[0] or to != executed.back():
		_fail("BattleReport v3 move endpoints do not close over executed path")
		return false
	var unit: Dictionary = unit_by_id[actor]
	var current := _unit_dto_position(unit)
	if current != from or not arena.positions_adjacent(from, to):
		_fail("BattleReport v3 move is not the next one-edge replay mutation")
		return false
	positions.erase(arena.position_key(from))
	if positions.has(arena.position_key(to)):
		_fail("BattleReport v3 move destination is occupied")
		return false
	positions[arena.position_key(to)] = actor
	unit["zone"] = String(to["zone"])
	unit["cell"] = (to["cell"] as Array).duplicate()
	active_uses.erase(actor)
	_invalidate_replay_contacts(contacts, actor)
	consumed_paths[int(path_seq_v)] = int(event["seq"])
	return true


static func _validate_obstacle_use_event(event: Dictionary, unit_by_id: Dictionary,
		initialized: Dictionary, active_uses: Dictionary, decisions: Dictionary,
		paths: Dictionary, events: Array, arena: TacticalMapSpec) -> bool:
	if not _exact(event, OBSTACLE_USE_KEYS):
		_fail("BattleReport v3 obstacle_use keys do not match schema")
		return false
	var actor := String(event.get("actor", ""))
	var source_seq_v: Variant = event.get("source_event_seq")
	if not initialized.has(actor) or active_uses.has(actor) or not _is_int(source_seq_v) \
			or int(source_seq_v) < 0 or int(source_seq_v) != int(event["seq"]) - 1:
		_fail("BattleReport v3 obstacle_use source/active ledger is invalid")
		return false
	var source: Dictionary = events[int(source_seq_v)]
	var reason := String(event.get("reason", ""))
	if not ["deployment", "cover_acquire", "cover_reposition"].has(reason):
		_fail("BattleReport v3 obstacle_use reason is invalid")
		return false
	var position_v: Variant = _normalized_spatial_position(event.get("use_cell"), arena)
	if position_v == null:
		return false
	var position: Dictionary = position_v
	if position != _unit_dto_position(unit_by_id[actor]):
		_fail("BattleReport v3 obstacle_use cell does not match actor position")
		return false
	var obstacle := arena.obstacle_use_at(position, String(event.get("use_kind", "")))
	if obstacle.is_empty() or String(obstacle["key"]) != String(event.get("obstacle_key", "")):
		_fail("BattleReport v3 obstacle_use does not match authored use")
		return false
	match reason:
		"deployment":
			if not ["deploy", "reinforce"].has(String(source.get("type", ""))) \
					or String(source.get("unit_id", source.get("actor", ""))) != actor:
				_fail("BattleReport v3 deployment obstacle_use source is invalid")
				return false
		"cover_acquire":
			if String(event["use_kind"]) != "cover" or String(source.get("type", "")) != "decision" \
					or String(source.get("actor", "")) != actor or not decisions.has(int(source_seq_v)):
				_fail("BattleReport v3 cover_acquire source is invalid")
				return false
		"cover_reposition":
			if String(event["use_kind"]) != "cover" or String(source.get("type", "")) != "move" \
					or String(source.get("actor", "")) != actor:
				_fail("BattleReport v3 cover_reposition source is invalid")
				return false
			var path_seq := int(source.get("path_event_seq", -1))
			if not paths.has(path_seq) or String((paths[path_seq] as Dictionary)["decision_kind"]) != "cover_reposition":
				_fail("BattleReport v3 cover_reposition use lacks its path")
				return false
	active_uses[actor] = {"seq": int(event["seq"]), "key": String(event["obstacle_key"]),
		"kind": String(event["use_kind"]), "position": position.duplicate(true)}
	return true


static func _validate_contact_event(event: Dictionary, unit_by_id: Dictionary,
		hp: Dictionary, positions: Dictionary, decisions: Dictionary, contacts: Dictionary,
		contact_by_seq: Dictionary, contact_by_binding: Dictionary,
		last_move_target: Dictionary, arena: TacticalMapSpec) -> bool:
	if not _exact(event, CONTACT_KEYS):
		_fail("BattleReport v3 contact keys do not match schema")
		return false
	var actor := String(event.get("actor", ""))
	var target := String(event.get("target", ""))
	var decision_seq_v: Variant = event.get("decision_event_seq")
	if not unit_by_id.has(actor) or not unit_by_id.has(target) or actor == target \
			or int(hp.get(actor, 0)) <= 0 or int(hp.get(target, 0)) <= 0 \
			or not _is_int(decision_seq_v) or not decisions.has(int(decision_seq_v)):
		_fail("BattleReport v3 contact references are invalid")
		return false
	var actor_unit: Dictionary = unit_by_id[actor]
	var target_unit: Dictionary = unit_by_id[target]
	if String(actor_unit["side"]) == String(target_unit["side"]) \
			or String((decisions[int(decision_seq_v)] as Dictionary).get("actor", "")) != actor:
		_fail("BattleReport v3 contact does not bind a hostile decision")
		return false
	var binding_key := "%d\u001f%s\u001f%s" % [int(decision_seq_v), actor, target]
	if contact_by_binding.has(binding_key):
		_fail("BattleReport v3 decision emits duplicate contact for actor/target")
		return false
	var actor_position_v: Variant = _normalized_spatial_position(event.get("actor_position"), arena)
	var target_position_v: Variant = _normalized_spatial_position(event.get("target_position"), arena)
	if actor_position_v == null or target_position_v == null \
			or actor_position_v != _unit_dto_position(actor_unit) \
			or target_position_v != _unit_dto_position(target_unit) \
			or not _position_owned_by(positions, actor_position_v, actor, arena) \
			or not _position_owned_by(positions, target_position_v, target, arena):
		_fail("BattleReport v3 contact positions do not match replay state")
		return false
	if not _is_int(event.get("range")) or int(event["range"]) <= 0:
		_fail("BattleReport v3 contact range is invalid")
		return false
	var footprint_distance := _spatial_action_footprint_distance(actor_position_v,
		target_position_v, arena)
	if footprint_distance <= 0 or int(event["range"]) != footprint_distance:
		_fail("BattleReport v3 contact target/range does not match its exact action footprint")
		return false
	var key := actor + "\u001f" + target
	var latest: Dictionary = contacts.get(key, {})
	var latest_valid: bool = not latest.is_empty() and bool(latest.get("valid", false)) \
			and int(hp.get(actor, 0)) > 0 and int(hp.get(target, 0)) > 0 \
			and latest["actor_position"] == actor_position_v and latest["target_position"] == target_position_v
	var reason := String(event.get("reason", ""))
	var prior: Variant = event.get("prior_contact_event_seq")
	if latest_valid:
		if reason != "maintained_in_range" or not _is_int(prior) or int(prior) != int(latest["seq"]):
			_fail("BattleReport v3 maintained contact chain is invalid")
			return false
	elif not latest.is_empty():
		if reason != "reentered_range" or not _is_int(prior) or int(prior) != int(latest["seq"]):
			_fail("BattleReport v3 reentered contact chain is invalid")
			return false
	else:
		var decision_targets: Array = (decisions[int(decision_seq_v)] as Dictionary).get("target_ids", [])
		var target_index := decision_targets.find(target)
		var expected_reason := "entered_range" if String(last_move_target.get(actor, "")) == target \
			else "aoe_covered" if target_index > 0 else "initial_in_range"
		if reason != expected_reason or prior != null:
			_fail("BattleReport v3 initial/entered contact reason is invalid")
			return false
	var normalized := {"seq": int(event["seq"]), "decision": int(decision_seq_v), "actor": actor,
		"target": target, "actor_position": actor_position_v, "target_position": target_position_v,
		"valid": true}
	contacts[key] = normalized
	contact_by_seq[int(event["seq"])] = normalized
	contact_by_binding[binding_key] = int(event["seq"])
	return true


static func _spatial_action_footprint_distance(start: Dictionary, target: Dictionary,
		arena: TacticalMapSpec) -> int:
	if String(start.get("zone", "")) == String(target.get("zone", "")):
		var start_cell: Array = start.get("cell", [])
		var target_cell: Array = target.get("cell", [])
		if start_cell.size() != 2 or target_cell.size() != 2:
			return -1
		return absi(int(start_cell[0]) - int(target_cell[0])) \
			+ absi(int(start_cell[1]) - int(target_cell[1]))
	return 1 if arena.positions_adjacent(start, target) else -1


static func _validate_technique_event(event: Dictionary, unit_by_id: Dictionary,
		decisions: Dictionary, contact_by_seq: Dictionary, contacts: Dictionary,
		consumed_contacts: Dictionary, positions: Dictionary, hp: Dictionary,
		technique_by_seq: Dictionary, technique_by_decision: Dictionary,
		cue_owner: Dictionary, cue_by_owner: Dictionary, unit_rank: Dictionary,
		arena: TacticalMapSpec) -> bool:
	if not _exact(event, TECHNIQUE_KEYS):
		_fail("BattleReport v3 technique keys do not match schema")
		return false
	var actor := String(event.get("actor", ""))
	var decision_seq_v: Variant = event.get("decision_event_seq")
	if not unit_by_id.has(actor) or not _is_int(decision_seq_v) or not decisions.has(int(decision_seq_v)):
		_fail("BattleReport v3 technique decision reference is invalid")
		return false
	var decision: Dictionary = decisions[int(decision_seq_v)]
	if String(decision.get("actor", "")) != actor or int(decision["turn"]) != int(event["turn"]):
		_fail("BattleReport v3 technique does not bind its decision")
		return false
	if technique_by_decision.has(int(decision_seq_v)):
		_fail("BattleReport v3 decision emits more than one technique")
		return false
	var action_kind := String(event.get("action_kind", ""))
	if not ["basic_attack", "skill_attack", "control", "buff", "heal"].has(action_kind):
		_fail("BattleReport v3 technique action_kind is invalid")
		return false
	var skill_id_v: Variant = event.get("skill_id")
	if (action_kind == "basic_attack" and skill_id_v != null) \
			or (action_kind != "basic_attack" and (typeof(skill_id_v) != TYPE_STRING or String(skill_id_v).is_empty())):
		_fail("BattleReport v3 technique skill_id is invalid")
		return false
	var decision_skill := String(decision.get("skill_id", ""))
	if (decision_skill.is_empty() and (action_kind != "basic_attack" or skill_id_v != null)) \
			or (not decision_skill.is_empty() and (action_kind == "basic_attack" \
					or String(skill_id_v) != decision_skill)):
		_fail("BattleReport v3 technique skill/action does not bind its decision")
		return false
	var targets_v: Variant = event.get("target_ids")
	var refs_v: Variant = event.get("contact_event_seqs")
	if typeof(targets_v) != TYPE_ARRAY or typeof(refs_v) != TYPE_ARRAY \
			or targets_v.is_empty() or targets_v.size() != refs_v.size() \
			or targets_v != decision.get("target_ids", []):
		_fail("BattleReport v3 technique target/contact cardinality is invalid")
		return false
	var canonical_targets: Array = (targets_v as Array).duplicate()
	canonical_targets.sort_custom(func(a: Variant, b: Variant) -> bool:
		var a_id := String(a)
		var b_id := String(b)
		var a_rank := int(unit_rank.get(a_id, 2147483647))
		var b_rank := int(unit_rank.get(b_id, 2147483647))
		if a_rank != b_rank:
			return a_rank < b_rank
		return a_id < b_id)
	if targets_v != canonical_targets:
		_fail("BattleReport v3 technique target order is not canonical")
		return false
	var seen_targets: Dictionary = {}
	var contact_refs_to_consume: Array = []
	for i in range(targets_v.size()):
		var target := String(targets_v[i])
		if not unit_by_id.has(target) or seen_targets.has(target):
			_fail("BattleReport v3 technique target order contains an unknown/duplicate unit")
			return false
		seen_targets[target] = true
		var hostile := String((unit_by_id[target] as Dictionary)["side"]) != String((unit_by_id[actor] as Dictionary)["side"])
		if (["basic_attack", "skill_attack", "control"].has(action_kind) and not hostile) \
				or (["buff", "heal"].has(action_kind) and hostile):
			_fail("BattleReport v3 technique action_kind/target side is invalid")
			return false
		var contact_ref: Variant = refs_v[i]
		if hostile:
			if not _is_int(contact_ref) or not contact_by_seq.has(int(contact_ref)):
				_fail("BattleReport v3 hostile technique lacks contact")
				return false
			if consumed_contacts.has(int(contact_ref)):
				_fail("BattleReport v3 technique contact was already consumed")
				return false
			var contact: Dictionary = contact_by_seq[int(contact_ref)]
			if int(contact["decision"]) != int(decision_seq_v) or String(contact["actor"]) != actor \
					or String(contact["target"]) != target or int(contact_ref) >= int(event["seq"]):
				_fail("BattleReport v3 technique contact reference is stale or mismatched")
				return false
			var live_key := actor + "\u001f" + target
			var latest: Dictionary = contacts.get(live_key, {})
			var actor_position := _unit_dto_position(unit_by_id[actor])
			var target_position := _unit_dto_position(unit_by_id[target])
			if latest.is_empty() or int(latest.get("seq", -1)) != int(contact_ref) \
					or not bool(latest.get("valid", false)) \
					or int(hp.get(actor, 0)) <= 0 or int(hp.get(target, 0)) <= 0 \
					or latest.get("actor_position") != actor_position \
					or latest.get("target_position") != target_position \
					or not _position_owned_by(positions, actor_position, actor, arena) \
					or not _position_owned_by(positions, target_position, target, arena):
				_fail("BattleReport v3 technique contact is not latest/live/current")
				return false
			contact_refs_to_consume.append(int(contact_ref))
		elif contact_ref != null:
			_fail("BattleReport v3 self/ally technique cannot cite hostile contact")
			return false
	var cue := String(event.get("animation_cue", ""))
	if not ADMITTED_ANIMATION_CUES.has(cue) or not _valid_cue(cue):
		_fail("BattleReport v3 technique animation_cue is missing or unknown")
		return false
	if action_kind == "basic_attack" and cue != "basic_attack" \
			or action_kind != "basic_attack" and cue == "basic_attack":
		_fail("BattleReport v3 technique cue/source binding is invalid")
		return false
	var owner := "basic_attack" if skill_id_v == null else String(skill_id_v)
	if cue_owner.has(cue) and String(cue_owner[cue]) != owner:
		_fail("BattleReport v3 technique animation_cue is duplicated")
		return false
	if cue_by_owner.has(owner) and String(cue_by_owner[owner]) != cue:
		_fail("BattleReport v3 technique skill changes animation_cue")
		return false
	cue_owner[cue] = owner
	cue_by_owner[owner] = cue
	for contact_ref_v in contact_refs_to_consume:
		consumed_contacts[int(contact_ref_v)] = int(event["seq"])
	technique_by_seq[int(event["seq"])] = event
	technique_by_decision[int(decision_seq_v)] = int(event["seq"])
	return true


static func _validate_contact_consumption_closure(contact_by_seq: Dictionary,
		consumed_contacts: Dictionary) -> bool:
	for contact_seq_v in contact_by_seq:
		if not consumed_contacts.has(int(contact_seq_v)):
			_fail("BattleReport v3 contains an unconsumed contact")
			return false
	return true


static func _validate_obstacle_effect_event(event: Dictionary, unit_by_id: Dictionary,
		active_uses: Dictionary, technique_by_seq: Dictionary,
		effects_by_action_target: Dictionary, arena: TacticalMapSpec) -> bool:
	if not _exact(event, OBSTACLE_EFFECT_KEYS):
		_fail("BattleReport v3 obstacle_effect keys do not match schema")
		return false
	var technique_seq_v: Variant = event.get("technique_event_seq")
	if not _is_int(technique_seq_v) or not technique_by_seq.has(int(technique_seq_v)):
		_fail("BattleReport v3 obstacle_effect technique reference is invalid")
		return false
	var technique: Dictionary = technique_by_seq[int(technique_seq_v)]
	var actor := String(event.get("actor", ""))
	var target := String(event.get("target", ""))
	var beneficiary := String(event.get("beneficiary", ""))
	if not ["basic_attack", "skill_attack", "control"].has(String(technique["action_kind"])) \
			or actor == target or String((unit_by_id[actor] as Dictionary)["side"]) \
					== String((unit_by_id[target] as Dictionary)["side"]):
		_fail("BattleReport v3 buff/heal/self action cannot consume obstacle modifiers")
		return false
	if not unit_by_id.has(beneficiary) or actor != String(technique["actor"]) \
			or not (technique["target_ids"] as Array).has(target) \
			or int(event.get("decision_event_seq", -1)) != int(technique["decision_event_seq"]):
		_fail("BattleReport v3 obstacle_effect action binding is invalid")
		return false
	var use_seq_v: Variant = event.get("obstacle_use_event_seq")
	if not active_uses.has(beneficiary) or not _is_int(use_seq_v):
		_fail("BattleReport v3 obstacle_effect has no active-use ledger")
		return false
	var ledger: Dictionary = active_uses[beneficiary]
	var position_v: Variant = _normalized_spatial_position(event.get("position"), arena)
	if position_v == null or int(use_seq_v) != int(ledger["seq"]) \
			or String(event["obstacle_key"]) != String(ledger["key"]) \
			or String(event["use_kind"]) != String(ledger["kind"]) or position_v != ledger["position"] \
			or position_v != _unit_dto_position(unit_by_id[beneficiary]):
		_fail("BattleReport v3 obstacle_effect cites a stale/mismatched use ledger")
		return false
	var field := String(event.get("field", ""))
	var expected_kind := "chokepoint" if field == "attack_flat" else "cover"
	if not ["defense_flat", "evasion_bp", "attack_flat"].has(field) \
			or String(ledger["kind"]) != expected_kind \
			or (field == "attack_flat" and beneficiary != actor) \
			or (["defense_flat", "evasion_bp"].has(field) and beneficiary != target):
		_fail("BattleReport v3 obstacle_effect beneficiary/field is invalid")
		return false
	var obstacle := arena.obstacle_use_at(position_v, expected_kind)
	var modifier := int((obstacle.get("modifiers", {}) as Dictionary).get(field, 0))
	if modifier <= 0 or not _is_int(event.get("base")) or not _is_int(event.get("modifier")) \
			or not _is_int(event.get("result")) or int(event["modifier"]) != modifier:
		_fail("BattleReport v3 obstacle_effect modifier is not authored")
		return false
	var base := int(event["base"])
	var expected_result: int
	if field == "evasion_bp":
		if base <= BattleSim.HIT_FLOOR_BP + modifier: expected_result = BattleSim.HIT_FLOOR_BP
		elif base >= BattleSim.HIT_CEIL_BP + modifier: expected_result = BattleSim.HIT_CEIL_BP
		else: expected_result = base - modifier
	else:
		if base > TacticalMapSpec.INT64_MAX - modifier:
			_fail("BattleReport v3 obstacle_effect arithmetic overflow")
			return false
		expected_result = base + modifier
	if int(event["result"]) != expected_result:
		_fail("BattleReport v3 obstacle_effect arithmetic does not close")
		return false
	var effect_key := "%d\u001f%s" % [int(technique_seq_v), target]
	var fields: Array = effects_by_action_target.get(effect_key, [])
	var rank := ["evasion_bp", "attack_flat", "defense_flat"].find(field)
	if not fields.is_empty() and rank <= ["evasion_bp", "attack_flat", "defense_flat"].find(String(fields.back())):
		_fail("BattleReport v3 obstacle_effect field order/uniqueness is invalid")
		return false
	fields.append(field)
	effects_by_action_target[effect_key] = fields
	return true


static func _validate_obstacle_effect_closure(event: Dictionary, active_uses: Dictionary,
		effects_by_action_target: Dictionary, arena: TacticalMapSpec) -> bool:
	var technique_seq := int(event.get("technique_event_seq", -1))
	var actor := String(event.get("actor", ""))
	var target := String(event.get("target", ""))
	var expected: Array = []
	if active_uses.has(target):
		var target_use: Dictionary = active_uses[target]
		if String(target_use["kind"]) == "cover":
			var target_obstacle := arena.obstacle_use_at(target_use["position"], "cover")
			if int((target_obstacle["modifiers"] as Dictionary).get("evasion_bp", 0)) > 0:
				expected.append("evasion_bp")
	if String(event["type"]) == "hit":
		if active_uses.has(actor):
			var actor_use: Dictionary = active_uses[actor]
			if String(actor_use["kind"]) == "chokepoint":
				var actor_obstacle := arena.obstacle_use_at(actor_use["position"], "chokepoint")
				if int((actor_obstacle["modifiers"] as Dictionary).get("attack_flat", 0)) > 0:
					expected.append("attack_flat")
		if active_uses.has(target):
			var defense_use: Dictionary = active_uses[target]
			if String(defense_use["kind"]) == "cover":
				var defense_obstacle := arena.obstacle_use_at(defense_use["position"], "cover")
				if int((defense_obstacle["modifiers"] as Dictionary).get("defense_flat", 0)) > 0:
					expected.append("defense_flat")
	var actual: Array = effects_by_action_target.get("%d\u001f%s" % [technique_seq, target], [])
	if actual != expected:
		_fail("BattleReport v3 obstacle_effect presence/order does not close over active uses")
		return false
	effects_by_action_target.erase("%d\u001f%s" % [technique_seq, target])
	return true


static func _validate_passive_event(event: Dictionary, unit_by_id: Dictionary,
		initialized: Dictionary) -> bool:
	var keys := PASSIVE_V3_KEYS.duplicate()
	if event.has("technique_event_seq"):
		keys.append("technique_event_seq")
	var actor := String(event.get("actor", ""))
	if not _exact(event, keys) or String(event.get("type", "")) != "passive" \
			or not unit_by_id.has(actor) or not initialized.has(actor) \
			or not _is_nonempty_string(event.get("passive")) \
			or typeof(event.get("event")) != TYPE_STRING \
			or typeof(event.get("fired")) != TYPE_BOOL or not bool(event["fired"]):
		_fail("BattleReport v3 passive payload is invalid")
		return false
	return true


static func _validate_reaction_charge_event(event: Dictionary, index: int,
		passive_events: Dictionary) -> bool:
	var keys := REACTION_CHARGE_V3_KEYS.duplicate()
	if event.has("technique_event_seq"):
		keys.append("technique_event_seq")
	if not _exact(event, keys) or String(event.get("type", "")) != "reaction_charge_spent" \
			or index <= 0 or not passive_events.has(index - 1):
		_fail("BattleReport v3 reaction charge lacks its immediately preceding passive")
		return false
	var passive: Dictionary = passive_events[index - 1]
	var has_technique := event.has("technique_event_seq")
	if String(event.get("actor", "")) != String(passive.get("actor", "")) \
			or String(event.get("passive", "")) != String(passive.get("passive", "")) \
			or int(event.get("turn", -1)) != int(passive.get("turn", -2)) \
			or has_technique != passive.has("technique_event_seq") \
			or (has_technique and int(event["technique_event_seq"]) \
					!= int(passive["technique_event_seq"])):
		_fail("BattleReport v3 reaction charge does not bind its passive")
		return false
	return true


static func _passive_ledger_key(actor: String, passive_id: String, technique_seq: int) -> String:
	return "%s\u001f%s\u001f%d" % [actor, passive_id, technique_seq]


static func _event_matches_open_passive_run(event: Dictionary,
		passive_fires: Dictionary) -> bool:
	if not ["shield", "status_applied", "status_resisted", "status_removed"].has(
			String(event.get("type", ""))):
		return false
	var source := String(event.get("source", ""))
	if not source.begins_with("passive:"):
		return false
	var passive_id := source.substr("passive:".length())
	var key := _passive_ledger_key(String(event.get("actor", "")), passive_id,
		int(event.get("technique_event_seq", -1)))
	return passive_fires.has(key) and int(passive_fires[key]) == int(event.get("seq", -1))


static func _validate_passive_consequence_source(event: Dictionary,
		passive_fires: Dictionary) -> bool:
	var source := String(event.get("source", ""))
	var actor := String(event.get("actor", ""))
	var prefix := "passive:"
	if not source.begins_with(prefix) or source.length() <= prefix.length():
		_fail("BattleReport v3 passive consequence source is invalid")
		return false
	var passive_id := source.substr(prefix.length())
	var key := _passive_ledger_key(actor, passive_id,
		int(event.get("technique_event_seq", -1)))
	if not passive_fires.has(key) or int(passive_fires[key]) != int(event.get("seq", -1)):
		_fail("BattleReport v3 passive consequence lacks its fired/charged source")
		return false
	passive_fires[key] = int(event["seq"]) + 1
	return true


static func _validate_unscoped_passive_consequence(event: Dictionary,
		passive_fires: Dictionary) -> bool:
	if String(event.get("source", "")).begins_with("skill:"):
		_fail("BattleReport v3 direct skill consequence lacks technique_event_seq")
		return false
	return _validate_passive_consequence_source(event, passive_fires)


static func _validate_consequence_binding(event: Dictionary, technique_by_seq: Dictionary,
		unit_by_id: Dictionary, resolved_action_targets: Dictionary,
		buff_used_techniques: Dictionary, passive_fires: Dictionary) -> bool:
	var technique_seq := int(event["technique_event_seq"])
	var technique: Dictionary = technique_by_seq[technique_seq]
	var participants: Dictionary = {String(technique["actor"]): true}
	for target_v in technique["target_ids"]:
		participants[String(target_v)] = true
	for key in ["actor", "target", "by"]:
		if event.has(key) and not participants.has(String(event[key])):
			_fail("BattleReport v3 consequence unit does not belong to its technique")
			return false
	var kind := String(event["type"])
	var action_kind := String(technique["action_kind"])
	var technique_actor := String(technique["actor"])
	var technique_targets: Array = technique["target_ids"]
	var hostile_action := ["basic_attack", "skill_attack", "control"].has(action_kind)
	if ["hit", "miss", "damage"].has(kind):
		var actor := String(event.get("actor", ""))
		var target := String(event.get("target", ""))
		var technique_skill_v: Variant = technique.get("skill_id")
		var expected_skill := "basic_attack" if technique_skill_v == null \
			else String(technique_skill_v)
		if not hostile_action \
				or actor != technique_actor \
				or not technique_targets.has(target) \
				or String((unit_by_id[actor] as Dictionary)["side"]) \
						== String((unit_by_id[target] as Dictionary)["side"]):
			_fail("BattleReport v3 hit/miss/damage does not bind its hostile technique")
			return false
		var result_key := "%d\u001f%s" % [technique_seq, target]
		if ["hit", "miss"].has(kind):
			if String(event.get("skill", "")) != expected_skill:
				_fail("BattleReport v3 hit/miss skill does not bind its technique")
				return false
			if resolved_action_targets.has(result_key):
				_fail("BattleReport v3 technique target has duplicate hit/miss results")
				return false
			resolved_action_targets[result_key] = kind
		elif not resolved_action_targets.has(result_key) \
				or String(resolved_action_targets[result_key]) != "hit":
			_fail("BattleReport v3 damage lacks its preceding hit")
			return false
	elif kind == "death":
		var dead := String(event.get("actor", ""))
		if not hostile_action or String(event.get("by", "")) != technique_actor \
				or not technique_targets.has(dead) \
				or String(resolved_action_targets.get("%d\u001f%s" % [technique_seq, dead], "")) != "hit":
			_fail("BattleReport v3 death does not bind its hostile technique")
			return false
	elif kind == "reflect_damage":
		var reflector := String(event.get("actor", ""))
		if not hostile_action or String(event.get("target", "")) != technique_actor \
				or not technique_targets.has(reflector) \
				or String(resolved_action_targets.get("%d\u001f%s" % [technique_seq, reflector], "")) != "hit" \
				or not _is_int(event.get("amount")) or int(event["amount"]) <= 0 \
				or not _is_int(event.get("absorbed")) or int(event["absorbed"]) < 0 \
				or not _is_int(event.get("hp_loss")) or int(event["hp_loss"]) < 0 \
				or int(event["amount"]) != int(event["absorbed"]) + int(event["hp_loss"]):
			_fail("BattleReport v3 reflect_damage does not reverse its hostile technique")
			return false
	elif kind == "damage_immune":
		var immune_actor := String(event.get("actor", ""))
		var immune_target := String(event.get("target", ""))
		var direct := immune_actor == technique_actor and technique_targets.has(immune_target)
		var reflected := immune_target == technique_actor and technique_targets.has(immune_actor)
		var guarded_target := immune_target if direct else immune_actor
		if not hostile_action or (not direct and not reflected) \
				or String(resolved_action_targets.get("%d\u001f%s" % [technique_seq, guarded_target], "")) != "hit":
			_fail("BattleReport v3 damage_immune does not bind its hostile technique")
			return false
	elif kind == "buff_used":
		if not ["buff", "heal"].has(action_kind) \
				or String(event.get("actor", "")) != technique_actor \
				or String(event.get("skill", "")) != String(technique["skill_id"]) \
				or buff_used_techniques.has(technique_seq):
			_fail("BattleReport v3 buff_used does not bind one buff/heal technique")
			return false
		buff_used_techniques[technique_seq] = true
	elif ["shield", "status_applied", "status_resisted", "status_removed"].has(kind):
		var effect_actor := String(event.get("actor", ""))
		var source := String(event.get("source", ""))
		if source.begins_with("skill:"):
			var expected_source := "skill:" + String(technique.get("skill_id", ""))
			if source != expected_source or not technique_targets.has(effect_actor):
				_fail("BattleReport v3 direct skill consequence does not bind its authored target")
				return false
		elif source.begins_with("passive:"):
			if not _validate_passive_consequence_source(event, passive_fires):
				return false
		else:
			_fail("BattleReport v3 effect consequence source is not skill/passive bound")
			return false
	return true


static func _normalized_spatial_position(raw: Variant, arena: TacticalMapSpec) -> Variant:
	if typeof(raw) != TYPE_DICTIONARY or not _exact(raw, PackedStringArray(["zone", "cell"])):
		_fail("BattleReport v3 position must be exact {zone,cell}")
		return null
	var cell := _cell_array((raw as Dictionary).get("cell"))
	var position := {"zone": String((raw as Dictionary).get("zone", "")), "cell": cell}
	if cell.is_empty() or not arena.is_position(position):
		_fail("BattleReport v3 position is outside the arena")
		return null
	return position


static func _normalize_position_sequence(raw: Variant, arena: TacticalMapSpec) -> Variant:
	if typeof(raw) != TYPE_ARRAY:
		_fail("BattleReport v3 path positions must be an array")
		return null
	var out: Array = []
	for position_v in raw:
		var normalized_v: Variant = _normalized_spatial_position(position_v, arena)
		if normalized_v == null:
			return null
		out.append(normalized_v)
	return out


static func _path_edges_are_legal(path: Array, arena: TacticalMapSpec) -> bool:
	for index in range(1, path.size()):
		if not arena.positions_adjacent(path[index - 1], path[index]):
			_fail("BattleReport v3 path contains a diagonal/non-adjacent edge")
			return false
		if arena.movement_cost(path[index]) <= 0:
			_fail("BattleReport v3 path crosses a blocked obstacle")
			return false
	return true


static func _validate_declared_avoided_refs(raw: Variant, planned: Array,
		arena: TacticalMapSpec) -> bool:
	if typeof(raw) != TYPE_ARRAY:
		_fail("BattleReport v3 obstacle_refs_avoided must be an array")
		return false
	var refs: Array = raw
	var sorted_refs := refs.duplicate()
	sorted_refs.sort()
	if refs != sorted_refs:
		_fail("BattleReport v3 obstacle_refs_avoided must be sorted")
		return false
	var seen: Dictionary = {}
	for key_v in refs:
		if typeof(key_v) != TYPE_STRING or seen.has(String(key_v)):
			_fail("BattleReport v3 obstacle_refs_avoided contains a duplicate/invalid key")
			return false
		seen[String(key_v)] = true
		var found: Dictionary = {}
		for obstacle_v in arena.obstacles:
			if String((obstacle_v as Dictionary)["key"]) == String(key_v):
				found = obstacle_v
				break
		if found.is_empty():
			_fail("BattleReport v3 obstacle_refs_avoided cites an unknown obstacle")
			return false
	# This projector intentionally does not run pathfinding or counterfactual
	# simulation.  Optimality and truth-set computation belong to BattleSim; the
	# replay only closes declared obstacle ids and rejects the impossible claim
	# that a traversed obstacle was simultaneously avoided.
	for obstacle_v in arena.obstacles:
		var obstacle: Dictionary = obstacle_v
		var obstacle_position := {"zone": String(obstacle["zone"]),
			"cell": (obstacle["cell"] as Array).duplicate()}
		if planned.has(obstacle_position) and refs.has(String(obstacle["key"])):
			_fail("BattleReport v3 traversed obstacle cannot be declared avoided")
			return false
	return true


static func _position_in_band(position: Dictionary, band: Dictionary) -> bool:
	return (band.get("positions", []) as Array).has(position)


static func _position_owned_by(positions: Dictionary, position: Dictionary,
		uid: String, arena: TacticalMapSpec) -> bool:
	return arena.is_position(position) \
			and String(positions.get(arena.position_key(position), "")) == uid


static func _release_replay_unit(uid: String, unit_by_id: Dictionary,
		positions: Dictionary, active_uses: Dictionary, contacts: Dictionary,
		arena: TacticalMapSpec) -> void:
	if unit_by_id.has(uid):
		var position := _unit_dto_position(unit_by_id[uid])
		if arena.is_position(position) \
				and String(positions.get(arena.position_key(position), "")) == uid:
			positions.erase(arena.position_key(position))
	active_uses.erase(uid)
	_invalidate_replay_contacts(contacts, uid)


static func _invalidate_replay_contacts(contacts: Dictionary, uid: String) -> void:
	for key_v in contacts:
		var key := String(key_v)
		var contact: Dictionary = contacts[key]
		if String(contact.get("actor", "")) == uid or String(contact.get("target", "")) == uid:
			contact["valid"] = false
			contacts[key] = contact


static func _unit_dto_position(unit: Dictionary) -> Dictionary:
	return {"zone": String(unit["zone"]), "cell": (unit["cell"] as Array).duplicate()}


static func _append_normal_v3(event: Dictionary, original_seq: int, normal_events: Array,
		normal_event_map: Array) -> void:
	normal_events.append(event.duplicate(true))
	normal_event_map.append(original_seq)


static func _add_spatial_beat(beats: Array, event: Dictionary, kind: String,
		actor: String, target: String, skill: String, cue: String, updates: Array,
		position_updates: Array) -> void:
	var beat := _spatial_beat(event, kind, actor, target, skill, cue)
	beat["unit_updates"] = updates
	beat["position_updates"] = position_updates
	beats.append(beat)


static func _spatial_beat(event: Dictionary, kind: String, actor: String,
		target: String, skill: String, cue: String) -> Dictionary:
	return {"seq": 0, "turn": int(event["turn"]), "kind": kind, "actor_id": actor,
		"target_id": target, "skill_id": skill, "amount": 0, "text": "",
		"source_event_refs": [int(event["seq"])], "unit_updates": [], "position_updates": [],
		"animation_cue": cue, "planned_positions": [], "obstacle_key": "", "use_kind": ""}


static func _upgrade_spatial_beat(beat: Dictionary) -> void:
	beat["animation_cue"] = ""
	beat["planned_positions"] = []
	beat["obstacle_key"] = ""
	beat["use_kind"] = ""


static func _beat_first_ref(beat: Dictionary) -> int:
	var refs: Array = beat["source_event_refs"]
	return int(refs[0]) if not refs.is_empty() else 2147483647


static func _valid_cue(value: String) -> bool:
	if value.is_empty() or value[0] < "a" or value[0] > "z":
		return false
	for index in range(1, value.length()):
		var character := value[index]
		if not ((character >= "a" and character <= "z") or (character >= "0" and character <= "9") or character == "_"):
			return false
	return true


static func _prepare_units(outcome: Dictionary, setup: EncounterSetup, report: Dictionary) -> Variant:
	if not _exact(outcome, OUTCOME_KEYS):
		return _fail("BattleReport.outcome keys do not match schema v1")
	if not _is_int(outcome["schema_version"]) or int(outcome["schema_version"]) != BattleSim.OUTCOME_SCHEMA_VERSION:
		return _fail("BattleReport.outcome schema_version is incompatible")
	if String(outcome["result"]) != String(report["result"]) \
			or String(outcome["objective_result"]) != String(report["objective_result"]) \
			or not _is_int(outcome["turns"]) or int(outcome["turns"]) != int(report["turns"]):
		return _fail("BattleReport and outcome result metadata disagree")
	if typeof(outcome["units"]) != TYPE_ARRAY or typeof(outcome["casualties"]) != TYPE_DICTIONARY \
			or typeof(outcome["kills"]) != TYPE_DICTIONARY:
		return _fail("BattleReport.outcome units/casualties/kills have invalid types")
	if (outcome["units"] as Array).size() != setup.units.size():
		return _fail("BattleReport.outcome units do not close over setup")

	var setup_by_id: Dictionary = {}
	for setup_unit_v in setup.units:
		var setup_unit: Dictionary = setup_unit_v
		setup_by_id[String(setup_unit["id"])] = setup_unit
	var seen: Dictionary = {}
	var units: Array = []
	var ledger: Dictionary = {}
	var hp_max: Dictionary = {}
	var outcomes: Dictionary = {}
	for raw_v in outcome["units"]:
		if typeof(raw_v) != TYPE_DICTIONARY:
			return _fail("BattleReport.outcome unit must be a dictionary")
		var raw: Dictionary = raw_v
		if not _exact(raw, OUTCOME_UNIT_KEYS):
			return _fail("BattleReport.outcome unit keys do not match schema v1")
		var uid := String(raw.get("id", ""))
		if uid.is_empty() or seen.has(uid) or not setup_by_id.has(uid):
			return _fail("BattleReport.outcome unit identity is invalid")
		var setup_unit: Dictionary = setup_by_id[uid]
		if String(raw.get("side", "")) != String(setup_unit["side"]):
			return _fail("BattleReport.outcome unit side does not match setup")
		for key in ["hp", "hp_start", "hp_max"]:
			if not _is_int(raw.get(key)):
				return _fail("BattleReport.outcome unit hp fields must be integers")
		if int(raw["hp_start"]) < 0 or int(raw["hp_max"]) <= 0:
			return _fail("BattleReport.outcome unit hp bounds are invalid")
		seen[uid] = true
		ledger[uid] = int(raw["hp_start"])
		hp_max[uid] = int(raw["hp_max"])
		outcomes[uid] = maxi(int(raw["hp"]), 0)
		units.append({
			"unit_id": uid,
			"character_id": String(raw.get("character_id", "")),
			"side": String(raw["side"]),
			"zone": String(setup_unit["zone"]),
			"cell": (setup_unit["cell"] as Array).duplicate(),
			"wave": int(setup_unit["wave"]),
			"hp_start": int(raw["hp_start"]),
			"hp_max": int(raw["hp_max"]),
		})
	return {"units": units, "ledger": ledger, "hp_max": hp_max, "outcomes": outcomes}


static func _project_events(events: Array, ledger: Dictionary, hp_max: Dictionary,
		outcomes: Dictionary, expected_result: String, units: Array, arena: TacticalMapSpec) -> Variant:
	var beats: Array = []
	var result_count := 0
	var i := 0
	while i < events.size():
		if typeof(events[i]) != TYPE_DICTIONARY:
			return _fail("BattleReport event must be a dictionary")
		var event: Dictionary = events[i]
		if not _is_int(event.get("turn")) or typeof(event.get("type")) != TYPE_STRING:
			return _fail("BattleReport event turn/type is invalid")
		var kind := String(event["type"])
		if not EVENT_TYPES.has(kind):
			return _fail("BattleReport contains unknown event type '%s'" % kind)
		if not _validate_refs(event, ledger):
			return null
		match kind:
			"turn_start":
				beats.append(_beat(beats.size(), int(event["turn"]), "turn", "", "", "", 0,
					String(SkeletonBattleLog.UI["turn"]) % [int(event["turn"])], [i], []))
			"hit":
				if i + 1 >= events.size() or typeof(events[i + 1]) != TYPE_DICTIONARY:
					return _fail("hit event must be followed by damage")
				var damage: Dictionary = events[i + 1]
				if String(damage.get("type", "")) != "damage" \
						or int(damage.get("turn", -1)) != int(event["turn"]) \
						or String(damage.get("actor", "")) != String(event.get("actor", "")) \
						or String(damage.get("target", "")) != String(event.get("target", "")):
					return _fail("hit/damage adjacency does not match")
				if not _validate_refs(damage, ledger):
					return null
				var hp_loss_v: Variant = damage.get("hp_loss")
				var lifesteal_v: Variant = damage.get("lifesteal", 0)
				if not _is_int(hp_loss_v) or not _is_int(lifesteal_v) or int(hp_loss_v) < 0 or int(lifesteal_v) < 0:
					return _fail("damage hp_loss/lifesteal is invalid")
				var actor := String(event["actor"])
				var target := String(event["target"])
				ledger[target] = int(ledger[target]) - int(hp_loss_v)
				var updates: Array = [_update(target, maxi(int(ledger[target]), 0), "hit")]
				var heal := mini(int(lifesteal_v), maxi(int(hp_max[actor]) - int(ledger[actor]), 0))
				if heal > 0:
					ledger[actor] = int(ledger[actor]) + heal
					updates.append(_update(actor, maxi(int(ledger[actor]), 0), "attack"))
				var hp_loss := int(hp_loss_v)
				var absorbed := int(damage.get("absorbed", 0))
				var display := String(SkeletonBattleLog.UI["fx_absorbed"]) % [absorbed] \
					if absorbed > 0 and hp_loss <= 0 else "-%d%s" % [hp_loss, _breakdown_suffix(damage.get("damage_breakdown", []))]
				beats.append(_beat(beats.size(), int(event["turn"]), "hit", actor, target,
					String(event.get("skill", "")), hp_loss, display, [i, i + 1], updates))
				i += 1
			"damage":
				return _fail("orphan damage event is not playable")
			"miss":
				beats.append(_beat(beats.size(), int(event["turn"]), "miss", String(event["actor"]),
					String(event["target"]), String(event.get("skill", "")), 0,
					String(SkeletonBattleLog.UI["miss"]), [i], []))
			"shield":
				if not _is_int(event.get("amount")):
					return _fail("shield amount must be an integer")
				beats.append(_beat(beats.size(), int(event["turn"]), "shield", String(event["actor"]), "", "",
					int(event["amount"]), String(SkeletonBattleLog.UI["fx_shield"]) % [int(event["amount"])], [i], []))
			"status_dot":
				if not _is_int(event.get("amount")) or int(event["amount"]) < 0:
					return _fail("status_dot amount is invalid")
				var dotted := String(event["actor"])
				ledger[dotted] = int(ledger[dotted]) - int(event["amount"])
				beats.append(_beat(beats.size(), int(event["turn"]), "dot", dotted, dotted, "",
					int(event["amount"]), "-%d" % [int(event["amount"])], [i],
					[_update(dotted, maxi(int(ledger[dotted]), 0), "hit")]))
			"reflect_damage":
				if not _is_int(event.get("hp_loss")) or int(event["hp_loss"]) < 0:
					return _fail("reflect_damage hp_loss is invalid")
				var reflected_target := String(event["target"])
				ledger[reflected_target] = int(ledger[reflected_target]) - int(event["hp_loss"])
				beats.append(_beat(beats.size(), int(event["turn"]), "reflect", String(event["actor"]),
					reflected_target, "", int(event["hp_loss"]), "-%d" % [int(event["hp_loss"])], [i],
					[_update(reflected_target, maxi(int(ledger[reflected_target]), 0), "hit")]))
			"death":
				var dead := String(event["actor"])
				beats.append(_beat(beats.size(), int(event["turn"]), "death", String(event.get("by", "")), dead,
					"", 0, String(SkeletonBattleLog.UI["fx_dead"]), [i],
					[_update(dead, maxi(int(ledger[dead]), 0), "down")]))
			"stunned":
				beats.append(_beat(beats.size(), int(event["turn"]), "stun", String(event["actor"]), "", "", 0,
					String(SkeletonBattleLog.UI["fx_stun"]), [i], []))
			"escape":
				beats.append(_beat(beats.size(), int(event["turn"]), "escape", String(event["actor"]), "", "", 0,
					String(SkeletonBattleLog.UI["fx_escape"]), [i], []))
			"damage_immune":
				beats.append(_beat(beats.size(), int(event["turn"]), "immune", String(event["actor"]),
					String(event.get("target", "")), String(event.get("skill", "")), 0, "0", [i], []))
			"move":
				var movement: Variant = _validate_movement(event, units, arena)
				if movement == null:
					return null
				var move_beat: Dictionary = _beat(beats.size(), int(event["turn"]), "move_cue", String(event["actor"]), "", "", 0, "", [i], [])
				move_beat["position_updates"] = [movement]
				beats.append(move_beat)
			"reinforce":
				beats.append(_beat(beats.size(), int(event["turn"]), "reinforce", String(event["actor"]), "", "", 0, "", [i], []))
			"buff_used":
				beats.append(_beat(beats.size(), int(event["turn"]), "action", String(event["actor"]), "",
					String(event.get("skill", "")), 0, "", [i], []))
			"status_applied", "status_resisted", "passive", "escape_progress":
				beats.append(_beat(beats.size(), int(event["turn"]), kind, String(event.get("actor", "")), "", "", 0, "", [i], []))
			"result":
				result_count += 1
				if i != events.size() - 1 or String(event.get("result", "")) != expected_result:
					return _fail("result event must be last and match report")
				var settle: Array = []
				for uid_v in outcomes:
					var uid := String(uid_v)
					if int(outcomes[uid]) <= 0:
						settle.append(_update(uid, 0, "down"))
				beats.append(_beat(beats.size(), int(event["turn"]), "result", "", "", "", 0, "", [i], settle))
			# decision/removal/tick/expired/reaction/idle are validated but intentionally quiet.
		i += 1
	if result_count != 1:
		return _fail("BattleReport must contain exactly one result event")
	for uid_v in outcomes:
		var uid := String(uid_v)
		if maxi(int(ledger[uid]), 0) != int(outcomes[uid]):
			return _fail("BattleReport HP replay does not reconcile for '%s'" % uid)
	return beats


static func _validate_movement(event: Dictionary, units: Array, arena: TacticalMapSpec) -> Variant:
	if typeof(event.get("movement_schema_version")) != TYPE_INT or int(event["movement_schema_version"]) != BattleSim.MOVEMENT_PAYLOAD_SCHEMA_VERSION:
		return _fail("move movement_schema_version is incompatible")
	for key in ["from_zone", "to_zone"]:
		if typeof(event.get(key)) != TYPE_STRING or String(event[key]).is_empty():
			return _fail("move %s must be a non-empty zone" % key)
	for key in ["from_cell", "to_cell"]:
		var cell: Variant = event.get(key)
		if typeof(cell) != TYPE_ARRAY or cell.size() != 2 or typeof(cell[0]) != TYPE_INT or typeof(cell[1]) != TYPE_INT:
			return _fail("move %s must be [int,int]" % key)
	var actor := String(event.get("actor", ""))
	for unit_v in units:
		var unit: Dictionary = unit_v
		if String(unit["unit_id"]) != actor:
			continue
		if String(unit["zone"]) != String(event["from_zone"]) or unit["cell"] != event["from_cell"]:
			return _fail("move from position does not match replay state")
		if not _cell_in_zone(arena, String(event["to_zone"]), event["to_cell"]):
			return _fail("move destination cell is outside topology")
		if String(event["from_zone"]) != String(event["to_zone"]) and not _zones_touch(arena, String(event["from_zone"]), String(event["to_zone"])):
			return _fail("move transition crosses non-adjacent zones")
		unit["zone"] = String(event["to_zone"])
		unit["cell"] = (event["to_cell"] as Array).duplicate()
		return {"unit_id": actor, "zone": unit["zone"], "cell": unit["cell"]}
	return _fail("move actor is unknown")


static func _reconcile_final_positions(final_state: Dictionary, units: Array) -> bool:
	var final_units: Variant = final_state.get("units", null)
	if typeof(final_units) != TYPE_DICTIONARY:
		_fail("BattleReport.final_state.units must be a dictionary")
		return false
	for unit_v in units:
		var unit: Dictionary = unit_v
		var uid := String(unit["unit_id"])
		# A wave that never received its authored reinforce event is deliberately
		# absent from the replay position ledger. Its setup position is not part of
		# this projector input, so final_state cannot be used to invent one.
		if (unit["cell"] as Array).is_empty():
			continue
		var raw: Variant = final_units.get(uid, null)
		if typeof(raw) != TYPE_DICTIONARY:
			_fail("BattleReport.final_state is missing unit '%s'" % uid)
			return false
		var final_unit: Dictionary = raw
		if typeof(final_unit.get("zone")) != TYPE_STRING:
			_fail("BattleReport.final_state unit '%s' zone is invalid" % uid)
			return false
		var final_cell := _cell_array(final_unit.get("cell", null))
		if final_cell.is_empty() or String(unit["zone"]) != String(final_unit["zone"]) \
				or (unit["cell"] as Array) != final_cell:
			_fail("BattleReport replay/final_state position mismatch for '%s'" % uid)
			return false
	return true


static func _cell_array(raw: Variant) -> Array:
	if typeof(raw) == TYPE_DICTIONARY and raw.has("x") and raw.has("y") \
			and typeof(raw["x"]) == TYPE_INT and typeof(raw["y"]) == TYPE_INT:
		return [int(raw["x"]), int(raw["y"])]
	if typeof(raw) == TYPE_ARRAY and raw.size() == 2 \
		and typeof(raw[0]) == TYPE_INT and typeof(raw[1]) == TYPE_INT:
		return [int(raw[0]), int(raw[1])]
	return []


static func _cell_in_zone(arena: TacticalMapSpec, zone_id: String, cell: Array) -> bool:
	for zone in arena.zones:
		if String(zone["id"]) == zone_id:
			return int(cell[0]) >= 0 and int(cell[0]) < int(zone["width"]) and int(cell[1]) >= 0 and int(cell[1]) < int(zone["height"])
	return false


static func _zones_touch(arena: TacticalMapSpec, a: String, b: String) -> bool:
	for edge in arena.contact_edges:
		if (String(edge["a"]) == a and String(edge["b"]) == b) or (String(edge["a"]) == b and String(edge["b"]) == a):
			return true
	return false


static func _validate_refs(event: Dictionary, units: Dictionary) -> bool:
	for key in ["actor", "target", "by"]:
		if not event.has(key):
			continue
		if typeof(event[key]) != TYPE_STRING or String(event[key]).is_empty() or not units.has(String(event[key])):
			_fail("BattleReport event %s references an unknown unit" % key)
			return false
	return true


static func _beat(seq: int, turn: int, kind: String, actor_id: String, target_id: String,
		skill_id: String, amount: int, text: String, refs: Array, updates: Array) -> Dictionary:
	return {"seq": seq, "turn": turn, "kind": kind, "actor_id": actor_id,
		"target_id": target_id, "skill_id": skill_id, "amount": amount, "text": text,
		"source_event_refs": refs, "unit_updates": updates, "position_updates": []}


static func _update(unit_id: String, hp_after: int, gesture: String) -> Dictionary:
	return {"unit_id": unit_id, "hp_after": hp_after, "gesture": gesture}


static func _breakdown_suffix(stages_v: Variant) -> String:
	if typeof(stages_v) != TYPE_ARRAY:
		return ""
	var diffs: Array = []
	var stages: Array = stages_v
	for idx in stages.size():
		if typeof(stages[idx]) != TYPE_DICTIONARY:
			continue
		var d: Dictionary = stages[idx]
		var diff := absi(int(d.get("after", 0)) - int(d.get("before", 0)))
		if diff > 0:
			diffs.append({"stage": String(d.get("stage", "")), "diff": diff, "idx": idx})
	diffs.sort_custom(func(a: Dictionary, b: Dictionary) -> bool:
		return int(a["diff"]) > int(b["diff"]) if int(a["diff"]) != int(b["diff"]) else int(a["idx"]) < int(b["idx"]))
	var tags: Array[String] = []
	for i in range(mini(TOP_BREAKDOWN, diffs.size())):
		var stage := String(diffs[i]["stage"])
		tags.append("%s%d" % [String(SkeletonBattleLog.STAGE_TEXT.get(stage, stage)), int(diffs[i]["diff"])])
	return "(" + "·".join(tags) + ")" if not tags.is_empty() else ""


static func _exact(value: Dictionary, keys: PackedStringArray) -> bool:
	if value.size() != keys.size():
		return false
	for key in keys:
		if not value.has(key):
			return false
	return true


static func _is_int(value: Variant) -> bool:
	return typeof(value) == TYPE_INT


static func _is_nonempty_string(value: Variant) -> bool:
	return typeof(value) == TYPE_STRING and not String(value).is_empty()


static func _fail(message: String) -> Variant:
	push_error("SkeletonBattleReplay: " + message)
	return null


## Validate published consequences, without choosing actions or rerunning combat.
## DOT/reflect casualties need not have a death event; only credited kills do.
static func _spatial_outcome_matches_final(report: Dictionary) -> bool:
	var final: Dictionary = report["final_state"]
	if StateHash.of(final) != String(report["final_state_hash"]) \
			or not final.get("units", null) is Dictionary:
		return false
	var states: Dictionary = final["units"]
	var outcome: Dictionary = report["outcome"]
	var units: Array = outcome["units"]
	if units.size() != states.size():
		return false
	var credited: Dictionary = {}
	for event_v in report["events"]:
		if not event_v is Dictionary:
			return false
		var event: Dictionary = event_v
		if String(event.get("type", "")) == "death":
			var victim: Variant = event.get("actor", null)
			var by: Variant = event.get("by", "")
			if not victim is String or not by is String:
				return false
			if not credited.has(victim): credited[victim] = by
	var casualties := {"player": [], "enemy": []}
	var kills := {"player": [], "enemy": []}
	for row_v in units:
		var row: Dictionary = row_v
		var uid := String(row["id"])
		var side := String(row["side"])
		if not states.get(uid, null) is Dictionary:
			return false
		var state: Dictionary = states[uid]
		if state.get("side", null) != side or state.get("onfield", null) != row["onfield"]:
			return false
		for field in ["hp", "hp_max", "qi", "qi_max"]:
			if not _is_int(row.get(field)) or not _is_int(state.get(field)) \
					or int(row[field]) != int(state[field]):
				return false
		var hp := int(row["hp"])
		if row["alive"] != (hp > 0) or not _is_int(row.get("hp_lost")) \
				or int(row["hp_lost"]) != maxi(int(row["hp_start"]) - maxi(hp, 0), 0):
			return false
		if not _is_int(state.get("escape_progress")) or not _is_int(state.get("escape_threshold")) \
				or row["escaped"] != (hp > 0 and int(state["escape_progress"]) >= int(state["escape_threshold"])):
			return false
		var by := String(credited.get(uid, ""))
		if typeof(row.get("killed_by")) != TYPE_STRING or row["killed_by"] != by:
			return false
		if hp <= 0:
			(casualties[side] as Array).append(uid)
			if not by.is_empty():
				if not states.get(by, null) is Dictionary:
					return false
				var killer_side := String((states[by] as Dictionary).get("side", ""))
				if not kills.has(killer_side): return false
				(kills[killer_side] as Array).append(uid)
	return outcome["casualties"] == casualties and outcome["kills"] == kills
