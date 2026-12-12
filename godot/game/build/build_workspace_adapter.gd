class_name JianghuBuildWorkspaceAdapter
extends RefCounted
## Detached presentation adapter. Main owns sessions, quotes, reducer plans and CAS.
## Every query loads actual source; no DTO/saved projection is an effect authority.

const World = preload("res://labs/skeleton_lab/game_state.gd")
const GearCatalog = preload("res://labs/loot_lab/rich_build_catalog.gd")
const Inventory = preload("res://labs/loot_lab/inventory_v2.gd")
const MartialCatalog = preload("res://labs/skeleton_lab/build/martial_build_catalog.gd")
const Martial = preload("res://labs/skeleton_lab/build/martial_build_rules.gd")
const Source = preload("res://game/battle/d01_world_encounter_source_admission_v3.gd")
const LedgerSource = preload("res://game/battle/escort_ledger_source_admission.gd")
const GearCatalogV2 = preload("res://labs/loot_lab/rich_build_catalog_v2.gd")
const OwnershipCatalog = preload("res://game/build/ownership_catalog_compatibility.gd")
const DTO = preload("res://labs/skeleton_lab/presentation/build_workspace/build_workspace_dto.gd")
const HEADER := ["schema_version", "session_id", "request_id", "draft_revision", "base_binding", "content_binding"]
const ADDITIONS := {"preview": ["profile_id", "selection", "edit"], "save": ["profile_id", "name", "selection"],
	"apply": ["profile_id", "selection"], "delete": ["profile_id"],
	"learn": ["source_action_id", "quote_binding"], "unlock": ["node_id", "quote_binding"]}
const SLOT_LABELS := ["主手", "副手", "衣甲", "饰品", "杂佩", "头冠", "护腕", "手套", "腰带", "鞋履", "披风", "项链", "左戒", "右戒", "左符", "右符"]
const LABELS := {"hp": "当前气血", "stamina": "体力", "inner": "气上限", "attack": "攻击", "defense": "防御", "speed": "身法", "evasion": "闪避",
	"qi_cost": "气耗", "shield_amount": "护盾", "startup_ticks": "起手", "active_ticks": "生效", "recovery_ticks": "收势",
	"damage_base": "招式基础伤害", "attack_term": "攻击贡献", "damage_before_defense": "防御前伤害", "poise_damage": "削韧", "range_cells": "距离", "cooldown_action_windows": "冷却行动窗"}
const TARGET_LABELS := {"": "来源默认", "nearest_enemy": "最近敌人", "lowest_hp_enemy": "最低气血敌人", "priority_controller": "优先施控者"}
## Exact identities from the existing manifest. Unknown items get no guessed icon.
const ITEM_VISUALS := {"item.rich.basic_headwrap": "gear.basic.head", "item.rich.basic_bracers": "gear.basic.wrist", "item.rich.basic_gloves": "gear.basic.gloves",
	"item.rich.basic_belt": "gear.basic.belt", "item.rich.basic_shoes": "gear.basic.feet", "item.rich.basic_cloak": "gear.basic.cloak",
	"item.rich.basic_necklace": "gear.basic.neck", "item.rich.basic_ring": "gear.basic.ring", "item.rich.basic_talisman": "gear.basic.talisman",
	"item.rich.tieyi_head": "gear.tieyi.head", "item.rich.tieyi_wrist": "gear.tieyi.wrist", "item.rich.tieyi_belt": "gear.tieyi.belt", "item.rich.tieyi_feet": "gear.tieyi.feet",
	"item.rich.qingzhu_head": "gear.qingzhu.head", "item.rich.qingzhu_gloves": "gear.qingzhu.gloves", "item.rich.qingzhu_feet": "gear.qingzhu.feet", "item.rich.qingzhu_cloak": "gear.qingzhu.cloak",
	"item.weapon.old_iron_sword": "gear.sword.iron", "item.weapon.liufeng_dao": "gear.saber", "item.accessory.beiming_pei": "gear.jade",
	"item.curio.zhenlei_fu": "gear.basic.talisman"}


static func validate_intent(request: Variant, kind: String) -> String:
	if not ADDITIONS.has(kind):
		return "unknown workspace intent"
	var keys: Array = HEADER.duplicate()
	keys.append_array(ADDITIONS[kind])
	if not MartialCatalog.exact(request, keys):
		return "workspace intent has unexpected or missing fields"
	if typeof(request["schema_version"]) != TYPE_INT or request["schema_version"] != 1 \
			or typeof(request["draft_revision"]) != TYPE_INT or request["draft_revision"] < 0:
		return "workspace intent requires version1 and a nonnegative integer revision"
	for key: String in ["session_id", "request_id", "base_binding", "content_binding"]:
		if not _text(request[key], false):
			return "workspace intent requires a bounded nonempty " + key
	for key: String in ADDITIONS[kind]:
		if key not in ["selection", "edit"] and not _text(request[key], key == "profile_id"):
			return "workspace intent has invalid " + key
	if request.has("selection") and (not Martial.selection_shape_valid(request["selection"]) or not DTO.validate(request["selection"], "Selection").is_empty()):
		return "workspace selection shape is invalid"
	if kind == "save" and not Martial.name_valid(String(request["name"]).strip_edges()):
		return "profile name requires 1..32 characters without controls"
	if kind == "preview" and request["edit"] != null:
		var edit: Variant = request["edit"]
		if not edit is Dictionary:
			return "preview edit must be null or a closed add/remove intent"
		if edit.get("kind") == "add_card":
			if not MartialCatalog.exact(edit, ["kind", "technique_id", "target_option_id", "condition_option_ids"]) \
					or not MartialCatalog.text_id(edit["technique_id"], "skill.") or not _text(edit["target_option_id"], true) \
					or not MartialCatalog.string_list(edit["condition_option_ids"], 16):
				return "add-card edit shape is invalid"
		elif edit.get("kind") == "remove_card":
			if not MartialCatalog.exact(edit, ["kind", "occurrence_id"]) or not _text(edit["occurrence_id"], false):
				return "remove-card edit shape is invalid"
		else:
			return "unknown preview edit"
	return ""


