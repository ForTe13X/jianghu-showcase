class_name BuildWorkspaceDTO
extends RefCounted
## Presentation grammar only. Valid DTOs cannot authorize any world mutation.

const SHAPES := {
	"Workspace": {"schema_version":"one","session_id":"s","base_binding":"s","content_binding":"s","mode":"e:ready,legacy_read_only,pending_read_only,terminal_read_only,unavailable","actor":"Actor","slot_rows":"a:Slot","instance_rows":"a:Instance","stack_rows":"a:Stack","mindlaw_rows":"a:Mindlaw","meridian":"Meridian","technique_rows":"a:Technique","profile_rows":"a:Profile","applied_profile_id":"s","applied_selection":"Selection","applied_matches_saved":"b","actions":"Actions"},
	"Actor":{"actor_id":"s","label":"s","visual_key":"s","stat_rows":"a:Stat"},
	"Slot":{"slot_id":"s","label":"s","visual_key":"s","side":"e:left,right","order":"i","equipped_instance_id":"s","occupied_by_instance_id":"s","compatible_instance_ids":"a:s"},
	"Instance":{"instance_id":"s","definition_id":"s","label":"s","variant_label":"s","distinguishing_label":"s","visual_key":"s","category_id":"s","source_summary":"s","equipped_slot_ids":"a:s","requirement_rows":"a:Info","affix_rows":"a:Effect","set_part_rows":"a:SetPart","choice":"Action"},
	"Stack":{"definition_id":"s","label":"s","visual_key":"s","category_id":"s","count":"i","learning_action_id":"s","quote_binding":"s","learn":"Action"},
	"Mindlaw":{"mindlaw_id":"s","label":"s","visual_key":"s","learned":"b","main_choice":"Action","sub_choice":"Action","learning_action_id":"s","quote_binding":"s","requirement_rows":"a:Info","effect_rows":"a:Effect","budget_rows":"a:Info"},
	"Meridian":{"graph_id":"s","node_rows":"a:Node","edge_rows":"a:Edge"},
	"Node":{"node_id":"s","label":"s","visual_key":"s","display_position":"point","learned":"b","choice":"Action","unlock":"Action","quote_binding":"s","prerequisite_rows":"a:Info","exclusive_group":"s","cost_rows":"a:Info","effect_rows":"a:Effect"},
	"Edge":{"from_node_id":"s","to_node_id":"s"},
	"Technique":{"technique_id":"s","source_skill_id":"s","label":"s","category_id":"s","visual_key":"s","learned":"b","placement":"Action","learning_action_id":"s","quote_binding":"s","requirement_rows":"a:Info","stat_rows":"a:Stat","effect_rows":"a:Effect","target_options":"a:Option","condition_options":"a:Option"},
	"Profile":{"profile_id":"s","deck_id":"s","name":"s","selection":"Selection","is_applied":"b","matches_applied":"b","validity":"Action"},
	"Selection":{"equipment_by_slot":"map_s","main_mindlaw_id":"s","sub_mindlaw_id":"s","meridian_node_ids":"a:s","deck_id":"s","cards":"a:Card"},
	"Card":{"occurrence_id":"s","technique_id":"s","target_option_id":"s","condition_option_ids":"a:s"},
	"Actions":{"save_profile":"Action","apply_selection":"Action","delete_profile":"Action","learn":"Action","unlock_meridian":"Action"},
	"Action":{"enabled":"b","reason":"s"},
	"Option":{"option_id":"s","label":"s","enabled":"b","reason":"s"},
	"Info":{"key":"s","label":"s","value":"s","detail":"s"},
	"Stat":{"key":"s","label":"s","unit":"s","value":"i"},
	"Effect":{"effect_id":"s","label":"s","description":"s","source_id":"s","condition_label":"s","budget_label":"s","source_kind":"e:instance,affix,set,mindlaw,meridian,technique","support_status":"e:supported,unmapped,unsupported"},
	"SetPart":{"set_id":"s","part_key":"s","label":"s"},
	"Preview":{"schema_version":"one","session_id":"s","request_id":"s","draft_revision":"i","base_binding":"s","content_binding":"s","status":"e:valid,invalid,stale,unavailable","resolved_selection":"Selection","stat_changes":"a:StatChange","slot_changes":"a:SlotChange","technique_changes":"a:TechniqueChange","set_threshold_changes":"a:SetChange","effect_sources":"a:Effect","budget_rows":"a:Info","cost_rows":"a:Info","errors":"a:Validation","save":"Action","apply":"Action"},
	"StatChange":{"key":"s","label":"s","unit":"s","before":"i","after":"i","delta":"i"},
	"SlotChange":{"slot_id":"s","before_instance_id":"s","after_instance_id":"s","occupied_by_instance_id":"s"},
	"TechniqueChange":{"technique_id":"s","stat_changes":"a:StatChange","effect_sources":"a:Effect"},
	"SetChange":{"set_id":"s","label":"s","before_parts":"i","after_parts":"i","thresholds":"a:Threshold"},
	"Threshold":{"required_parts":"i","before_active":"b","after_active":"b","effect_rows":"a:Effect"},
	"Validation":{"code":"s","field_key":"s","subject_id":"s","message":"s"},
	"Commit":{"schema_version":"one","session_id":"s","request_id":"s","draft_revision":"i","status":"e:committed,no_change,rejected,stale_base,save_failed","diagnostic":"s","receipt_id":"s","profile_id":"s","projection":"Workspace?"}
}

