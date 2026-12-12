class_name SkeletonMartialBuildRules
extends RefCounted
## Detached intent/template rules. Loot owns gear; host owns study proof and CAS.

const Catalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const KEYS := ["schema_version", "unlocked_mindlaws", "unlocked_meridians", "current", "profiles", "next_profile_seq", "current_profile_id"]
const CURRENT_KEYS := ["main_mindlaw_id", "sub_mindlaw_id", "meridian_node_ids", "deck_id", "cards"]
const CARD_KEYS := ["occurrence_id", "technique_id", "target_option_id", "condition_option_ids"]
const SLOTS := ["main_hand", "off_hand", "armor", "accessory", "trinket", "head", "wrist", "gloves", "belt", "feet", "cloak", "neck", "ring_left", "ring_right", "talisman_left", "talisman_right"]
const MAX_PROFILES := 128
const MAX_CARDS := 64
const INT64_MAX := 9223372036854775807
const BASELINE_DECK_ID := "rt.deck.player.baseline"


static func new_empty() -> Dictionary:
	var cards: Array = []
	var sources := ["skill.fist.hengsao_qianjun", "skill.palm.hantan_zhang", "skill.hidden_weapon.liuye_feidao", "skill.blade.pofeng_dao"]
	var policies := ["", "nearest_enemy", "priority_controller", "nearest_enemy"]
	for index in sources.size():
		for _copy in 2:
			cards.append({"occurrence_id": "card_%04d" % (cards.size() + 1), "technique_id": sources[index],
				"target_option_id": policies[index], "condition_option_ids": []})
	return {"schema_version": 1, "unlocked_mindlaws": [], "unlocked_meridians": [],
		"current": {"main_mindlaw_id": "mindlaw.tiebushan", "sub_mindlaw_id": "", "meridian_node_ids": [],
			"deck_id": BASELINE_DECK_ID, "cards": cards}, "profiles": {}, "next_profile_seq": 1, "current_profile_id": ""}


static func is_valid(value: Variant) -> bool:
	if not Catalog.exact(value, KEYS) or typeof(value["schema_version"]) != TYPE_INT or value["schema_version"] != 1 \
			or not Catalog.string_list(value["unlocked_mindlaws"], 4096) or not Catalog.string_list(value["unlocked_meridians"], 4096) \
			or not _current_valid(value["current"]) or not value["profiles"] is Dictionary or value["profiles"].size() > MAX_PROFILES \
			or typeof(value["next_profile_seq"]) != TYPE_INT or value["next_profile_seq"] < 1 \
			or not value["current_profile_id"] is String:
		return false
	for id: String in value["unlocked_mindlaws"]:
		if not Catalog.text_id(id, "mindlaw."):
			return false
	for id: String in value["unlocked_meridians"]:
		if not Catalog.text_id(id, "meridian."):
			return false
	if not _deck_allocated(value["current"]["deck_id"], value["next_profile_seq"]):
		return false
	for id: Variant in value["profiles"]:
		var sequence: int = _sequence(id, "build.player.p")
		var profile: Variant = value["profiles"][id]
		if sequence < 1 or sequence >= value["next_profile_seq"] or not Catalog.exact(profile, ["name", "selection"]) \
				or not name_valid(profile["name"]) or not selection_shape_valid(profile["selection"]) \
				or profile["selection"]["deck_id"] != _deck_id(sequence):
			return false
	return value["current_profile_id"].is_empty() or value["profiles"].has(value["current_profile_id"])


static func selection(build: Dictionary, equipped: Dictionary) -> Dictionary:
	var result: Dictionary = build["current"].duplicate(true)
	result["equipment_by_slot"] = equipped.duplicate(true)
	return result


static func selection_shape_valid(value: Variant) -> bool:
	var keys: Array = CURRENT_KEYS.duplicate()
	keys.append("equipment_by_slot")
	if not Catalog.exact(value, keys) or not Catalog.exact(value["equipment_by_slot"], SLOTS):
		return false
	var current: Dictionary = value.duplicate(true)
	current.erase("equipment_by_slot")
	if not _current_valid(current):
		return false
	var assigned: Dictionary = {}
	for slot: String in SLOTS:
		var id: Variant = value["equipment_by_slot"][slot]
		if not id is String or (not id.is_empty() and _sequence(id, "equip.player.i") < 1) \
				or (not id.is_empty() and assigned.has(id)):
			return false
		if not id.is_empty():
			assigned[id] = true
	return true