## Explicit new consumer selection. A historical pending source retains v1
## catalogs even if an external view asks for its read-only workspace.
static func uses_ledger_catalogs(state: Dictionary) -> bool:
	var active: Dictionary = state.get(World.ACTIVE_BATTLE_KEY, {})
	if not active.is_empty(): return active.get("schema_version") == 10
	return not state.get(World.ESCORT_LEDGER_VISIT_KEY, {}).is_empty() \
		or state.has("escort_ledger_progress") \
		or state.get(World.INVENTORY_KEY, {}).get("learned_skills", []).has("skill.lightness.zhuifeng_zong") \
		or int(state.get(World.INVENTORY_KEY, {}).get("stack_counts", {}).get("item.manual.zhuifeng_zong", 0)) > 0


static func load_catalogs(state: Dictionary) -> Dictionary:
	return {"gear": GearCatalogV2.load() if uses_ledger_catalogs(state) else OwnershipCatalog.load_for_inventory(state.get(World.INVENTORY_KEY, {})),
		"martial": MartialCatalog.load_v2() if uses_ledger_catalogs(state) else MartialCatalog.load_catalog()}


static func source_projection(state: Dictionary, chosen: Dictionary = {}) -> Dictionary:
	return LedgerSource.project_build(state, chosen) if uses_ledger_catalogs(state) else Source.project_build(state, chosen)


static func workspace(world_state: Dictionary, session_id: String) -> Dictionary:
	var loaded := _load(world_state, session_id)
	var dto: Dictionary = _empty_workspace(world_state, session_id, String(loaded["mode"]), String(loaded["diagnostic"]))
	var quotes := {"learning": {}, "meridian": {}}
	var context: Dictionary = {}
	if not bool(loaded["ok"]):
		return {"ok": false, "dto": dto, "quotes": quotes, "timing_context": context, "diagnostic": loaded["diagnostic"]}
	var source: Dictionary = loaded["source"]
	var gear: Dictionary = loaded["gear"]
	var martial: Dictionary = loaded["martial"]
	var inventory: Dictionary = world_state[World.INVENTORY_KEY]
	var build: Dictionary = world_state[World.MARTIAL_BUILD_KEY]
	var ready: bool = loaded["mode"] == "ready"
	var reason: String = loaded["diagnostic"]
	context = _timing_context(source)
	dto["base_binding"] = StateHash.of(world_state)
	dto["content_binding"] = _content_binding(source)
	dto["actor"]["stat_rows"] = _stats(source["projection"]["stats"])
	dto["applied_selection"] = source["selection"].duplicate(true)
	dto["applied_profile_id"] = build["current_profile_id"]
	dto["applied_matches_saved"] = not build["current_profile_id"].is_empty() \
		and build["profiles"][build["current_profile_id"]]["selection"] == source["selection"]
	quotes = _quotes(world_state, session_id, dto["base_binding"], dto["content_binding"], gear, martial)
	dto["slot_rows"] = _slots(inventory, gear)
	dto["instance_rows"] = _instances(inventory, gear, martial, ready, reason)
	dto["stack_rows"] = _stacks(inventory, gear, quotes, ready, reason)
	dto["mindlaw_rows"] = _mindlaws(build, gear, martial, quotes, ready, reason)
	dto["meridian"] = _meridian(build, gear, martial, quotes, ready, reason)
	dto["technique_rows"] = _techniques(source, gear, martial, quotes, ready, reason)
	var profile_ids: Array = build["profiles"].keys()
	profile_ids.sort()
	for id: String in profile_ids:
		var profile: Dictionary = build["profiles"][id]
		var checked: Dictionary = source_projection(world_state, profile["selection"])
		dto["profile_rows"].append({"profile_id": id, "deck_id": profile["selection"]["deck_id"], "name": profile["name"],
			"selection": profile["selection"].duplicate(true), "is_applied": build["current_profile_id"] == id,
			"matches_applied": profile["selection"] == source["selection"],
			"validity": _action(bool(checked.get("ok", false)), String(checked.get("diagnostic", "")))})
	dto["actions"] = {"save_profile": _action(ready, reason), "apply_selection": _action(ready, reason),
		"delete_profile": _action(ready and not profile_ids.is_empty(), reason if not ready else "没有已存方案" if profile_ids.is_empty() else ""),
		"learn": _action(ready and _any_quote(quotes["learning"]), reason if not ready else "需要尚未研习的自有典籍" if not _any_quote(quotes["learning"]) else ""),
		"unlock_meridian": _action(ready and _any_quote(quotes["meridian"]), reason if not ready else "需要尚未研习的自有经脉图" if not _any_quote(quotes["meridian"]) else "")}
	var error: String = DTO.validate(dto)
	return {"ok": error.is_empty(), "dto": dto, "quotes": quotes, "timing_context": context, "diagnostic": error if not error.is_empty() else reason}