const SLOT_IDS := ["main_hand","off_hand","armor","accessory","trinket","head","wrist","gloves","belt","feet","cloak","neck","ring_left","ring_right","talisman_left","talisman_right"]

static func validate(value: Variant, shape: String = "Workspace") -> String:
	return _check(value, shape, shape, 0)

static func _check(value: Variant, shape: String, where: String, depth: int) -> String:
	if depth > 24:
		return where + ": nesting limit"
	if shape.ends_with("?"):
		return "" if value == null else _check(value, shape.left(-1), where, depth + 1)
	if shape == "s":
		return "" if typeof(value) == TYPE_STRING and value.length() <= 4096 else where + ": String required"
	if shape == "i" or shape == "one":
		return "" if typeof(value) == TYPE_INT and (shape != "one" or value == 1) else where + ": integer required"
	if shape == "b":
		return "" if typeof(value) == TYPE_BOOL else where + ": bool required"
	if shape.begins_with("e:"):
		return "" if typeof(value) == TYPE_STRING and shape.substr(2).split(",").has(value) else where + ": enum required"
	if shape == "point":
		return "" if value is Array and value.size() == 2 and typeof(value[0]) == TYPE_INT and typeof(value[1]) == TYPE_INT else where + ": integer point required"
	if shape == "map_s":
		if not value is Dictionary or value.size() > 128:
			return where + ": bounded map required"
		for key: Variant in value:
			if typeof(key) != TYPE_STRING or typeof(value[key]) != TYPE_STRING:
				return where + ": string map required"
		return ""
	if shape.begins_with("a:"):
		if not value is Array or value.size() > 4096:
			return where + ": bounded Array required"
		for index: int in value.size():
			var error: String = _check(value[index], shape.substr(2), where + "/" + str(index), depth + 1)
			if not error.is_empty():
				return error
		return ""
	if not SHAPES.has(shape) or not value is Dictionary:
		return where + ": object required"
	var fields: Dictionary = SHAPES[shape]
	if value.size() != fields.size():
		return where + ": unexpected or missing fields"
	for key: String in fields:
		if not value.has(key):
			return where + ": missing " + key
		var error: String = _check(value[key], fields[key], where + "/" + key, depth + 1)
		if not error.is_empty():
			return error
	if shape == "Workspace":
		if value["mode"] == "ready" and value["slot_rows"].size() != 16:
			return where + ": current roster requires sixteen slots"
		for pair: Array in [["slot_rows","slot_id"],["instance_rows","instance_id"],["profile_rows","profile_id"],["mindlaw_rows","mindlaw_id"],["technique_rows","technique_id"]]:
			var error: String = _unique(value[pair[0]], pair[1])
			if not error.is_empty():
				return where + "/" + pair[0] + ": " + error
		if value["mode"] == "ready":
			for row: Dictionary in value["slot_rows"]:
				if not SLOT_IDS.has(row["slot_id"]): return where + ": unknown slot"
			if value["applied_selection"]["equipment_by_slot"].size() != 16: return where + ": sixteen equipment references required"
			for slot_id: String in SLOT_IDS:
				if not value["applied_selection"]["equipment_by_slot"].has(slot_id): return where + ": missing equipment reference"
	if shape == "Meridian":
		var error: String = _unique(value["node_rows"],"node_id")
		if not error.is_empty(): return where + ": " + error
		var ids: Array = []
		for row: Dictionary in value["node_rows"]: ids.append(row["node_id"])
		for edge: Dictionary in value["edge_rows"]:
			if not ids.has(edge["from_node_id"]) or not ids.has(edge["to_node_id"]): return where + ": unknown edge endpoint"
	if shape == "Selection":
		return _unique(value["cards"], "occurrence_id")
	if shape == "Commit" and value["status"] in ["committed","no_change"] and value["projection"] == null:
		return where + ": committed projection required"
	return ""

static func _unique(rows: Array, key: String) -> String:
	var seen: Dictionary = {}
	for row: Dictionary in rows:
		var identity: String = row[key]
		if identity.is_empty() or seen.has(identity):
			return "empty/duplicate " + key
		seen[identity] = true
	return ""