static func validate_selection(build: Dictionary, inventory: Dictionary, chosen: Variant, catalog: Dictionary) -> Dictionary:
	if not is_valid(build) or not bool(catalog.get("ok", false)) or not selection_shape_valid(chosen):
		return _failed("build selection shape or catalog is invalid")
	if not _deck_admitted(build, chosen["deck_id"]):
		return _failed("deck identity is not the current or a saved profile identity")
	if not inventory.get("instances") is Dictionary or not inventory.get("learned_skills") is Array:
		return _failed("selection requires an instance inventory")
	for slot: String in SLOTS:
		var id: String = chosen["equipment_by_slot"][slot]
		if not id.is_empty() and not inventory["instances"].has(id):
			return _failed("equipment is no longer owned: " + id)
	for role: String in ["main", "sub"]:
		var id: String = chosen[role + "_mindlaw_id"]
		if id.is_empty():
			continue
		if not catalog["mindlaws"].has(id) or (not catalog["mindlaws"][id]["baseline"] and not build["unlocked_mindlaws"].has(id)):
			return _failed("mindlaw is not acquired or mapped: " + id)
	if not chosen["main_mindlaw_id"].is_empty() and chosen["main_mindlaw_id"] == chosen["sub_mindlaw_id"]:
		return _failed("one mindlaw cannot occupy both roles")
	var graph: Dictionary = catalog["meridian_graph"]
	var groups: Dictionary = {}
	for node_id: String in chosen["meridian_node_ids"]:
		if not build["unlocked_meridians"].has(graph["id"]):
			return _failed("meridian graph is not acquired")
		var node := _node(catalog, node_id)
		if node.is_empty() or groups.has(node["exclusive_group"]):
			return _failed("meridian branch is unknown or mutually exclusive")
		groups[node["exclusive_group"]] = true
	var counts: Dictionary = {}
	var ultimate_count := 0
	for card: Dictionary in chosen["cards"]:
		var id: String = card["technique_id"]
		if not catalog["techniques"].has(id):
			return _failed("technique has no admitted realtime mapping: " + id)
		var technique: Dictionary = catalog["techniques"][id]
		if not technique["baseline"] and not inventory["learned_skills"].has(id):
			return _failed("technique is not learned: " + id)
		if not technique["target_option_ids"].has(card["target_option_id"]):
			return _failed("technique target option is unsupported")
		for option: String in card["condition_option_ids"]:
			if not technique["condition_option_ids"].has(option):
				return _failed("technique condition has no admitted mapping")
		if not card["condition_option_ids"].is_empty() and card["target_option_id"].is_empty():
			return _failed("conditional cards require a target policy")
		counts[id] = int(counts.get(id, 0)) + 1
		if technique["rarity"] == "ultimate":
			ultimate_count += 1
		if counts[id] > (1 if technique["rarity"] == "ultimate" else 2) or ultimate_count > 1:
			return _failed("deck repeat or ultimate limit exceeded")
	if catalog["techniques"][chosen["cards"][0]["technique_id"]]["rarity"] != "standard":
		return _failed("opening core must be an ordinary technique")
	return {"ok": true, "diagnostic": ""}


static func validate_current(build: Dictionary, inventory: Dictionary, catalog: Dictionary) -> Dictionary:
	if not is_valid(build) or not inventory.get("equipped") is Dictionary:
		return _failed("current build or inventory is invalid")
	var chosen := selection(build, inventory["equipped"])
	var checked := validate_selection(build, inventory, chosen, catalog)
	if not checked["ok"]:
		return checked
	var id: String = build["current_profile_id"]
	if not id.is_empty() and build["profiles"][id]["selection"] != chosen:
		return _failed("applied profile label disagrees with current configuration")
	return {"ok": true, "diagnostic": ""}