static func preview(world_state: Dictionary, request: Dictionary, session_id: String) -> Dictionary:
	var response := _empty_preview(request)
	var error := validate_intent(request, "preview")
	if not error.is_empty():
		return _preview_error(response, "invalid", "intent", error)
	if request["session_id"] != session_id:
		return _preview_error(response, "stale", "session_id", "workspace session is retired or differs")
	var loaded := _load(world_state, session_id)
	if not bool(loaded["ok"]) or loaded["mode"] != "ready":
		return _preview_error(response, "unavailable", "mode", String(loaded["diagnostic"]))
	var current: Dictionary = loaded["source"]
	if request["base_binding"] != StateHash.of(world_state) or request["content_binding"] != _content_binding(current):
		return _preview_error(response, "stale", "binding", "live ownership or actual source changed")
	var inventory: Dictionary = world_state[World.INVENTORY_KEY]
	var build: Dictionary = world_state[World.MARTIAL_BUILD_KEY]
	var profile_id: String = request["profile_id"]
	if not profile_id.is_empty() and not build["profiles"].has(profile_id):
		return _preview_error(response, "invalid", "profile_id", "selected profile is no longer saved")
	var selected: Dictionary = request["selection"].duplicate(true)
	if request["edit"] != null:
		var edited: Dictionary = Martial.edit_selection(build, inventory, selected, request["edit"], loaded["martial"])
		if not bool(edited.get("ok", false)):
			return _preview_error(response, "invalid", "edit", String(edited.get("diagnostic", "draft edit refused")))
		selected = edited["selection"].duplicate(true)
	var draft: Dictionary = source_projection(world_state, selected)
	if not bool(draft.get("ok", false)):
		return _preview_error(response, "invalid", "selection", String(draft.get("diagnostic", "source build refused")))
	response["status"] = "valid"
	response["resolved_selection"] = draft["selection"].duplicate(true)
	response["stat_changes"] = _changes(_stats(current["projection"]["stats"]), _stats(draft["projection"]["stats"]))
	for slot: String in DTO.SLOT_IDS:
		var before: String = current["selection"]["equipment_by_slot"][slot]
		var after: String = draft["selection"]["equipment_by_slot"][slot]
		if before != after:
			response["slot_changes"].append({"slot_id": slot, "before_instance_id": before, "after_instance_id": after, "occupied_by_instance_id": after})
	var current_rows := _index(current["preview_rows"], "source_skill_id")
	for row: Dictionary in draft["preview_rows"]:
		var id: String = row["source_skill_id"]
		response["technique_changes"].append({"technique_id": id,
			"stat_changes": _changes(_technique_stats(current_rows[id], current["ruleset"].tick_rate_hz), _technique_stats(row, draft["ruleset"].tick_rate_hz)),
			"effect_sources": _technique_effects(row, draft["projection"], loaded["martial"], draft["ruleset"].tick_rate_hz)})
	response["set_threshold_changes"] = _set_changes(current["projection"], draft["projection"], loaded["gear"], loaded["martial"])
	response["effect_sources"] = _projection_effects(draft["projection"], loaded["martial"])
	response["budget_rows"] = _reaction_infos(draft["projection"]["passive_reactions"]["entries"], "")
	response["save"] = _action(true)
	var admitted_deck: String = build["current"]["deck_id"] if profile_id.is_empty() else build["profiles"][profile_id]["selection"]["deck_id"]
	response["apply"] = _action(selected["deck_id"] == admitted_deck, "所选牌组身份不属于当前配置或选中方案" if selected["deck_id"] != admitted_deck else "")
	return response


static func _load(state: Dictionary, session: String) -> Dictionary:
	var mode := "unavailable"
	var reason := "world state or session is invalid"
	if not World.is_valid(state) or not _text(session, false):
		return {"ok": false, "mode": mode, "diagnostic": reason}
	mode = "ready"
	reason = ""
	if not state[World.ACTIVE_BATTLE_KEY].is_empty():
		mode = "pending_read_only"
		reason = "战斗待续，配置只读"
	elif World.is_run_terminal(state):
		mode = "terminal_read_only"
		reason = "本局已结束，配置只读"
	if not Inventory.is_valid(state[World.INVENTORY_KEY]) or not state.has(World.MARTIAL_BUILD_KEY):
		return {"ok": false, "mode": "legacy_read_only" if mode == "ready" else mode,
			"diagnostic": "历史配置尚未接入实例与武学账本" if reason.is_empty() else reason + "；历史配置未接入富构筑"}
	var catalogs := load_catalogs(state)
	var gear: Dictionary = catalogs["gear"]
	var martial: Dictionary = catalogs["martial"]
	if not bool(gear.get("ok", false)) or not bool(martial.get("ok", false)):
		return {"ok": false, "mode": "unavailable", "diagnostic": "实际装备或武学来源不可用"}
	var source: Dictionary = source_projection(state)
	if not bool(source.get("ok", false)):
		return {"ok": false, "mode": "unavailable" if mode == "ready" else mode,
			"diagnostic": String(source.get("diagnostic", "实际构筑无法映射")) + ("；" + reason if not reason.is_empty() else "")}
	if source["source_pins"]["gear_catalog_hash"] != gear["content_hash"] or source["source_pins"]["martial_catalog_hash"] != martial["content_hash"]:
		return {"ok": false, "mode": "unavailable", "diagnostic": "catalog changed while actual source was projected"}
	return {"ok": true, "mode": mode, "diagnostic": reason, "gear": gear, "martial": martial, "source": source}