static func edit_selection(build: Dictionary, inventory: Dictionary, chosen: Dictionary, edit: Variant, catalog: Dictionary) -> Dictionary:
	if not selection_shape_valid(chosen) or not edit is Dictionary or not edit.has("kind"):
		return _failed("draft edit shape is invalid")
	var result: Dictionary = chosen.duplicate(true)
	if edit["kind"] == "add_card":
		if not Catalog.exact(edit, ["kind", "technique_id", "target_option_id", "condition_option_ids"]) or result["cards"].size() >= MAX_CARDS:
			return _failed("add-card edit is invalid or deck admission bound reached")
		var used: Dictionary = {}
		for card: Dictionary in result["cards"]:
			used[card["occurrence_id"]] = true
		var occurrence := ""
		for number in range(1, MAX_CARDS + 1):
			var candidate := "card_%04d" % number
			if not used.has(candidate):
				occurrence = candidate
				break
		result["cards"].append({"occurrence_id": occurrence, "technique_id": edit["technique_id"],
			"target_option_id": edit["target_option_id"], "condition_option_ids": edit["condition_option_ids"].duplicate() if edit["condition_option_ids"] is Array else edit["condition_option_ids"]})
	elif edit["kind"] == "remove_card":
		if not Catalog.exact(edit, ["kind", "occurrence_id"]) or result["cards"].size() <= 1:
			return _failed("remove-card edit is invalid or would empty the deck")
		var found := false
		for index in result["cards"].size():
			if result["cards"][index]["occurrence_id"] == edit["occurrence_id"]:
				result["cards"].remove_at(index)
				found = true
				break
		if not found:
			return _failed("card occurrence is no longer in the draft")
	else:
		return _failed("unknown draft edit")
	var checked := validate_selection(build, inventory, result, catalog)
	if not checked["ok"]:
		return checked
	return {"ok": true, "selection": result, "diagnostic": ""}


static func plan_save(build: Dictionary, inventory: Dictionary, chosen: Dictionary, name: String,
		profile_id: String, catalog: Dictionary) -> Dictionary:
	var checked := validate_selection(build, inventory, chosen, catalog)
	if not checked["ok"]:
		return checked
	var trimmed := name.strip_edges()
	if not name_valid(trimmed):
		return _failed("profile name must contain 1..32 characters without controls")
	var after := build.duplicate(true)
	var resolved := chosen.duplicate(true)
	var id := profile_id
	if id.is_empty():
		if after["profiles"].size() >= MAX_PROFILES or after["next_profile_seq"] >= INT64_MAX:
			return _failed("profile allocation admission bound reached")
		var sequence: int = after["next_profile_seq"]
		id = "build.player.p%019d" % sequence
		resolved["deck_id"] = _deck_id(sequence)
		after["next_profile_seq"] = sequence + 1
	elif not after["profiles"].has(id):
		return _failed("profile is no longer saved")
	else:
		resolved["deck_id"] = after["profiles"][id]["selection"]["deck_id"]
	after["profiles"][id] = {"name": trimmed, "selection": resolved}
	# Updating a saved template must not relabel a different applied configuration.
	if after["current_profile_id"] == id and resolved != selection(after, inventory["equipped"]):
		after["current_profile_id"] = ""
	return _plan(build, after, resolved, {"kind": "profile_saved", "profile_id": id})


static func plan_apply(build: Dictionary, inventory: Dictionary, chosen: Dictionary,
		profile_id: String, catalog: Dictionary) -> Dictionary:
	var checked := validate_selection(build, inventory, chosen, catalog)
	if not checked["ok"]:
		return checked
	if not profile_id.is_empty() and not build["profiles"].has(profile_id):
		return _failed("profile is no longer saved")
	var admitted_deck: String = build["current"]["deck_id"] if profile_id.is_empty() else build["profiles"][profile_id]["selection"]["deck_id"]
	if chosen["deck_id"] != admitted_deck:
		return _failed("applied deck identity must belong to the current or explicitly selected profile")
	var after := build.duplicate(true)
	var current := chosen.duplicate(true)
	current.erase("equipment_by_slot")
	after["current"] = current
	after["current_profile_id"] = profile_id if not profile_id.is_empty() and build["profiles"][profile_id]["selection"] == chosen else ""
	return _plan(build, after, chosen, {"kind": "selection_applied", "profile_id": after["current_profile_id"]})


static func plan_delete(build: Dictionary, profile_id: String) -> Dictionary:
	if not is_valid(build) or not build["profiles"].has(profile_id):
		return _failed("profile is no longer saved")
	var after := build.duplicate(true)
	after["profiles"].erase(profile_id)
	if after["current_profile_id"] == profile_id:
		after["current_profile_id"] = ""
	return _plan(build, after, {}, {"kind": "profile_deleted", "profile_id": profile_id})


static func plan_unlock(build: Dictionary, kind: String, source_id: String, catalog: Dictionary) -> Dictionary:
	if not is_valid(build) or not bool(catalog.get("ok", false)):
		return _failed("unlock input is invalid")
	var key := ""
	if kind == "mindlaw" and catalog["mindlaws"].has(source_id) and not catalog["mindlaws"][source_id]["baseline"]:
		key = "unlocked_mindlaws"
	elif kind == "meridian_graph" and catalog["meridian_graph"]["id"] == source_id:
		key = "unlocked_meridians"
	if key.is_empty():
		return _failed("unlock source has no acquired progression mapping")
	var after := build.duplicate(true)
	if not after[key].has(source_id):
		if after[key].size() >= 4096:
			return _failed("unlock admission bound reached")
		after[key].append(source_id)
	return _plan(build, after, {}, {"kind": "capability_unlocked", "source_kind": kind, "source_id": source_id})


static func name_valid(value: Variant) -> bool:
	if not value is String or value.is_empty() or value.length() > 32 or value != value.strip_edges():
		return false
	for index in value.length():
		var code: int = value.unicode_at(index)
		if code < 32 or (code >= 127 and code <= 159):
			return false
	return true


static func _current_valid(value: Variant) -> bool:
	if not Catalog.exact(value, CURRENT_KEYS) or not value["main_mindlaw_id"] is String or not value["sub_mindlaw_id"] is String \
			or not Catalog.string_list(value["meridian_node_ids"], 64) or not value["deck_id"] is String \
			or not value["cards"] is Array or value["cards"].is_empty() or value["cards"].size() > MAX_CARDS:
		return false
	for key: String in ["main_mindlaw_id", "sub_mindlaw_id"]:
		if not value[key].is_empty() and not Catalog.text_id(value[key], "mindlaw."):
			return false
	for id: String in value["meridian_node_ids"]:
		if not Catalog.text_id(id, "meridian."):
			return false
	var seen: Dictionary = {}
	for card: Variant in value["cards"]:
		if not Catalog.exact(card, CARD_KEYS) or not card["occurrence_id"] is String \
				or not card["occurrence_id"].begins_with("card_") or card["occurrence_id"].length() != 9 \
				or not card["occurrence_id"].substr(5).is_valid_int() or int(card["occurrence_id"].substr(5)) < 1 \
				or int(card["occurrence_id"].substr(5)) > MAX_CARDS or card["occurrence_id"] != ("card_%04d" % int(card["occurrence_id"].substr(5))) or seen.has(card["occurrence_id"]) \
				or not Catalog.text_id(card["technique_id"], "skill.") or not card["target_option_id"] is String \
				or not Catalog.string_list(card["condition_option_ids"], 16):
			return false
		seen[card["occurrence_id"]] = true
	return true


static func _deck_admitted(build: Dictionary, value: String) -> bool:
	if value == build["current"]["deck_id"]:
		return true
	for profile: Dictionary in build["profiles"].values():
		if profile["selection"]["deck_id"] == value:
			return true
	return false


static func _deck_allocated(value: String, next_sequence: int) -> bool:
	if value == BASELINE_DECK_ID:
		return true
	var sequence: int = _sequence(value, "rt.deck.player.p")
	return sequence > 0 and sequence < next_sequence


static func _sequence(value: Variant, prefix: String) -> int:
	if not value is String or not value.begins_with(prefix) or value.length() != prefix.length() + 19:
		return -1
	var tail: String = value.substr(prefix.length())
	if not tail.is_valid_int():
		return -1
	var number: int = tail.to_int()
	return number if number > 0 and ("%019d" % number) == tail else -1


static func _deck_id(sequence: int) -> String:
	return "rt.deck.player.p%019d" % sequence


static func _node(catalog: Dictionary, id: String) -> Dictionary:
	for node: Dictionary in catalog["meridian_graph"]["nodes"]:
		if node["id"] == id:
			return node
	return {}


static func _plan(before: Dictionary, after: Dictionary, chosen: Dictionary, receipt: Dictionary) -> Dictionary:
	if not is_valid(after):
		return _failed("planned martial child is invalid")
	return {"ok": true, "schema_version": 1, "pre_build_hash": StateHash.of(before), "build_after": after,
		"selection": chosen.duplicate(true), "receipt": receipt, "diagnostic": ""}


static func _failed(diagnostic: String) -> Dictionary:
	return {"ok": false, "schema_version": 1, "diagnostic": diagnostic}