static func _timing_context(source: Dictionary) -> Dictionary:
	var rules: RtRulesetDef = source["ruleset"]
	return {"policy": rules.action_speed_policy, "reference_speed": rules.action_speed_reference}


static func _content_binding(source: Dictionary) -> String:
	return StateHash.of({"source_pins": source["source_pins"], "timing_context": _timing_context(source)})


static func _empty_selection() -> Dictionary:
	var equipment: Dictionary = {}
	for slot: String in DTO.SLOT_IDS:
		equipment[slot] = ""
	return {"equipment_by_slot": equipment, "main_mindlaw_id": "", "sub_mindlaw_id": "", "meridian_node_ids": [], "deck_id": "", "cards": []}


static func _empty_workspace(state: Dictionary, session: String, mode: String, reason: String) -> Dictionary:
	var actor := {"actor_id": "", "label": "", "visual_key": "", "stat_rows": []}
	var base := ""
	if World.is_valid(state):
		base = StateHash.of(state)
		actor["actor_id"] = state["player"]["loadout_id"]
		actor["label"] = "陈羽" if actor["actor_id"] == World.PLAYER_LOADOUT else actor["actor_id"]
		actor["visual_key"] = "actor.chen_yu" if actor["actor_id"] == World.PLAYER_LOADOUT else ""
		actor["stat_rows"] = _stats(state["player"]["stats"])
	return {"schema_version": 1, "session_id": _response_text(session), "base_binding": base, "content_binding": "", "mode": mode,
		"actor": actor, "slot_rows": [], "instance_rows": [], "stack_rows": [], "mindlaw_rows": [],
		"meridian": {"graph_id": "", "node_rows": [], "edge_rows": []}, "technique_rows": [], "profile_rows": [],
		"applied_profile_id": "", "applied_selection": _empty_selection(), "applied_matches_saved": false,
		"actions": {"save_profile": _action(false, reason), "apply_selection": _action(false, reason), "delete_profile": _action(false, reason), "learn": _action(false, reason), "unlock_meridian": _action(false, reason)}}


static func _slots(inventory: Dictionary, gear: Dictionary) -> Array:
	var rows: Array = []
	for index: int in DTO.SLOT_IDS.size():
		var slot: String = DTO.SLOT_IDS[index]
		var compatible: Array = []
		var ids: Array = inventory["instances"].keys()
		ids.sort()
		for id: String in ids:
			var descriptor: Dictionary = GearCatalog.describe_item(gear["item_defs"][inventory["instances"][id]["definition_id"]])
			if descriptor["compatible_slots"].has(slot):
				compatible.append(id)
		rows.append({"slot_id": slot, "label": SLOT_LABELS[index], "visual_key": "slot." + slot,
			"side": "left" if index < 8 else "right", "order": index, "equipped_instance_id": inventory["equipped"][slot],
			"occupied_by_instance_id": inventory["equipped"][slot], "compatible_instance_ids": compatible})
	return rows


static func _instances(inventory: Dictionary, gear: Dictionary, martial: Dictionary, ready: bool, reason: String) -> Array:
	var rows: Array = []
	var ids: Array = inventory["instances"].keys()
	ids.sort()
	for id: String in ids:
		var instance: Dictionary = Inventory.instance(inventory, id)
		var descriptor: Dictionary = GearCatalog.describe_item(gear["item_defs"][instance["definition_id"]])
		var variants: PackedStringArray = []
		var effects: Array = _source_effects({"source_kind": "instance", "source_id": id, "stat_mods": descriptor["stat_mods"],
			"skill_mods": {}, "passive_reactions": [], "grant_status_ids": descriptor["grant_status_ids"]}, martial)
		for affix: Dictionary in instance["resolved_affixes"]:
			variants.append(gear["affix_defs"][affix["id"]]["display_name"])
			effects.append_array(_source_effects({"source_kind": "affix", "source_id": affix["id"], "stat_mods": affix["stat_mods"], "skill_mods": affix["skill_mods"], "passive_reactions": []}, martial))
		for skill_id: String in descriptor["grant_skill_ids"]:
			effects.append(_effect(id + ":grant:" + skill_id, "装备授予招式", skill_id, id, "instance", "unmapped", "未作为来源3的习得或牌组依据"))
		var equipped: Array = []
		for slot: String in DTO.SLOT_IDS:
			if inventory["equipped"][slot] == id:
				equipped.append(slot)
		var parts: Array = []
		if not descriptor["set_id"].is_empty():
			parts.append({"set_id": descriptor["set_id"], "part_key": descriptor["set_part_key"], "label": gear["set_defs"][descriptor["set_id"]]["display_name"]})
		var origin: Dictionary = instance["origin"]
		rows.append({"instance_id": id, "definition_id": instance["definition_id"], "label": descriptor["display_name"],
			"variant_label": " / ".join(variants), "distinguishing_label": "编号 " + id.get_slice(".i", 1).lstrip("0"),
			"visual_key": _item_visual(descriptor), "category_id": _equipment_category(descriptor["compatible_slots"]),
			"source_summary": String(origin["kind"]) + " · " + String(origin["source_id"]) + " · " + String(origin["transaction_id"]) + " #" + str(origin["ordinal"]),
			"equipped_slot_ids": equipped, "requirement_rows": [_info("slots", "可装备位置", ", ".join(descriptor["compatible_slots"]), "只能选择实际兼容位置")],
			"affix_rows": effects, "set_part_rows": parts, "choice": _action(ready, reason)})
	return rows


static func _quotes(state: Dictionary, session: String, base: String, content: String, gear: Dictionary, martial: Dictionary) -> Dictionary:
	var result := {"learning": {}, "meridian": {}}
	var inventory: Dictionary = state[World.INVENTORY_KEY]
	var build: Dictionary = state[World.MARTIAL_BUILD_KEY]
	var ids: Array = gear["item_defs"].keys()
	ids.sort()
	for id: String in ids:
		var descriptor: Dictionary = GearCatalog.describe_item(gear["item_defs"][id])
		var recipe: Dictionary = GearCatalog.learning(gear["item_defs"][id])
		var count: int = Inventory.count(inventory, id)
		if descriptor["item_type"] != "manual" or recipe.is_empty() or count < 1:
			continue
		var learned := false
		var mapped := true
		match recipe["kind"]:
			"skill":
				learned = inventory["learned_skills"].has(recipe["id"]) or (martial["techniques"].has(recipe["id"]) and martial["techniques"][recipe["id"]]["baseline"])
			"mindlaw":
				mapped = martial["mindlaws"].has(recipe["id"])
				learned = build["unlocked_mindlaws"].has(recipe["id"])
			"meridian_graph":
				mapped = recipe["id"] == martial["meridian_graph"]["id"]
				learned = build["unlocked_meridians"].has(recipe["id"])
			_:
				mapped = false
		var quote := {"schema_version": 1, "session_id": session, "base_binding": base, "content_binding": content,
			"manual_id": id, "definition_hash": descriptor["definition_hash"], "owned_count": count, "recipe": recipe.duplicate(true),
			"enabled": mapped and not learned, "reason": "已具备此研习能力" if learned else "此典籍无已接入的研习映射" if not mapped else ""}
		quote["quote_binding"] = StateHash.of(quote)
		result["learning"]["study:" + id] = quote
		if recipe["kind"] == "meridian_graph" and mapped and not result["meridian"].has(martial["meridian_graph"]["root_id"]):
			result["meridian"][martial["meridian_graph"]["root_id"]] = quote.duplicate(true)
	return result


static func _stacks(inventory: Dictionary, gear: Dictionary, quotes: Dictionary, ready: bool, reason: String) -> Array:
	var rows: Array = []
	var ids: Array = inventory["stack_counts"].keys()
	ids.sort()
	for id: String in ids:
		var descriptor: Dictionary = GearCatalog.describe_item(gear["item_defs"][id])
		# This existing view renders stack_rows only in its 典籍 pane. All-item
		# consumption/count presentation belongs to the separate inventory host.
		if descriptor["item_type"] != "manual" or int(inventory["stack_counts"][id]) < 1:
			continue
		var action_id := "study:" + id
		var quote: Dictionary = quotes["learning"].get(action_id, {})
		rows.append({"definition_id": id, "label": descriptor["display_name"], "visual_key": _item_visual(descriptor),
			"category_id": descriptor["item_type"], "count": inventory["stack_counts"][id],
			"learning_action_id": action_id if not quote.is_empty() else "", "quote_binding": quote.get("quote_binding", ""),
			"learn": _action(ready and bool(quote.get("enabled", false)), reason if not ready else String(quote.get("reason", "需要自有且有研习配方的典籍")))})
	return rows


static func _recipe_quote(kind: String, id: String, quotes: Dictionary) -> Dictionary:
	for action_id: String in quotes["learning"]:
		var quote: Dictionary = quotes["learning"][action_id]
		if quote["recipe"] == {"kind": kind, "id": id}:
			var result: Dictionary = quote.duplicate(true)
			result["action_id"] = action_id
			return result
	return {}


static func _requirements(kind: String, id: String, gear: Dictionary) -> Array:
	var rows: Array = []
	var ids: Array = gear["item_defs"].keys()
	ids.sort()
	for manual_id: String in ids:
		if GearCatalog.learning(gear["item_defs"][manual_id]) == {"kind": kind, "id": id}:
			var descriptor := GearCatalog.describe_item(gear["item_defs"][manual_id])
			rows.append(_info(manual_id, "典籍来源", descriptor["display_name"],
				"研习需实际持有并消耗一份残卷" if manual_id == "item.manual.zhuifeng_zong" else "研习时需要实际持有；研习不消耗典籍"))
	return rows


static func _mindlaws(build: Dictionary, gear: Dictionary, martial: Dictionary, quotes: Dictionary, ready: bool, reason: String) -> Array:
	var rows: Array = []
	for id: String in martial["mindlaws"]:
		var law: Dictionary = martial["mindlaws"][id]
		var learned: bool = law["baseline"] or build["unlocked_mindlaws"].has(id)
		var quote := _recipe_quote("mindlaw", id, quotes)
		var requirements: Array = [_info("baseline", "来源资格", "起始可用", "此心法由实际来源基线授予")] if law["baseline"] else _requirements("mindlaw", id, gear)
		var effects := _source_effects({"source_kind": "mindlaw", "source_id": id, "stat_mods": {}, "skill_mods": law["skill_mods"], "passive_reactions": []}, martial)
		var budgets: Array = []
		for role: String in ["main", "sub"]:
			for reaction: Dictionary in law["reactions_by_role"][role]:
				effects.append(_reaction_effect(reaction, "主心法" if role == "main" else "辅心法"))
			budgets.append_array(_reaction_infos(law["reactions_by_role"][role], "主心法" if role == "main" else "辅心法"))
		rows.append({"mindlaw_id": id, "label": law["label"], "visual_key": law["visual_key"], "learned": learned,
			"main_choice": _action(ready and learned, reason if not ready else "需要研习自有典籍" if not learned else ""),
			"sub_choice": _action(ready and learned, reason if not ready else "需要研习自有典籍" if not learned else ""),
			"learning_action_id": quote.get("action_id", "") if not learned else "", "quote_binding": quote.get("quote_binding", ""),
			"requirement_rows": requirements, "effect_rows": effects, "budget_rows": budgets})
	return rows


static func _meridian(build: Dictionary, gear: Dictionary, martial: Dictionary, quotes: Dictionary, ready: bool, reason: String) -> Dictionary:
	var graph: Dictionary = martial["meridian_graph"]
	var learned: bool = build["unlocked_meridians"].has(graph["id"])
	var quote: Dictionary = quotes["meridian"].get(graph["root_id"], {})
	var requirements := _requirements("meridian_graph", graph["id"], gear)
	var rows: Array = [{"node_id": graph["root_id"], "label": graph["label"], "visual_key": "meridian.xingqi", "display_position": [108, 12],
		"learned": learned, "choice": _action(false, "图根仅展示，不进入分支选择"),
		"unlock": _action(ready and bool(quote.get("enabled", false)), reason if not ready else String(quote.get("reason", "需要实际持有经脉图"))),
		"quote_binding": quote.get("quote_binding", ""), "prerequisite_rows": requirements.duplicate(true), "exclusive_group": "", "cost_rows": [], "effect_rows": []}]
	var edges: Array = []
	for node: Dictionary in graph["nodes"]:
		rows.append({"node_id": node["id"], "label": node["label"], "visual_key": node["visual_key"],
			"display_position": [clampi(int(node["position"][0]) * 72 - 36, 4, 216), clampi(int(node["position"][1]) * 120, 4, 166)],
			"learned": learned, "choice": _action(ready and learned, reason if not ready else "需要研习行气小图" if not learned else ""),
			"unlock": _action(false, "研习图根的自有典籍解锁全图，不单独解锁分支"), "quote_binding": "",
			"prerequisite_rows": requirements.duplicate(true), "exclusive_group": node["exclusive_group"], "cost_rows": [],
			"effect_rows": _source_effects({"source_kind": "meridian", "source_id": node["id"], "stat_mods": {}, "skill_mods": node["skill_mods"], "passive_reactions": []}, martial)})
		edges.append({"from_node_id": graph["root_id"], "to_node_id": node["id"]})
	return {"graph_id": graph["id"], "node_rows": rows, "edge_rows": edges}


static func _techniques(source: Dictionary, gear: Dictionary, martial: Dictionary, quotes: Dictionary, ready: bool, reason: String) -> Array:
	var rows: Array = []
	for row: Dictionary in source["preview_rows"]:
		var id: String = row["source_skill_id"]
		var technique: Dictionary = martial["techniques"][id]
		var quote := _recipe_quote("skill", id, quotes)
		var requirements: Array = [_info("baseline", "来源资格", "起始可用", "此招式由实际来源基线授予")] if technique["baseline"] else _requirements("skill", id, gear)
		var enabled: bool = ready and row["available_to_deck"] and row["executable_at_source_speed"]
		var options: Array = []
		for option: String in technique["target_option_ids"]:
			options.append({"option_id": option, "label": TARGET_LABELS.get(option, option), "enabled": true, "reason": ""})
		var conditions: Array = []
		for option: String in technique["condition_option_ids"]:
			conditions.append({"option_id": option, "label": option, "enabled": false, "reason": "来源3未提供此条件映射"})
		rows.append({"technique_id": id, "source_skill_id": id, "label": technique["label"],
			"category_id": technique["action_kind"], "visual_key": technique["visual_key"], "learned": row["available_to_deck"],
			"placement": _action(enabled, reason if not ready else "需要研习自有典籍" if not row["available_to_deck"] else "实际来源速度下无法执行" if not row["executable_at_source_speed"] else ""),
			"learning_action_id": quote.get("action_id", "") if not row["available_to_deck"] else "", "quote_binding": quote.get("quote_binding", ""),
			"requirement_rows": requirements, "stat_rows": _technique_stats(row, source["ruleset"].tick_rate_hz),
			"effect_rows": _technique_effects(row, source["projection"], martial, source["ruleset"].tick_rate_hz), "target_options": options, "condition_options": conditions})
	return rows


static func _technique_stats(row: Dictionary, tick_rate: int) -> Array:
	var stats: Array = [{"key": "source_tick_rate_hz", "label": "来源模拟步频", "unit": "刻/秒", "value": tick_rate}]
	var skill: Dictionary = row["skill"]
	var authored_traversal: bool = row.get("timing_context", "") == "authored_traversal_phases"
	for key: String in ["qi_cost", "poise_damage", "range_cells", "cooldown_action_windows"]:
		if skill.has(key):
			stats.append(_stat(key, int(skill[key]), "格" if key == "range_cells" else ""))
	for key: String in ["startup_ticks", "active_ticks", "recovery_ticks"]:
		var label: String = "轻功配置" + LABELS[key] + "（固定刻数）" if authored_traversal else "来源配置" + LABELS[key] + "（速度缩放前）"
		stats.append({"key": "authored_" + key, "label": label, "unit": "刻", "value": int(skill[key])})
	if bool(row["executable_at_source_speed"]):
		for pair: Array in [["startup_ticks", "windup_ticks"], ["active_ticks", "active_ticks"], ["recovery_ticks", "recovery_ticks"]]:
			var label: String = "轻功" + LABELS[pair[0]] + "（不按速度缩放）" if authored_traversal else "来源速度" + LABELS[pair[0]] + "（不含爆发）"
			stats.append({"key": "source_" + pair[0], "label": label, "unit": "刻", "value": int(row["phases"][pair[1]])})
	if skill["action_kind"] == "attack":
		for key: String in ["damage_base", "attack_term", "damage_before_defense"]:
			stats.append(_stat(key, int(row[key]), ""))
	elif skill["action_kind"] == "support":
		stats.append(_stat("shield_amount", int(row["shield_amount"]), ""))
	return stats


static func _technique_effects(row: Dictionary, projection: Dictionary, martial: Dictionary, tick_rate: int) -> Array:
	var id: String = row["source_skill_id"]
	var effects: Array = []
	for index: int in row["skill"]["effects"].size():
		var raw: Dictionary = row["skill"]["effects"][index]
		if raw["kind"] == "action_delay":
			var description := "下一行动窗延后 " + str(raw["duration_ticks"]) + " 刻 · 触发 " + str(raw["chance_bp"]) + "/10000 · 来源 " + str(tick_rate) + " 刻/秒"
			effects.append(_effect(id + ":effect:" + str(index), "行动迟滞", description, id, "technique", "supported", "命中且未被格挡"))
		else:
			effects.append(_effect(id + ":effect:" + str(index), "效果详情不可用", "此来源效果尚未接入详情展示；请更新展示适配", id, "technique", "unmapped"))
	if row["skill"]["action_kind"] == "support":
		effects.append(_effect(id + ":self_shield", "自身护盾", "护盾 " + str(row["shield_amount"]) + "；与现有护盾取较高值，不叠加", id, "technique"))
	elif row["skill"]["action_kind"] == "move":
		var profile: Dictionary = row["skill"]["lightness_profile"]
		effects.append(_effect(id + ":authored_link", "跨障轻功", "消耗内力沿合法轻功连接跨越；最远 %d 格，上升 %d 层、下降 %d 层；起势、在空与落地收势期间均有行动承诺" \
			% [profile["max_span"], profile["max_rise"], profile["max_drop"]], id, "technique"))
	for source: Dictionary in projection["source_rows"]:
		if not source.get("skill_mods", {}).has(id):
			continue
		var filtered: Dictionary = source.duplicate(true)
		filtered["skill_mods"] = {id: source["skill_mods"][id]}
		filtered["stat_mods"] = {}
		filtered["passive_reactions"] = []
		filtered["grant_status_ids"] = []
		effects.append_array(_source_effects(filtered, martial))
	return effects


static func _projection_effects(projection: Dictionary, martial: Dictionary) -> Array:
	var effects: Array = []
	for source: Dictionary in projection["source_rows"]:
		effects.append_array(_source_effects(source, martial))
	return effects


static func _source_effects(source: Dictionary, martial: Dictionary) -> Array:
	var effects: Array = []
	var kind: String = "instance" if source["source_kind"] == "equipment" else source["source_kind"]
	var id: String = source["source_id"]
	var role: String = String(source.get("role", ""))
	var condition: String = "主心法" if role == "main" else "辅心法" if role == "sub" else role
	if source.has("threshold"):
		condition = "唯一套装部位不少于 " + str(source["threshold"])
	for key: String in _sorted_keys(source.get("stat_mods", {})):
		var value: int = source["stat_mods"][key]
		effects.append(_effect(id + ":stat:" + key, LABELS.get(key, key), "%+d" % value, id, kind,
			"supported" if key in ["attack", "defense", "speed", "evasion"] else "unmapped", condition))
	for skill_id: String in _sorted_keys(source.get("skill_mods", {})):
		for key: String in _sorted_keys(source["skill_mods"][skill_id]):
			var label: String = martial["techniques"].get(skill_id, {}).get("label", skill_id)
			var mapped: bool = martial["support_profiles"].has(skill_id) and key in MartialCatalog.MOD_KEYS
			var amount: String = "%+d" % int(source["skill_mods"][skill_id][key])
			if key in ["startup_ticks", "recovery_ticks"]:
				amount += " 刻"
			effects.append(_effect(id + ":skill:" + skill_id + ":" + key, label + " · " + String(LABELS.get(key, key)), amount, id, kind, "supported" if mapped else "unmapped", condition))
	for status: String in source.get("grant_status_ids", []):
		effects.append(_effect(id + ":status:" + status, "授予状态", status, id, kind, "supported" if status == "status.beishui" else "unmapped", condition))
	for reaction: Dictionary in source.get("passive_reactions", []):
		effects.append(_reaction_effect(reaction, condition))
	return effects


static func _reaction_effect(reaction: Dictionary, condition: String) -> Dictionary:
	var trigger: String = "受击时" if reaction["trigger"] == "on_hit_taken" else "气血低于 " + str(reaction.get("trigger_param", 0)) + "/10000"
	var budget := "每场独立 " + str(reaction["charges_per_battle"]) + " 次 · 每次 " + str(reaction["amount"]) + " 护盾 · " + String(reaction["reaction_id"])
	return _effect(reaction["reaction_id"], "被动护盾", trigger + "获得 " + str(reaction["amount"]) + " 护盾", reaction["source_id"], reaction["source_kind"], "supported", condition + (" · " if not condition.is_empty() else "") + trigger, budget)


static func _reaction_infos(reactions: Array, role: String) -> Array:
	var rows: Array = []
	for reaction: Dictionary in reactions:
		var effect := _reaction_effect(reaction, role)
		rows.append(_info(reaction["reaction_id"], role + "独立触发预算", effect["budget_label"], effect["description"]))
	return rows


static func _set_changes(before: Dictionary, after: Dictionary, gear: Dictionary, martial: Dictionary) -> Array:
	var rows: Array = []
	var old := _index(before["set_rows"], "set_id")
	var fresh := _index(after["set_rows"], "set_id")
	for id: String in _sorted_keys(gear["set_defs"]):
		var definition: Dictionary = GearCatalog.set_definition(id, gear["set_defs"])
		var old_parts: int = int(old.get(id, {}).get("part_count", 0))
		var new_parts: int = int(fresh.get(id, {}).get("part_count", 0))
		var thresholds: Array = []
		for threshold: Dictionary in definition["thresholds"]:
			var source: Dictionary = threshold.duplicate(true)
			source["source_kind"] = "set"
			source["source_id"] = id
			source["threshold"] = threshold["count"]
			thresholds.append({"required_parts": threshold["count"], "before_active": old_parts >= int(threshold["count"]),
				"after_active": new_parts >= int(threshold["count"]), "effect_rows": _source_effects(source, martial)})
		rows.append({"set_id": id, "label": definition["display_name"], "before_parts": old_parts, "after_parts": new_parts, "thresholds": thresholds})
	return rows


static func _stats(values: Dictionary) -> Array:
	var rows: Array = []
	for key: String in _sorted_keys(values):
		if typeof(values[key]) == TYPE_INT:
			rows.append(_stat(key, values[key], ""))
	return rows


static func _stat(key: String, value: int, unit: String) -> Dictionary:
	return {"key": key, "label": LABELS.get(key, key), "unit": unit, "value": value}


static func _changes(before: Array, after: Array) -> Array:
	var old := _index(before, "key")
	var rows: Array = []
	for value: Dictionary in after:
		var prior: int = int(old.get(value["key"], {}).get("value", 0))
		rows.append({"key": value["key"], "label": value["label"], "unit": value["unit"], "before": prior, "after": value["value"], "delta": int(value["value"]) - prior})
	return rows


static func _effect(id: String, label: String, description: String, source_id: String, kind: String, support: String = "supported", condition: String = "", budget: String = "") -> Dictionary:
	return {"effect_id": id, "label": label, "description": description, "source_id": source_id, "source_kind": kind, "support_status": support, "condition_label": condition, "budget_label": budget}


static func _info(key: String, label: String, value: String, detail: String) -> Dictionary:
	return {"key": key, "label": label, "value": value, "detail": detail}


static func _action(enabled: bool, reason: String = "") -> Dictionary:
	return {"enabled": enabled, "reason": reason}


static func _any_quote(quotes: Dictionary) -> bool:
	for quote: Dictionary in quotes.values():
		if quote["enabled"]:
			return true
	return false


static func _item_visual(descriptor: Dictionary) -> String:
	if ITEM_VISUALS.has(descriptor["id"]):
		return ITEM_VISUALS[descriptor["id"]]
	if descriptor["item_type"] == "manual":
		return "item.manual"
	if descriptor["item_type"] == "consumable":
		if descriptor["tags"].has("food"):
			return "item.food"
		if descriptor["tags"].has("medicine"):
			return "item.medicine"
	return ""


static func _equipment_category(slots: Array) -> String:
	var first: String = slots[0]
	if first in ["ring_left", "ring_right"]:
		return "ring"
	if first in ["talisman_left", "talisman_right"]:
		return "talisman"
	return first


static func _sorted_keys(value: Dictionary) -> Array:
	var keys: Array = value.keys()
	keys.sort()
	return keys


static func _index(rows: Array, key: String) -> Dictionary:
	var result: Dictionary = {}
	for row: Dictionary in rows:
		result[row[key]] = row
	return result


static func _text(value: Variant, allow_empty: bool) -> bool:
	return value is String and value.length() <= 4096 and (allow_empty or not value.is_empty())


static func _empty_preview(request: Dictionary) -> Dictionary:
	return {"schema_version": 1, "session_id": _response_text(request.get("session_id", "")),
		"request_id": _response_text(request.get("request_id", "")),
		"draft_revision": request.get("draft_revision", 0) if typeof(request.get("draft_revision", 0)) == TYPE_INT else 0,
		"base_binding": _response_text(request.get("base_binding", "")),
		"content_binding": _response_text(request.get("content_binding", "")),
		"status": "invalid", "resolved_selection": request["selection"].duplicate(true) if Martial.selection_shape_valid(request.get("selection")) and DTO.validate(request["selection"], "Selection").is_empty() else _empty_selection(),
		"stat_changes": [], "slot_changes": [], "technique_changes": [], "set_threshold_changes": [], "effect_sources": [], "budget_rows": [], "cost_rows": [], "errors": [], "save": _action(false), "apply": _action(false)}


static func _response_text(value: Variant) -> String:
	return value if value is String and value.length() <= 4096 else ""


static func _preview_error(response: Dictionary, status: String, field: String, diagnostic: String) -> Dictionary:
	response["status"] = status
	response["errors"] = [{"code": status, "field_key": field, "subject_id": "", "message": diagnostic}]
	response["save"] = _action(false, diagnostic)
	response["apply"] = _action(false, diagnostic)
	return response
