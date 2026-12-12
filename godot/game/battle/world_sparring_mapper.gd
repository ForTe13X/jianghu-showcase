class_name WorldSparringMapper
extends RefCounted
## B01 source inspection for a future world -> realtime sparring adapter.
## The caller supplies already-loaded legacy definitions, item definitions and the
## RtContentLoader content_hash. This class does no I/O, changes no input, and
## never returns a playable RT scenario or substitutes a demo deck.

const MAPPING_VERSION: int = 34
const GeometryProjection = preload("res://game/battle/world_sparring_geometry_projection.gd")
## The accepted B01 fixed-median candidate factors legacy DAMAGE_SCALE_BP into
## its integer inputs. This is a preview conversion; variance remains discarded.
const DAMAGE_SCALE_DIVISOR: int = 5
const DAMAGE_MAPPING_POLICY: String = "fixed_median"
## Owner-selected B01 interpretation of source skill reach in the RT board.
const RANGE_MAPPING_POLICY: String = "owner_selected_rt_cell_range_v1"
const SKILL_CANDIDATE_CATALOG_ID: String = "rt_world_sparring_skill_candidates_v1"
const DECK_CANDIDATE_CATALOG_ID: String = "rt_world_sparring_deck_candidates_v1"
const SKILL_PROFILE_BLOCK_DETAIL: String = "No source-matched, versioned experiment profile is available for this skill; a candidate profile cannot be inferred from the legacy definition."
## Owner-selected starting conversion for effects authored in legacy battle turns.
const LEGACY_TURN_TO_RT_TICKS: int = 30
const LEGACY_TURN_EFFECT_MAPPING_POLICY: String = "source_qi_regen_legacy_turn_30_rt_ticks_v1"
const ACTION_SPEED_REFERENCE: int = 14
const ADJACENT_ALL_TARGET_POLICY: String = "all_cardinal_adjacent_opponents_at_contact"
const NEAREST_ENEMY_TARGET_POLICY: String = "nearest_opponent_by_manhattan_then_actor_id"
const LOWEST_HP_ENEMY_TARGET_POLICY: String = "lowest_hp_then_manhattan_then_actor_id"
const PRIORITY_CONTROLLER_TARGET_POLICY: String = "priority_controller_by_manhattan_then_actor_id"
const TARGET_ROLE_MAPPING_POLICY: String = "source_encounter_unit_roles_identity_v1"
const WORLD_SKILL_SELECTION_POLICY: String = "selected_world_loadout_slots_only_v1"
const SINGLE_OPPONENT_TARGET_MAPPING_POLICY: String = "single_opponent_target_identity_v1"
const SINGLE_OPPONENT_ADJACENT_SET_POLICY: String = "single_opponent_adjacent_set_v1"
const DUEL_POISE_MAPPING_POLICY: String = "owner_selected_exact_duel_poise_40_35_v1"
const DUEL_PLAYER_POISE: int = 40
const DUEL_RIVAL_POISE: int = 35
const JINGANG_CANDIDATE_POISE_MAPPING_POLICY: String = "owner_selected_jingang_detached_poise_35_v1"
const JINGANG_CANDIDATE_POISE: int = 35
const SCENARIO_ID: String = "rt.scenario.qinghe_sparring"
const SOURCE_ENCOUNTER_ID: String = "encounter.qinghe.duel_rival"
const SOURCE_TOPOLOGY_ID: String = "topology.arena.narrow_alley"
const SOURCE_JINGANG_ENCOUNTER_ID: String = "encounter.qinghe.pareto_boss_control"
const SOURCE_JINGANG_TOPOLOGY_ID: String = "topology.arena.standoff"
const JINGANG_STATUS_ID: String = "status.qinghe.jingang_bufang"
const JINGANG_STATUS_MAPPING_POLICY: String = "source_jingang_permanent_start_status_v1"
const JINGANG_STANCE_MAPPING_POLICY: String = "source_kill_stance_rt_npc_candidate_v1"
const PLAYER_KILL_STANCE_MAPPING_POLICY: String = "source_kill_stance_rt_player_candidate_v1"
const RT_STANCE_DIVERGENCE_POLICY: String = "adr_0020_rt_stance_policy_v1"
const RT_POLICY_VERSION: String = "rt_policy_v1"
const KILL_STANCE_ACTION_PRIORITY := ["no_stance_hidden_rows_for_kill",
	"source_skill_slots_in_ascending_order", "no_stance_fallback_rows_for_kill",
	"basic_attack_then_move_then_idle"]
const WORLD_PLAYER_ACTOR_ID: String = "world_player"
const WORLD_RIVAL_ACTOR_ID: String = "world_rival"


## Return {ok:false, reasons, source_hash, setup_hash, setup_preview}.
## source_hash pins the entire canonical world image. setup_hash pins only the
## combat-relevant detached preview and static RT content identity. A nonempty
## setup_hash does NOT mean the preview can be passed to RtBattleFactory.
static func inspect(world_state: Variant, legacy_libs: Dictionary, item_defs: Dictionary,
		rt_content_hash: String, skill_candidate_catalog: Dictionary = {},
		deck_candidate_catalog: Dictionary = {}) -> Dictionary:
	var out := {"ok": false, "mapping_version": MAPPING_VERSION, "reasons": [],
		"source_hash": "", "setup_hash": "", "setup_preview": {}}
	var reasons: Array = out["reasons"]
	if not SkeletonGameState.is_valid(world_state):
		_add_reason(reasons, "invalid_world_state", "state", "Canonical world state failed its shape gate")
		return out
	var state: Dictionary = world_state
	var player: Dictionary = state["player"]
	var inventory: Dictionary = state[SkeletonGameState.INVENTORY_KEY]
	# This retained B01 inspector only understands the historical definition-ID
	# inventory. Rich worlds stay source-bound and blocked, never projected back
	# into a fabricated V1 ownership image just to produce a preview.
	if not LtInventory.is_valid(inventory):
		out["source_hash"] = StateHash.of(state)
		_add_reason(reasons, "unsupported_world_inventory", "inventory",
			"B01 preflight requires InventoryV1; rich inventory has no reviewed B01 mapping")
		return out
	var loadout_id: String = player["loadout_id"]
	var stats: Dictionary = player["stats"]
	if not _valid_player_stats(stats, int(player[SkeletonGameState.PLAYER_HP_MAX_KEY])):
		_add_reason(reasons, "invalid_player_stats", "player.stats",
			"Expected seven nonnegative integer stats and 1 <= current HP <= hp_max")
		return out
	if not SkeletonGameState.is_build_unlocked(state, loadout_id):
		_add_reason(reasons, "locked_world_loadout", loadout_id,
			"Selected build is not unlocked by inventory.learned_skills")
	var source_hash := StateHash.of(state)
	if source_hash.is_empty():
		_add_reason(reasons, "uncanonical_world_state", "state", "StateHash rejected the world image")
		return out
	out["source_hash"] = source_hash
	if not _is_sha256(rt_content_hash):
		_add_reason(reasons, "invalid_rt_content_hash", "rt_content",
			"Expected the SHA-256 content_hash returned by RtContentLoader")
		return out
	if typeof(legacy_libs.get("loadouts")) != TYPE_DICTIONARY or \
			typeof(legacy_libs.get("skills")) != TYPE_DICTIONARY or \
			typeof(legacy_libs.get("mindlaws")) != TYPE_DICTIONARY:
		_add_reason(reasons, "invalid_legacy_libraries", "legacy_libs",
			"Expected BattleAssembler.load_libs loadouts, skills and mindlaws dictionaries")
		return out
	var loadouts: Dictionary = legacy_libs["loadouts"]
	var skills: Dictionary = legacy_libs["skills"]
	var mindlaws: Dictionary = legacy_libs["mindlaws"]
	var status_defs: Dictionary = legacy_libs.get("statuses", {}) \
		if typeof(legacy_libs.get("statuses", {})) == TYPE_DICTIONARY else {}
	if not loadouts.has(loadout_id) or not (loadouts[loadout_id] is LoadoutDef):
		_add_reason(reasons, "missing_world_loadout", loadout_id,
			"Selected build has no validated LoadoutDef")
		return out
	var loadout: LoadoutDef = loadouts[loadout_id]
	if loadout.character_id != loadout_id:
		_add_reason(reasons, "mismatched_world_loadout", loadout_id,
			"LoadoutDef.character_id differs from player.loadout_id")
		return out
	var rt_stance_mapping_candidate := _player_kill_stance_candidate(loadout)
	if rt_stance_mapping_candidate.is_empty():
		_add_reason(reasons, "unmapped_world_stance", loadout_id,
			"Selected player loadout stance has no source-backed RT candidate")

	var source_skills: Dictionary = {}
	var rt_skill_effect_preview: Dictionary = {}
	var rt_skill_accuracy_preview: Dictionary = {}
	var rt_skill_candidate_profile_preview: Dictionary = {}
	var rt_skill_target_preview: Array[Dictionary] = []
	var candidate_catalog_valid := _is_skill_candidate_catalog(skill_candidate_catalog)
	if not skill_candidate_catalog.is_empty() and not candidate_catalog_valid:
		_add_reason(reasons, "invalid_world_skill_candidate_catalog", SKILL_CANDIDATE_CATALOG_ID,
			"Expected a schema-v1 experiment-only catalog with not_runtime_content=true")
	var deck_candidate_catalog_valid := _is_deck_candidate_catalog(deck_candidate_catalog)
	if not deck_candidate_catalog.is_empty() and not deck_candidate_catalog_valid:
		_add_reason(reasons, "invalid_world_deck_candidate_catalog", DECK_CANDIDATE_CATALOG_ID,
			"Expected a schema-v1 experiment-only deck catalog with not_runtime_content=true")
	var definitions_complete := true
	for slot_index in loadout.slots.size():
		var slot: Dictionary = loadout.slots[slot_index] as Dictionary
		var skill_id: String = String(slot["skill_id"])
		if not skills.has(skill_id) or not (skills[skill_id] is SkillDef):
			_add_reason(reasons, "missing_world_skill", skill_id, "Loadout skill has no validated SkillDef")
			definitions_complete = false
			continue
		var skill: SkillDef = skills[skill_id]
		source_skills[skill_id] = skill.to_dict()
		rt_skill_accuracy_preview[skill_id] = {"source_accuracy_mod_bp": skill.accuracy_mod,
			"rt_field": "accuracy_mod_bp", "policy": "legacy_skill_evasion_v1",
			"status": "candidate_kernel_supported"}
		var mapped_effects: Array[Dictionary] = []
		var skill_candidate_preview := _skill_candidate_preview(skill, status_defs,
			skill_candidate_catalog if candidate_catalog_valid else {})
		if skill_candidate_preview.is_empty():
			_add_reason(reasons, "unmapped_world_skill", skill_id, SKILL_PROFILE_BLOCK_DETAIL)
		else:
			rt_skill_candidate_profile_preview[skill_id] = skill_candidate_preview
			_add_reason(reasons, "experiment_only_world_skill", skill_id,
				String(skill_candidate_preview.get("block_detail", "Candidate profile is not runtime content")))
		for effect in skill.effects:
			var effect_def: Dictionary = effect as Dictionary
			# Legacy damage is the base attack resolved from SkillDef.power. It is
			# covered by the skill conversion blocker above, not an unknown extra
			# RT effect. Keep additional effects individually named below.
			if String(effect_def.get("type", "")) == "damage":
				continue
			var mapped_effect := _map_world_skill_effect(effect_def, status_defs)
			if mapped_effect.is_empty():
				_add_reason(reasons, "unmapped_world_effect", skill_id,
					_world_effect_block_detail(effect_def))
			else:
				mapped_effects.append(mapped_effect)
		if not mapped_effects.is_empty():
			rt_skill_effect_preview[skill_id] = mapped_effects
		var target_rule := String(slot.get("target_rule", ""))
		if target_rule.is_empty():
			target_rule = skill.target_rule_default
		var target_candidate := _map_world_target_candidate(skill, target_rule)
		var source_conditions: Array = slot.get("conditions", [])
		var candidate_conditions: Array = _map_world_conditions(source_conditions)
		var target_status := "blocked"
		var target_block_detail := _world_target_block_detail(target_rule)
		var source_selector_profile := _world_target_source_profile(skill, target_rule)
		if target_candidate.is_empty():
			_add_target_rule_reason(reasons, skill_id, target_rule, target_block_detail)
		else:
			target_status = "candidate_only_pending_review"
			_add_target_rule_reason(reasons, skill_id, target_rule,
			String(target_candidate.get("block_detail",
				"%s remains blocked pending world-zone to RT-cell topology and sparring review" % target_rule)))
		rt_skill_target_preview.append({
			"slot_index": slot_index,
			"skill_id": skill_id,
			"source_target_rule": target_rule,
			"source_selector_profile": source_selector_profile,
			"source_conditions": source_conditions.duplicate(true),
			"candidate_conditions": candidate_conditions.duplicate(true),
			"condition_status": "candidate_kernel_supported" if source_conditions.is_empty()
				or not candidate_conditions.is_empty() else "blocked",
			"candidate": target_candidate,
			"status": target_status,
		})
		if not source_conditions.is_empty() and candidate_conditions.is_empty():
			_add_reason(reasons, "unmapped_world_conditions", skill_id,
				"Legacy condition is outside the supported target_has_status card gate")
	var source_passive: Dictionary = {}
	var rt_passive_reaction: Dictionary = {}
	if not loadout.passive_id.is_empty():
		if not mindlaws.has(loadout.passive_id) or not (mindlaws[loadout.passive_id] is MindlawDef):
			_add_reason(reasons, "missing_world_passive", loadout.passive_id,
				"Loadout passive has no validated MindlawDef")
			definitions_complete = false
		else:
			var passive: MindlawDef = mindlaws[loadout.passive_id]
			source_passive = passive.to_dict()
			rt_passive_reaction = _map_world_passive(passive, status_defs)
			if rt_passive_reaction.is_empty():
				_add_reason(reasons, "unmapped_world_passive", loadout.passive_id,
					"The source passive does not match a supported charged shield or guaranteed-crit profile")
	if not loadout.lightness_id.is_empty():
		_add_reason(reasons, "unmapped_world_lightness", loadout.lightness_id,
			"Movement technique has no reviewed RT mapping")

	var equipped: Dictionary = inventory["equipped"]
	var owned: Dictionary = inventory["owned"]
	var equipped_defs: Dictionary = {}
	var equipped_status_defs: Dictionary = {}
	var rt_hit_effect_preview: Dictionary = {}
	var dormant_equipment_skill_grants: Array[Dictionary] = []
	for slot in LtInventory.EQUIP_SLOTS:
		var item_id: String = equipped[slot]
		if item_id.is_empty():
			continue
		if int(owned.get(item_id, 0)) < 1:
			_add_reason(reasons, "unowned_equipped_item", item_id,
				"Equipped item must have positive inventory.owned count")
			definitions_complete = false
		if not item_defs.has(item_id) or not (item_defs[item_id] is LtItemDef):
			_add_reason(reasons, "missing_equipped_item", item_id,
				"Equipped item has no validated LtItemDef")
			definitions_complete = false
			continue
		var item: LtItemDef = item_defs[item_id]
		if item.id != item_id or item.equip_slot != slot:
			_add_reason(reasons, "invalid_equipped_slot", item_id,
				"Item definition ID or equip_slot differs from canonical inventory")
			definitions_complete = false
		equipped_defs[slot] = item.to_dict()
		for stat_key in item.stat_mods:
			# Equipment speed is consumed by the selected source_ratio_v1 action-cycle mapping.
			if stat_key != "attack" and stat_key != "defense" and stat_key != "speed":
				_add_reason(reasons, "unmapped_equipment_stat", item_id, String(stat_key))
		for status_id in item.grant_status_ids:
			if not status_defs.has(status_id) or not (status_defs[status_id] is StatusDef):
				_add_reason(reasons, "missing_equipment_status_definition", item_id, String(status_id))
				definitions_complete = false
			else:
				var status: StatusDef = status_defs[status_id]
				equipped_status_defs[String(status_id)] = status.to_dict()
				var hit_effect: Dictionary = _map_equipment_hit_effect(status)
				if hit_effect.is_empty() or not rt_hit_effect_preview.is_empty():
					_add_reason(reasons, "unmapped_equipment_status", item_id, String(status_id))
				else:
					rt_hit_effect_preview = hit_effect
		for skill_id in item.grant_skill_ids:
			# Loot's v1 build contract keeps grant_skill_ids in the inventory ledger;
			# they do not enter the legacy battle loadout and must not become RT cards.
			dormant_equipment_skill_grants.append({"item_id": item_id, "skill_id": String(skill_id),
				"policy": "legacy_ledger_only_v1"})
	if not definitions_complete:
		return out

	# Reuse the world equipment projection once, on a new character value. Never
	# write effective stats into GameState.player.stats or a static RT scenario.
	var character := {"stats": stats.duplicate(true), "statuses": []}
	var augmented: Variant = LtBuildAssembler.augment(character, inventory, item_defs)
	if typeof(augmented) != TYPE_DICTIONARY:
		_add_reason(reasons, "equipment_projection_failed", "inventory.equipped",
			"LtBuildAssembler could not project equipment")
		return out
	var effective: Dictionary = augmented["stats"]
	# Legacy BattleAssembler._unit_state and BattleSim do not project or consume
	# stamina. Keep its world/equipment value in the detached source preview, but
	# do not invent an RT combat stat for a field that legacy combat ignores.
	if int(effective["speed"]) < 1:
		_add_reason(reasons, "unmapped_world_stat", "speed",
			"source_ratio_v1 requires a positive effective source speed")
	# No world poise or authored RT deck currently exists. These permanent gates
	# prevent an empty/simplified loadout from being mistaken for a playable setup.
	_add_reason(reasons, "unmapped_world_poise", "player",
		"World player has no authoritative RT poise/poise_max source")
	var rt_deck_candidate_preview := _deck_candidate_preview(loadout_id, loadout,
		rt_skill_candidate_profile_preview,
		deck_candidate_catalog if deck_candidate_catalog_valid else {}, "builds", rt_passive_reaction)
	_add_deck_mapping_reason(reasons, loadout_id, rt_deck_candidate_preview,
		"No production RT deck preserves the selected world loadout")
	var preview := {
		"mapping_version": MAPPING_VERSION,
		"scenario_id": SCENARIO_ID,
		"rt_content_hash": rt_content_hash,
		# The canonical save stores the selected build in player.loadout_id, while
		# the protagonist identity is the fixed SkeletonGameState.PLAYER_LOADOUT.
		# Keep those identities separate so a build switch cannot impersonate a
		# different world character in the detached battle setup.
		"world_identity": {
			"source_key": "player",
			"world_character_id": SkeletonGameState.PLAYER_LOADOUT,
			"rt_actor_id": WORLD_PLAYER_ACTOR_ID,
			"selected_loadout_id": loadout_id,
		},
		"skill_selection_mapping_policy": _skill_selection_mapping_policy(),
		"world_loadout": loadout.to_dict(),
		"rt_stance_mapping_candidate": rt_stance_mapping_candidate.duplicate(true),
		"world_skill_defs": source_skills,
		# These are only the effect fields already supported by the RT kernel. They
		# are not complete skill/card definitions and cannot authorize battle entry.
		"rt_skill_effect_preview": rt_skill_effect_preview,
		"rt_skill_accuracy_preview": rt_skill_accuracy_preview,
		"rt_skill_candidate_profile_preview": rt_skill_candidate_profile_preview,
		"skill_candidate_catalog_pin": _skill_candidate_catalog_pin(rt_skill_candidate_profile_preview),
		"rt_deck_candidate_preview": rt_deck_candidate_preview,
		# Target candidates retain their slot position and remain blocked until the
		# world-zone/RT-cell topology and contact semantics receive review.
		"rt_skill_target_preview": rt_skill_target_preview,
		"skill_effect_mapping_policy": {
			"legacy_turn_to_rt_ticks": LEGACY_TURN_TO_RT_TICKS,
			"status.stun": "owner_selected_starting_tuning_value",
			"status.chill": "owner_selected_action_window_delay",
		},
		"world_passive_def": source_passive,
		"rt_passive_reaction": rt_passive_reaction.duplicate(true),
		"player_base_stats": stats.duplicate(true),
		"player_hp_max": int(player[SkeletonGameState.PLAYER_HP_MAX_KEY]),
		"player_current_qi": int(player[SkeletonGameState.PLAYER_CURRENT_QI_KEY]),
		"equipped_ids": equipped.duplicate(true),
		"equipped_item_defs": equipped_defs,
		"equipped_status_defs": equipped_status_defs,
		"rt_hit_effect_preview": rt_hit_effect_preview.duplicate(true),
		"dormant_equipment_skill_grants": dormant_equipment_skill_grants,
		"effective_stats": effective.duplicate(true),
		"effective_statuses": (augmented["statuses"] as Array).duplicate(true),
		"world_stat_mapping_policy": {
			"stamina": "preserved_in_source_preview; omitted_by_legacy_BattleAssembler",
			"evasion": "direct_source_value; used by legacy_skill_evasion_v1",
			"speed": "direct_effective_source_value; scales RT action cycle with source_ratio_v1; does not preserve legacy initiative",
			"qi": "current_from_player.current_qi; maximum_from_effective_inner",
		},
		"rt_ruleset_requirements": {
			"qi_cap_min": int(effective["inner"]),
			"hit_chance_policy": "legacy_skill_evasion_v1",
			"action_speed_policy": "source_ratio_v1",
			"action_speed_reference": ACTION_SPEED_REFERENCE,
			"enabled_effect_kinds": _enabled_effect_kinds(rt_hit_effect_preview,
				rt_skill_effect_preview, rt_passive_reaction, rt_skill_candidate_profile_preview),
		},
		"damage_mapping_policy": {
			"policy": DAMAGE_MAPPING_POLICY,
			"source_scale_divisor": DAMAGE_SCALE_DIVISOR,
			"variance": "discarded",
			"elemental_resistance_fold": "clamp(10000 - signed target resistance, 0, 30000), integer floor before critical; no additional RNG",
		},
		"skill_range_mapping_policy": _skill_range_mapping_policy(),
		"rt_actor_stat_preview": {
			"hp": int(effective["hp"]),
			"hp_max": int(player[SkeletonGameState.PLAYER_HP_MAX_KEY]),
			"qi": int(player[SkeletonGameState.PLAYER_CURRENT_QI_KEY]),
			"qi_max": int(effective["inner"]),
			"attack": _map_damage_stat(int(effective["attack"])),
			"defense": _map_damage_stat(int(effective["defense"])),
			"evasion": int(effective["evasion"]),
			"speed": int(effective["speed"]),
		},
		"hit_chance_mapping_policy": _hit_chance_mapping_policy(),
	}
	var setup_hash := StateHash.of(preview)
	if setup_hash.is_empty():
		_add_reason(reasons, "uncanonical_setup_preview", "setup_preview",
			"StateHash rejected the detached combat preview")
		return out
	out["setup_preview"] = preview
	out["setup_hash"] = setup_hash
	return out


## Inspect both participants using the exact encounter setup assembled by the
## live world route. The enemy snapshot and its source definitions are pinned
## for review, but this method still does not build a playable RT state.
static func inspect_duel(world_state: Variant, source_setup: Variant,
		legacy_libs: Dictionary, item_defs: Dictionary, rt_content_hash: String,
		skill_candidate_catalog: Dictionary = {}, deck_candidate_catalog: Dictionary = {},
		source_arena: Variant = null, authored_arena: Variant = null) -> Dictionary:
	var out := inspect(world_state, legacy_libs, item_defs, rt_content_hash,
		skill_candidate_catalog, deck_candidate_catalog)
	var reasons: Array = out["reasons"]
	if not (source_setup is EncounterSetup):
		_add_reason(reasons, "missing_world_sparring_setup", SOURCE_ENCOUNTER_ID,
			"Expected the EncounterSetup assembled by the live Qinghe rival route")
		return out
	var player_preview_value: Variant = out.get("setup_preview", {})
	if typeof(player_preview_value) != TYPE_DICTIONARY or (player_preview_value as Dictionary).is_empty():
		_add_reason(reasons, "missing_world_player_preview", "player",
			"Player mapping must produce a source preview before the opponent can be pinned")
		return out

	var setup := source_setup as EncounterSetup
	if setup.id != SOURCE_ENCOUNTER_ID or setup.topology_id != SOURCE_TOPOLOGY_ID:
		_add_reason(reasons, "unexpected_world_sparring_setup", setup.id,
			"Expected the authored Qinghe menu duel and its narrow-alley topology")
		return out
	var geometry := GeometryProjection.project(setup, source_arena, authored_arena)
	if not bool(geometry.get("ok", false)):
		_add_reason(reasons, "unmapped_world_topology", setup.topology_id,
			"狭巷实时格点来源尚未通过本次装配核验：%s" % String(geometry.get("reason", "")))
	var setup_data := setup.to_dict()
	var source_setup_hash := StateHash.of(setup_data)
	if source_setup_hash.is_empty():
		_add_reason(reasons, "uncanonical_world_sparring_setup", setup.id,
			"StateHash rejected the assembled source encounter")
		return out

	var source_units: Array = setup_data.get("units", [])
	var player_units: Array[Dictionary] = []
	var enemy_units: Array[Dictionary] = []
	for unit_value: Variant in source_units:
		if typeof(unit_value) != TYPE_DICTIONARY:
			_add_reason(reasons, "invalid_world_sparring_unit", setup.id,
				"Encounter units must remain normalized dictionaries")
			return out
		var unit: Dictionary = unit_value
		if String(unit.get("side", "")) == "player":
			player_units.append(unit)
		elif String(unit.get("side", "")) == "enemy":
			enemy_units.append(unit)
	if player_units.size() != 1 or enemy_units.size() != 1:
		_add_reason(reasons, "unsupported_world_sparring_shape", setup.id,
			"The Qinghe voluntary duel must contain exactly one player and one rival")
		return out

	var preview: Dictionary = (player_preview_value as Dictionary).duplicate(true)
	var player_unit: Dictionary = player_units[0]
	var player_character: Dictionary = player_unit.get("character", {})
	var identity: Dictionary = preview.get("world_identity", {})
	if String(player_character.get("id", "")) != String(identity.get("world_character_id", "")) \
			or String(player_unit.get("loadout_id", "")) != String(identity.get("selected_loadout_id", "")) \
			or player_character.get("stats", {}) != preview.get("effective_stats", {}):
		_add_reason(reasons, "world_sparring_player_mismatch", setup.id,
			"The assembled encounter player must match this canonical state, selected build and one-time equipment projection")
		return out

	var opponent_result := _inspect_source_opponent(enemy_units[0], setup, legacy_libs,
		String(rt_content_hash), skill_candidate_catalog, deck_candidate_catalog)
	var opponent_reasons: Array = opponent_result.get("reasons", [])
	reasons.append_array(opponent_reasons)
	var opponent_preview: Dictionary = opponent_result.get("preview", {})
	if opponent_preview.is_empty():
		return out
	var player_roles: Array = (player_unit.get("roles", []) as Array).duplicate()
	var rival_unit: Dictionary = enemy_units[0]
	var rival_roles: Array = (rival_unit.get("roles", []) as Array).duplicate()
	var target_role_mapping := {
		"policy": TARGET_ROLE_MAPPING_POLICY,
		"source_path": "EncounterSetup.units[].roles",
		"rt_field": "RtScenarioDef.units[].target_roles",
		"source_encounter_id": setup.id,
		"status": "candidate_only_pinned",
		"actors": {
			WORLD_PLAYER_ACTOR_ID: {"source_unit_id": String(player_unit.get("id", "")),
				"source_roles": player_roles.duplicate(), "rt_target_roles": player_roles.duplicate()},
			WORLD_RIVAL_ACTOR_ID: {"source_unit_id": String(rival_unit.get("id", "")),
				"source_roles": rival_roles.duplicate(), "rt_target_roles": rival_roles.duplicate()},
		},
	}
	preview["source_target_roles"] = player_roles.duplicate()
	preview["rt_target_role_mapping"] = target_role_mapping.duplicate(true)
	opponent_preview["source_target_roles"] = rival_roles.duplicate()
	opponent_preview["rt_target_role_mapping"] = target_role_mapping.duplicate(true)
	_pin_target_role_candidates(preview, WORLD_PLAYER_ACTOR_ID, target_role_mapping)
	_pin_target_role_candidates(opponent_preview, WORLD_RIVAL_ACTOR_ID, target_role_mapping)
	_pin_single_opponent_target_candidates(preview)
	_pin_single_opponent_target_candidates(opponent_preview)
	_pin_priority_controller_reason_details(reasons, preview, opponent_preview)
	_remove_single_opponent_target_blockers(reasons, preview, opponent_preview)
	var poise_policy := _pin_exact_duel_poise_candidates(preview, opponent_preview)
	preview["duel_poise_mapping_policy"] = poise_policy
	_remove_exact_duel_poise_blockers(reasons)
	var legacy_turn_effect_mapping := _pin_exact_duel_legacy_turn_effects(
		preview, opponent_preview, player_unit, rival_unit)
	if legacy_turn_effect_mapping.is_empty():
		_add_reason(reasons, "invalid_world_qi_regen", setup.id,
			"Exact-duel source units must carry nonnegative integer qi_regen values")
		return out
	preview["legacy_turn_effects_mapping_policy"] = legacy_turn_effect_mapping.duplicate(true)
	preview["duel_ruleset_requirements"] = _duel_ruleset_requirements(preview, opponent_preview)
	preview["source_encounter_id"] = setup.id
	preview["source_encounter_hash"] = source_setup_hash
	preview["source_topology_id"] = setup.topology_id
	if bool(geometry.get("ok", false)):
		preview["geometry_projection"] = geometry.duplicate(true)
	preview["opponent_preview"] = opponent_preview
	var player_pin := _player_participant_pin(preview)
	var player_pin_hash := StateHash.of(player_pin)
	var opponent_pin_hash := StateHash.of(_opponent_participant_pin(opponent_preview))
	if player_pin_hash.is_empty() or opponent_pin_hash.is_empty():
		_add_reason(reasons, "uncanonical_participant_setup", setup.id,
			"Both participant previews must have independent canonical setup hashes")
		return out
	preview["participant_setup_hashes"] = {
		WORLD_PLAYER_ACTOR_ID: player_pin_hash,
		WORLD_RIVAL_ACTOR_ID: opponent_pin_hash,
	}
	preview["participant_identities"] = [identity.duplicate(true),
		(opponent_preview["world_identity"] as Dictionary).duplicate(true)]
	var pair_hash := StateHash.of(preview)
	if pair_hash.is_empty():
		_add_reason(reasons, "uncanonical_duel_setup_preview", setup.id,
			"StateHash rejected the two-participant detached preview")
		return out
	out["setup_preview"] = preview
	out["setup_hash"] = pair_hash
	out["ok"] = reasons.is_empty()
	return out


static func _inspect_source_opponent(unit: Dictionary, source_setup: EncounterSetup,
		legacy_libs: Dictionary, rt_content_hash: String,
		skill_candidate_catalog: Dictionary = {},
		deck_candidate_catalog: Dictionary = {}) -> Dictionary:
	var result := {"preview": {}, "reasons": []}
	var reasons: Array = result["reasons"]
	var character_value: Variant = unit.get("character", {})
	if typeof(character_value) != TYPE_DICTIONARY:
		_add_reason(reasons, "invalid_world_opponent", String(unit.get("id", "rival")),
			"The assembled rival must include its normalized source CharacterState")
		return result
	var character: Dictionary = character_value
	var character_id := String(character.get("id", ""))
	var loadout_id := String(unit.get("loadout_id", ""))
	var is_jingang_source_candidate := _is_jingang_source_unit(unit, source_setup,
		character_id, loadout_id)
	if (character_id != "npc.qinghe.rival" or loadout_id != character_id) \
			and not is_jingang_source_candidate:
		_add_reason(reasons, "unexpected_world_opponent", character_id,
			"The voluntary duel must retain its authored rival, or use the exact detached Jin’gang source candidate")
		return result
	var stats_value: Variant = character.get("stats", {})
	if typeof(stats_value) != TYPE_DICTIONARY:
		_add_reason(reasons, "invalid_world_opponent_stats", character_id,
			"Rival source stats must be a dictionary")
		return result
	var stats: Dictionary = stats_value
	if stats.size() != Stats.STAT_KEYS.size():
		_add_reason(reasons, "invalid_world_opponent_stats", character_id,
			"Rival source stats do not match the canonical Stats shape")
		return result
	for stat_key: String in Stats.STAT_KEYS:
		if typeof(stats.get(stat_key, null)) != TYPE_INT or int(stats[stat_key]) < 0:
			_add_reason(reasons, "invalid_world_opponent_stats", character_id,
				"Rival source stat '%s' must be a nonnegative integer" % stat_key)
			return result
	if int(stats.get("hp", 0)) < 1:
		_add_reason(reasons, "invalid_world_opponent_stats", character_id,
			"Rival must begin with positive current HP")
		return result

	var loadouts_value: Variant = legacy_libs.get("loadouts", {})
	var skills_value: Variant = legacy_libs.get("skills", {})
	var mindlaws_value: Variant = legacy_libs.get("mindlaws", {})
	if typeof(loadouts_value) != TYPE_DICTIONARY or typeof(skills_value) != TYPE_DICTIONARY \
			or typeof(mindlaws_value) != TYPE_DICTIONARY:
		_add_reason(reasons, "invalid_legacy_libraries", "legacy_libs",
			"Expected validated loadouts, skills and mindlaws for the rival")
		return result
	var loadouts: Dictionary = loadouts_value
	var skills: Dictionary = skills_value
	var mindlaws: Dictionary = mindlaws_value
	if not loadouts.has(loadout_id) or not (loadouts[loadout_id] is LoadoutDef):
		_add_reason(reasons, "missing_world_loadout", loadout_id,
			"Authored rival loadout has no validated LoadoutDef")
		return result
	var loadout: LoadoutDef = loadouts[loadout_id]
	if loadout.character_id != character_id:
		_add_reason(reasons, "mismatched_world_loadout", loadout_id,
			"Rival LoadoutDef.character_id differs from the encounter character")
		return result

	var source_skill_defs: Dictionary = {}
	var skill_effect_preview: Dictionary = {}
	var skill_accuracy_preview: Dictionary = {}
	var skill_candidate_profile_preview: Dictionary = {}
	var skill_target_preview: Array[Dictionary] = []
	var status_defs: Dictionary = legacy_libs.get("statuses", {}) \
		if typeof(legacy_libs.get("statuses", {})) == TYPE_DICTIONARY else {}
	var candidate_catalog_valid := _is_skill_candidate_catalog(skill_candidate_catalog)
	for slot_index in loadout.slots.size():
		var slot: Dictionary = loadout.slots[slot_index]
		var skill_id := String(slot.get("skill_id", ""))
		if not skills.has(skill_id) or not (skills[skill_id] is SkillDef):
			_add_reason(reasons, "missing_world_skill", skill_id,
				"Authored rival slot has no validated SkillDef")
			continue
		var skill: SkillDef = skills[skill_id]
		source_skill_defs[skill_id] = skill.to_dict()
		var skill_candidate_preview := _skill_candidate_preview(skill, status_defs,
			skill_candidate_catalog if candidate_catalog_valid else {})
		if skill_candidate_preview.is_empty():
			_add_reason(reasons, "unmapped_world_skill", skill_id, SKILL_PROFILE_BLOCK_DETAIL)
		else:
			skill_candidate_profile_preview[skill_id] = skill_candidate_preview
			_add_reason(reasons, "experiment_only_world_skill", skill_id,
				String(skill_candidate_preview.get("block_detail", "Candidate profile is not runtime content")))
		skill_accuracy_preview[skill_id] = {"source_accuracy_mod_bp": skill.accuracy_mod,
			"rt_field": "accuracy_mod_bp", "policy": "legacy_skill_evasion_v1",
			"status": "candidate_kernel_supported"}
		var mapped_effects: Array[Dictionary] = []
		for effect_value: Variant in skill.effects:
			if typeof(effect_value) != TYPE_DICTIONARY:
				continue
			var effect: Dictionary = effect_value
			if String(effect.get("type", "")) == "damage":
				continue
			var mapped_effect := _map_world_skill_effect(effect, status_defs)
			if mapped_effect.is_empty():
				_add_reason(reasons, "unmapped_world_effect", skill_id,
					_world_effect_block_detail(effect))
			else:
				mapped_effects.append(mapped_effect)
		if not mapped_effects.is_empty():
			skill_effect_preview[skill_id] = mapped_effects
		var target_rule := String(slot.get("target_rule", ""))
		if target_rule.is_empty():
			target_rule = skill.target_rule_default
		var target_candidate := _map_world_target_candidate(skill, target_rule)
		var source_conditions: Array = slot.get("conditions", [])
		var candidate_conditions: Array = _map_world_conditions(source_conditions)
		var target_entry := {"slot_index": slot_index, "skill_id": skill_id,
			"source_target_rule": target_rule,
			"source_conditions": source_conditions.duplicate(true),
			"candidate_conditions": candidate_conditions.duplicate(true),
			"condition_status": "candidate_kernel_supported" if source_conditions.is_empty()
				or not candidate_conditions.is_empty() else "blocked",
			"candidate": target_candidate,
			"status": "candidate_only_pending_review" if not target_candidate.is_empty() else "blocked"}
		skill_target_preview.append(target_entry)
		_add_target_rule_reason(reasons, skill_id, target_rule,
			String(target_candidate.get("block_detail",
				_world_target_block_detail(target_rule))))
		if not source_conditions.is_empty() and candidate_conditions.is_empty():
			_add_reason(reasons, "unmapped_world_conditions", skill_id,
				"Legacy rival condition is outside the supported target_has_status card gate")

	var source_passive: Dictionary = {}
	var passive_reaction: Dictionary = {}
	if not loadout.passive_id.is_empty():
		if not mindlaws.has(loadout.passive_id) or not (mindlaws[loadout.passive_id] is MindlawDef):
			_add_reason(reasons, "missing_world_passive", loadout.passive_id,
				"Rival passive has no validated MindlawDef")
		else:
			var passive: MindlawDef = mindlaws[loadout.passive_id]
			source_passive = passive.to_dict()
			passive_reaction = _map_world_passive(passive, status_defs)
			if passive_reaction.is_empty():
				_add_reason(reasons, "unmapped_world_passive", loadout.passive_id,
					"Rival passive does not match a supported RT reaction profile")
	if not loadout.lightness_id.is_empty():
		_add_reason(reasons, "unmapped_world_lightness", loadout.lightness_id,
			"Rival movement technique has no reviewed RT mapping")
	if int(stats.get("speed", 0)) < 1:
		_add_reason(reasons, "unmapped_world_stat", "%s.speed" % character_id,
			"source_ratio_v1 requires a positive rival source speed")
	_add_reason(reasons, "unmapped_world_poise", character_id,
		"Rival source has no authoritative RT poise/poise_max mapping")
	var rt_deck_candidate_preview := _deck_candidate_preview(loadout_id, loadout,
		skill_candidate_profile_preview,
		deck_candidate_catalog if _is_deck_candidate_catalog(deck_candidate_catalog) else {}, "opponents",
		passive_reaction)
	_add_deck_mapping_reason(reasons, loadout_id, rt_deck_candidate_preview,
		"No production RT deck preserves the authored rival loadout")
	var source_statuses: Array = character.get("statuses", [])
	var rt_source_status_mapping_preview := _jingang_start_status_candidate(unit, source_setup,
		status_defs) if is_jingang_source_candidate else {}
	var rt_source_turn_effects_mapping_preview := _jingang_legacy_turn_effect_candidate(
		unit, source_setup) if is_jingang_source_candidate else {}
	var rt_stance_mapping_candidate := _jingang_kill_stance_candidate(
		unit, source_setup, loadout) if is_jingang_source_candidate else {}
	if is_jingang_source_candidate and rt_source_status_mapping_preview.is_empty():
		_add_reason(reasons, "unmapped_world_status", character_id,
			"Jin’gang status candidate requires the exact permanent one-stack source status and unchanged StatusDef combat profile")
	elif not is_jingang_source_candidate and not source_statuses.is_empty():
		_add_reason(reasons, "unmapped_world_status", character_id,
			"Rival encounter starts with statuses that need explicit RT mapping")
	if is_jingang_source_candidate and rt_source_turn_effects_mapping_preview.is_empty():
		_add_reason(reasons, "invalid_world_qi_regen", String(unit.get("id", "boss")),
			"The exact detached Jin’gang candidate requires a nonnegative integer EncounterSetup qi_regen value")
	if is_jingang_source_candidate and rt_stance_mapping_candidate.is_empty():
		_add_reason(reasons, "unmapped_world_stance", loadout_id,
			"The detached Jin’gang stance candidate requires the exact source kill loadout")
	var opponent_enabled_effect_kinds := _enabled_effect_kinds({}, skill_effect_preview,
		passive_reaction, skill_candidate_profile_preview)
	if not rt_source_status_mapping_preview.is_empty():
		var status_requirements: Dictionary = rt_source_status_mapping_preview.get("rt_requirements", {})
		for effect_kind_value: Variant in status_requirements.get("enabled_effect_kinds", []):
			var effect_kind := String(effect_kind_value)
			if not effect_kind.is_empty() and not opponent_enabled_effect_kinds.has(effect_kind):
				opponent_enabled_effect_kinds.append(effect_kind)
		opponent_enabled_effect_kinds.sort()
	var opponent_rt_requirements := {
		"hit_chance_policy": "legacy_skill_evasion_v1",
		"action_speed_policy": "source_ratio_v1",
		"action_speed_reference": ACTION_SPEED_REFERENCE,
		"enabled_effect_kinds": opponent_enabled_effect_kinds,
	}
	if not rt_source_status_mapping_preview.is_empty():
		var status_requirements: Dictionary = rt_source_status_mapping_preview.get("rt_requirements", {})
		opponent_rt_requirements["minimum_scenario_schema_version"] = int(
			status_requirements.get("minimum_scenario_schema_version", 0))
		opponent_rt_requirements["minimum_ruleset_schema_version"] = int(
			status_requirements.get("minimum_ruleset_schema_version", 0))
		opponent_rt_requirements["legacy_turn_ticks"] = int(
			status_requirements.get("legacy_turn_ticks", 0))
	if not rt_source_turn_effects_mapping_preview.is_empty():
		var source_turn_requirements: Dictionary = rt_source_turn_effects_mapping_preview.get(
			"rt_requirements", {})
		opponent_rt_requirements["minimum_scenario_schema_version"] = maxi(
			int(opponent_rt_requirements.get("minimum_scenario_schema_version", 0)),
			int(source_turn_requirements.get("minimum_scenario_schema_version", 0)))
		opponent_rt_requirements["minimum_ruleset_schema_version"] = maxi(
			int(opponent_rt_requirements.get("minimum_ruleset_schema_version", 0)),
			int(source_turn_requirements.get("minimum_ruleset_schema_version", 0)))
		opponent_rt_requirements["legacy_turn_ticks"] = int(
			source_turn_requirements.get("legacy_turn_ticks", 0))
	var preview := {
		"mapping_version": MAPPING_VERSION,
		"rt_content_hash": rt_content_hash,
		"source_encounter_id": source_setup.id,
		"source_topology_id": source_setup.topology_id,
		"source_unit_id": String(unit.get("id", "")),
		"world_identity": {
			"source_key": "encounter.units.%s.character" % String(unit.get("id", "rival")),
			"world_character_id": character_id,
			"display_name": String(character.get("display_name", character_id)),
			"rt_actor_id": WORLD_RIVAL_ACTOR_ID,
			"selected_loadout_id": loadout_id,
		},
		"world_loadout": loadout.to_dict(),
		"world_skill_defs": source_skill_defs,
		"rt_skill_effect_preview": skill_effect_preview,
		"rt_skill_accuracy_preview": skill_accuracy_preview,
		"rt_skill_candidate_profile_preview": skill_candidate_profile_preview,
		"skill_candidate_catalog_pin": _skill_candidate_catalog_pin(skill_candidate_profile_preview),
		"rt_deck_candidate_preview": rt_deck_candidate_preview,
		"rt_skill_target_preview": skill_target_preview,
		"world_passive_def": source_passive,
		"rt_passive_reaction": passive_reaction,
		"source_stats": stats.duplicate(true),
		"source_statuses": source_statuses.duplicate(true),
		"rt_source_status_mapping_preview": rt_source_status_mapping_preview.duplicate(true),
		"rt_source_turn_effects_mapping_preview": rt_source_turn_effects_mapping_preview.duplicate(true),
		"rt_stance_mapping_candidate": rt_stance_mapping_candidate.duplicate(true),
		"world_stat_mapping_policy": {"hp_max": "BattleAssembler._unit_state maps the source rival current hp to max(hp, 1); no separate rival hp_max source exists",
			"speed": "direct_source_value; scales RT action cycle with source_ratio_v1; does not preserve legacy initiative",
			"evasion": "direct_source_value; used by legacy_skill_evasion_v1"},
		"rt_ruleset_requirements": opponent_rt_requirements,
		"skill_effect_mapping_policy": {
			"legacy_turn_to_rt_ticks": LEGACY_TURN_TO_RT_TICKS,
			"status.stun": "owner_selected_starting_tuning_value",
			"status.chill": "owner_selected_action_window_delay",
		},
		"damage_mapping_policy": {
			"policy": DAMAGE_MAPPING_POLICY,
			"source_scale_divisor": DAMAGE_SCALE_DIVISOR,
			"variance": "discarded",
		},
		"skill_range_mapping_policy": _skill_range_mapping_policy(),
		"rt_actor_stat_preview": {
			"hp": int(stats["hp"]),
			"hp_max": maxi(int(stats["hp"]), 1),
			"qi": int(stats["inner"]),
			"qi_max": int(stats["inner"]),
			"attack": _map_damage_stat(int(stats["attack"])),
			"defense": _map_damage_stat(int(stats["defense"])),
			"evasion": int(stats.get("evasion", 0)),
			"speed": int(stats.get("speed", 0)),
		},
		"hit_chance_mapping_policy": _hit_chance_mapping_policy(),
	}
	if is_jingang_source_candidate:
		var actor_stats: Dictionary = preview["rt_actor_stat_preview"]
		actor_stats["poise"] = JINGANG_CANDIDATE_POISE
		actor_stats["poise_max"] = JINGANG_CANDIDATE_POISE
		preview["poise_mapping_candidate"] = {
			"policy": JINGANG_CANDIDATE_POISE_MAPPING_POLICY,
			"status": "owner_selected_candidate_tuning_value",
			"scope": "detached_b01_jingang_source_candidate_only",
			"source": "poise is absent from world character stats and EncounterSetup; this is not a world-derived value",
			"actor_id": String(unit.get("id", "")),
			"poise": JINGANG_CANDIDATE_POISE,
			"poise_max": JINGANG_CANDIDATE_POISE,
		}
		_remove_jingang_poise_blocker(reasons, character_id)
	result["preview"] = preview
	return result


static func _player_participant_pin(preview: Dictionary) -> Dictionary:
	return {
		"mapping_version": int(preview.get("mapping_version", 0)),
		"scenario_id": String(preview.get("scenario_id", "")),
		"rt_content_hash": String(preview.get("rt_content_hash", "")),
		"world_identity": preview.get("world_identity", {}).duplicate(true),
		"skill_selection_mapping_policy": preview.get("skill_selection_mapping_policy", {}).duplicate(true),
		"world_loadout": preview.get("world_loadout", {}).duplicate(true),
		"source_target_roles": preview.get("source_target_roles", []).duplicate(true),
		"world_skill_defs": preview.get("world_skill_defs", {}).duplicate(true),
		"rt_skill_effect_preview": preview.get("rt_skill_effect_preview", {}).duplicate(true),
		"rt_skill_accuracy_preview": preview.get("rt_skill_accuracy_preview", {}).duplicate(true),
		"rt_skill_candidate_profile_preview": preview.get("rt_skill_candidate_profile_preview", {}).duplicate(true),
		"skill_candidate_catalog_pin": preview.get("skill_candidate_catalog_pin", {}).duplicate(true),
		"rt_deck_candidate_preview": preview.get("rt_deck_candidate_preview", {}).duplicate(true),
		"rt_skill_target_preview": preview.get("rt_skill_target_preview", []).duplicate(true),
		"skill_range_mapping_policy": preview.get("skill_range_mapping_policy", {}).duplicate(true),
		"skill_effect_mapping_policy": preview.get("skill_effect_mapping_policy", {}).duplicate(true),
		"world_passive_def": preview.get("world_passive_def", {}).duplicate(true),
		"rt_actor_stat_preview": preview.get("rt_actor_stat_preview", {}).duplicate(true),
		"poise_mapping_candidate": preview.get("poise_mapping_candidate", {}).duplicate(true),
		"legacy_turn_effects_mapping_policy": preview.get("legacy_turn_effects_mapping_policy", {}).duplicate(true),
		"rt_legacy_turn_profile": preview.get("rt_legacy_turn_profile", {}).duplicate(true),
		"rt_passive_reaction": preview.get("rt_passive_reaction", {}).duplicate(true),
		"player_base_stats": preview.get("player_base_stats", {}).duplicate(true),
		"player_hp_max": int(preview.get("player_hp_max", 0)),
		"player_current_qi": int(preview.get("player_current_qi", 0)),
		"equipped_ids": preview.get("equipped_ids", {}).duplicate(true),
		"equipped_item_defs": preview.get("equipped_item_defs", {}).duplicate(true),
		"equipped_status_defs": preview.get("equipped_status_defs", {}).duplicate(true),
		"rt_hit_effect_preview": preview.get("rt_hit_effect_preview", {}).duplicate(true),
		"dormant_equipment_skill_grants": preview.get("dormant_equipment_skill_grants", []).duplicate(true),
		"effective_stats": preview.get("effective_stats", {}).duplicate(true),
		"effective_statuses": preview.get("effective_statuses", []).duplicate(true),
		"world_stat_mapping_policy": preview.get("world_stat_mapping_policy", {}).duplicate(true),
		"hit_chance_mapping_policy": preview.get("hit_chance_mapping_policy", {}).duplicate(true),
		"rt_ruleset_requirements": preview.get("rt_ruleset_requirements", {}).duplicate(true),
		"damage_mapping_policy": preview.get("damage_mapping_policy", {}).duplicate(true),
	}


static func _skill_selection_mapping_policy() -> Dictionary:
	return {
		"policy": WORLD_SKILL_SELECTION_POLICY,
		"selected_build_field": "player.loadout_id",
		"unlock_gate": "SkeletonGameState.is_build_unlocked",
		"unlock_evidence_field": "inventory.learned_skills",
		"unlock_evidence_role": "satisfies_BUILD_UNLOCK_SKILL_only",
		"source_skill_field": "LoadoutDef.slots[].skill_id",
		"slot_order": "preserved",
		"learned_skills_append_source_slots": false,
		"equipment_grant_skill_ids_append_source_slots": false,
		"equipment_grant_skill_policy": "legacy_ledger_only_v1",
		"status": "source_backed_selected_build_only",
	}


static func _opponent_participant_pin(preview: Dictionary) -> Dictionary:
	return {
		"mapping_version": int(preview.get("mapping_version", 0)),
		"rt_content_hash": String(preview.get("rt_content_hash", "")),
		"source_encounter_id": String(preview.get("source_encounter_id", "")),
		"source_topology_id": String(preview.get("source_topology_id", "")),
		"source_unit_id": String(preview.get("source_unit_id", "")),
		"world_identity": preview.get("world_identity", {}).duplicate(true),
		"world_loadout": preview.get("world_loadout", {}).duplicate(true),
		"source_target_roles": preview.get("source_target_roles", []).duplicate(true),
		"world_skill_defs": preview.get("world_skill_defs", {}).duplicate(true),
		"skill_range_mapping_policy": preview.get("skill_range_mapping_policy", {}).duplicate(true),
		"rt_skill_effect_preview": preview.get("rt_skill_effect_preview", {}).duplicate(true),
		"rt_skill_accuracy_preview": preview.get("rt_skill_accuracy_preview", {}).duplicate(true),
		"rt_skill_candidate_profile_preview": preview.get("rt_skill_candidate_profile_preview", {}).duplicate(true),
		"skill_candidate_catalog_pin": preview.get("skill_candidate_catalog_pin", {}).duplicate(true),
		"rt_deck_candidate_preview": preview.get("rt_deck_candidate_preview", {}).duplicate(true),
		"rt_skill_target_preview": preview.get("rt_skill_target_preview", []).duplicate(true),
		"world_passive_def": preview.get("world_passive_def", {}).duplicate(true),
		"rt_actor_stat_preview": preview.get("rt_actor_stat_preview", {}).duplicate(true),
		"poise_mapping_candidate": preview.get("poise_mapping_candidate", {}).duplicate(true),
		"legacy_turn_effects_mapping_policy": preview.get("legacy_turn_effects_mapping_policy", {}).duplicate(true),
		"rt_legacy_turn_profile": preview.get("rt_legacy_turn_profile", {}).duplicate(true),
		"source_stats": preview.get("source_stats", {}).duplicate(true),
		"rt_passive_reaction": preview.get("rt_passive_reaction", {}).duplicate(true),
		"source_statuses": preview.get("source_statuses", []).duplicate(true),
		"rt_source_status_mapping_preview": preview.get("rt_source_status_mapping_preview", {}).duplicate(true),
		"rt_source_turn_effects_mapping_preview": preview.get("rt_source_turn_effects_mapping_preview", {}).duplicate(true),
		"rt_stance_mapping_candidate": preview.get("rt_stance_mapping_candidate", {}).duplicate(true),
		"world_stat_mapping_policy": preview.get("world_stat_mapping_policy", {}).duplicate(true),
		"hit_chance_mapping_policy": preview.get("hit_chance_mapping_policy", {}).duplicate(true),
		"skill_effect_mapping_policy": preview.get("skill_effect_mapping_policy", {}).duplicate(true),
		"rt_ruleset_requirements": preview.get("rt_ruleset_requirements", {}).duplicate(true),
		"damage_mapping_policy": preview.get("damage_mapping_policy", {}).duplicate(true),
	}


static func _is_jingang_source_unit(unit: Dictionary, source_setup: EncounterSetup,
		character_id: String, loadout_id: String) -> bool:
	return source_setup.id == SOURCE_JINGANG_ENCOUNTER_ID \
		and source_setup.topology_id == SOURCE_JINGANG_TOPOLOGY_ID \
		and String(unit.get("id", "")) == "boss" \
		and String(unit.get("side", "")) == "enemy" \
		and character_id == "npc.qinghe.boss_jingang" \
		and loadout_id == "npc.qinghe.boss_jingang"


static func _jingang_legacy_turn_effect_candidate(unit: Dictionary,
		source_setup: EncounterSetup) -> Dictionary:
	var character_value: Variant = unit.get("character", null)
	if typeof(character_value) != TYPE_DICTIONARY:
		return {}
	var character: Dictionary = character_value
	if not _is_jingang_source_unit(unit, source_setup,
		String(character.get("id", "")), String(unit.get("loadout_id", ""))):
		return {}
	var qi_regen_value: Variant = unit.get("qi_regen", null)
	if typeof(qi_regen_value) != TYPE_INT or int(qi_regen_value) < 0:
		return {}
	var source_profile := {
		"source_encounter_id": source_setup.id,
		"source_topology_id": source_setup.topology_id,
		"source_unit_id": String(unit.get("id", "")),
		"source_qi_regen": int(qi_regen_value),
	}
	var source_profile_hash := StateHash.of(source_profile)
	if source_profile_hash.is_empty():
		return {}
	return {
		"policy": LEGACY_TURN_EFFECT_MAPPING_POLICY,
		"status": "candidate_only_pinned",
		"not_runtime_content": true,
		"source_profile_hash": source_profile_hash,
		"source_path": "EncounterSetup.units[].qi_regen",
		"source_unit_id": String(unit.get("id", "")),
		"source_qi_regen": int(qi_regen_value),
		"rt_actor_field": "RtScenarioDef.units[].qi_regen_per_legacy_turn",
		"rt_ruleset_field": "RtRulesetDef.legacy_turn_ticks",
		"qi_regen_per_legacy_turn": int(qi_regen_value),
		"legacy_turn_ticks": LEGACY_TURN_TO_RT_TICKS,
		"rt_requirements": {
			"minimum_scenario_schema_version": 9,
			"minimum_ruleset_schema_version": 8,
			"legacy_turn_ticks": LEGACY_TURN_TO_RT_TICKS,
		},
	}


static func _jingang_kill_stance_candidate(unit: Dictionary, source_setup: EncounterSetup,
		loadout: LoadoutDef) -> Dictionary:
	if loadout == null:
		return {}
	var character_value: Variant = unit.get("character", null)
	if typeof(character_value) != TYPE_DICTIONARY:
		return {}
	var character: Dictionary = character_value
	var loadout_id := String(unit.get("loadout_id", ""))
	if loadout.character_id != loadout_id \
			or not _is_jingang_source_unit(unit, source_setup,
				String(character.get("id", "")), loadout_id) \
			or loadout.stance != "kill":
		return {}
	var source_profile := {
		"source_encounter_id": source_setup.id,
		"source_topology_id": source_setup.topology_id,
		"source_unit_id": String(unit.get("id", "")),
		"source_loadout_id": loadout_id,
		"source_stance": loadout.stance,
	}
	var source_profile_hash := StateHash.of(source_profile)
	if source_profile_hash.is_empty():
		return {}
	return {
		"policy": JINGANG_STANCE_MAPPING_POLICY,
		"status": "candidate_only_pinned",
		"not_runtime_content": true,
		"source_profile_hash": source_profile_hash,
		"source_path": "LoadoutDef.stance + ActionExecutor.decide",
		"source_loadout_id": loadout_id,
		"source_stance": loadout.stance,
		"legacy_action_priority": KILL_STANCE_ACTION_PRIORITY.duplicate(),
		"rt_actor_field": "RtScenarioDef.units[].control_mode",
		"rt_candidate_control_mode": "npc",
		"rt_policy_version": RT_POLICY_VERSION,
		"rt_candidate_prepared_card_target_policy": "nearest_enemy",
		"rt_policy_action_selection": "six_tick_npc; prepared_card_target_policy_else_nearest_enemy; basic_attack_if_adjacent_else_approach; idle_without_target",
		"rt_stance_divergence_policy": RT_STANCE_DIVERGENCE_POLICY,
		"legacy_action_priority_scope": "source_provenance_only_for_new_rt_combat",
		"behavioral_equivalence": "not_claimed",
	}


static func _player_kill_stance_candidate(loadout: LoadoutDef) -> Dictionary:
	if loadout == null or loadout.character_id.is_empty() or loadout.stance != "kill":
		return {}
	var source_slots: Array[String] = []
	for slot_value: Variant in loadout.slots:
		if typeof(slot_value) != TYPE_DICTIONARY:
			return {}
		var skill_id := String((slot_value as Dictionary).get("skill_id", ""))
		if skill_id.is_empty():
			return {}
		source_slots.append(skill_id)
	var source_profile := {
		"source_path": "LoadoutDef.stance + ActionExecutor.decide",
		"source_loadout": loadout.to_dict(),
		"legacy_action_priority": KILL_STANCE_ACTION_PRIORITY,
	}
	var source_profile_hash := StateHash.of(source_profile)
	if source_profile_hash.is_empty():
		return {}
	return {
		"policy": PLAYER_KILL_STANCE_MAPPING_POLICY,
		"status": "candidate_only_pinned",
		"not_runtime_content": true,
		"source_profile_hash": source_profile_hash,
		"source_path": String(source_profile["source_path"]),
		"source_loadout_id": loadout.character_id,
		"source_stance": loadout.stance,
		"source_slot_skill_ids": source_slots,
		"legacy_action_priority": KILL_STANCE_ACTION_PRIORITY.duplicate(),
		"rt_player_control_modes": ["manual", "assist", "auto"],
		"rt_policy_version": RT_POLICY_VERSION,
		"rt_policy_action_selection": "manual_commands_or_rt_policy_v1_by_selected_mode; does_not_reproduce_legacy_ordered_slot_scan",
		"rt_stance_divergence_policy": RT_STANCE_DIVERGENCE_POLICY,
		"legacy_action_priority_scope": "source_provenance_only_for_new_rt_combat",
		"behavioral_equivalence": "not_claimed",
	}


static func _jingang_start_status_candidate(unit: Dictionary, source_setup: EncounterSetup,
		status_defs: Dictionary) -> Dictionary:
	var character_value: Variant = unit.get("character", null)
	if typeof(character_value) != TYPE_DICTIONARY:
		return {}
	var character: Dictionary = character_value
	if not _is_jingang_source_unit(unit, source_setup,
		String(character.get("id", "")), String(unit.get("loadout_id", ""))):
		return {}
	var statuses_value: Variant = character.get("statuses", null)
	if typeof(statuses_value) != TYPE_ARRAY or (statuses_value as Array).size() != 1:
		return {}
	var status_instance_value: Variant = (statuses_value as Array)[0]
	if typeof(status_instance_value) != TYPE_DICTIONARY:
		return {}
	var status_instance: Dictionary = status_instance_value
	var expected_instance := {"status_id": JINGANG_STATUS_ID, "stacks": 1,
		"duration": StatusEffect.DURATION_PERMANENT, "source": ""}
	if status_instance != expected_instance or not status_defs.has(JINGANG_STATUS_ID) \
			or not (status_defs[JINGANG_STATUS_ID] is StatusDef):
		return {}
	var status_def: StatusDef = status_defs[JINGANG_STATUS_ID]
	var source_status_def := status_def.to_dict()
	if source_status_def != _expected_jingang_status_def_snapshot():
		return {}
	var rt_actor_fields := {
		"source_status_ids": [JINGANG_STATUS_ID],
		"element_resists_bp": {"thunder": -10000},
		"flat_damage_reduction": 10,
		"control_toughness_profile": {
			"source_status_id": JINGANG_STATUS_ID,
			"threshold": 100,
			"gain_per_attempt": 40,
			"decay_per_legacy_turn": 15,
		},
	}
	var rt_requirements := {
		"minimum_scenario_schema_version": 9,
		"minimum_ruleset_schema_version": 8,
		"legacy_turn_ticks": LEGACY_TURN_TO_RT_TICKS,
		"enabled_effect_kinds": ["control_toughness", "elemental_damage",
			"flat_damage_reduction"],
	}
	var source_profile := {
		"source_encounter_id": source_setup.id,
		"source_topology_id": source_setup.topology_id,
		"source_unit_id": String(unit.get("id", "")),
		"source_status_instance": status_instance.duplicate(true),
		"source_status_def": source_status_def.duplicate(true),
	}
	var source_profile_hash := StateHash.of(source_profile)
	if source_profile_hash.is_empty():
		return {}
	return {
		"policy": JINGANG_STATUS_MAPPING_POLICY,
		"status": "candidate_only_pinned",
		"not_runtime_content": true,
		"source_profile_hash": source_profile_hash,
		"source_status_instance": status_instance.duplicate(true),
		"source_status_def": source_status_def.duplicate(true),
		"rt_actor_fields": rt_actor_fields,
		"rt_requirements": rt_requirements,
		"legacy_turn_policy": "control_toughness_decay_uses_30_rt_ticks_per_source_legacy_turn",
		"lifecycle_policy": "permanent_start_instance_only; generic_status_application_and_expiry_unmapped",
	}


static func _expected_jingang_status_def_snapshot() -> Dictionary:
	return {
		"schema_version": 1,
		"id": JINGANG_STATUS_ID,
		"display_name": "金刚不坏（罩门畏雷）",
		"tags": ["shield"],
		"action_gate": "none",
		"stat_mods": {},
		"low_hp_attack_ramp": 0,
		"crit_chance_mod_bp": 0,
		"crit_mult_mod_bp": 0,
		"armor_pen_flat": 0,
		"lifesteal_bp": 0,
		"qi_steal_bp": 0,
		"resists": {"thunder": -10000},
		"damage_taken_mod_bp": 0,
		"reflect_bp": 0,
		"immune": false,
		"flat_reduction": 10,
		"control_toughness": {"threshold": 100, "gain_per_attempt": 40,
			"decay_per_turn": 15},
		"dot": {"amount": 0, "damage_type": "physical"},
		"immobilize": false,
		"max_stacks": 1,
		"stack_rule": "refresh_duration",
		"stack_scaling": "none",
		"consume_tag": null,
	}


static func _remove_jingang_poise_blocker(reasons: Array, character_id: String) -> void:
	for reason_index in range(reasons.size() - 1, -1, -1):
		var reason: Dictionary = reasons[reason_index]
		if String(reason.get("code", "")) == "unmapped_world_poise" \
				and String(reason.get("source_id", "")) == character_id:
			reasons.remove_at(reason_index)


static func _pin_target_role_candidates(preview: Dictionary, actor_id: String,
		target_role_mapping: Dictionary) -> void:
	var actors: Dictionary = target_role_mapping.get("actors", {})
	var opposing_actor_id := WORLD_RIVAL_ACTOR_ID if actor_id == WORLD_PLAYER_ACTOR_ID \
		else WORLD_PLAYER_ACTOR_ID
	var opposing_actor: Dictionary = actors.get(opposing_actor_id, {})
	var opposing_roles: Array = opposing_actor.get("rt_target_roles", [])
	var target_previews: Array = preview.get("rt_skill_target_preview", [])
	var pinned_previews: Array[Dictionary] = []
	for target_value: Variant in target_previews:
		if typeof(target_value) != TYPE_DICTIONARY:
			continue
		var target_entry: Dictionary = (target_value as Dictionary).duplicate(true)
		var candidate: Dictionary = target_entry.get("candidate", {})
		if String(candidate.get("target_policy", "")) == PRIORITY_CONTROLLER_TARGET_POLICY:
			candidate["role_mapping_status"] = TARGET_ROLE_MAPPING_POLICY
			candidate["role_eligible_opponent_actor_ids"] = \
				[opposing_actor_id] if opposing_roles.has("controller") else []
			candidate["block_detail"] = \
				"Source encounter roles are pinned; target availability still depends on reviewed zone-to-cell reach and contact behavior"
			target_entry["candidate"] = candidate
		pinned_previews.append(target_entry)
	preview["rt_skill_target_preview"] = pinned_previews


static func _pin_single_opponent_target_candidates(preview: Dictionary) -> void:
	var target_previews: Array = preview.get("rt_skill_target_preview", [])
	var pinned_previews: Array[Dictionary] = []
	for target_value: Variant in target_previews:
		if typeof(target_value) != TYPE_DICTIONARY:
			continue
		var target_entry: Dictionary = (target_value as Dictionary).duplicate(true)
		var target_rule := String(target_entry.get("source_target_rule", ""))
		var candidate: Dictionary = target_entry.get("candidate", {})
		if target_rule in ["nearest_enemy", "lowest_hp_enemy", "priority_controller"] \
				and not candidate.is_empty():
			candidate["selection_mapping_status"] = SINGLE_OPPONENT_TARGET_MAPPING_POLICY
			candidate["source_rank_equivalence"] = "one_opponent_makes_rank_fields_non_decisive"
			candidate["block_detail"] = \
				"Target identity maps for this exact one-opponent duel; cell reach/contact and topology remain separate gates"
			target_entry["candidate"] = candidate
			target_entry["status"] = "source_target_mapped_exact_duel"
		elif target_rule == "all_adjacent_enemies" \
				and String(candidate.get("shape", "")) == "adjacent_all":
			candidate["selection_mapping_status"] = SINGLE_OPPONENT_ADJACENT_SET_POLICY
			candidate["source_set_bound"] = "zero_or_one_opponent_in_exact_duel"
			candidate["block_detail"] = \
				"The exact duel bounds this source set to zero or one rival; cell contact and topology remain separate gates"
			target_entry["candidate"] = candidate
			target_entry["status"] = "source_target_mapped_exact_duel"
		pinned_previews.append(target_entry)
	preview["rt_skill_target_preview"] = pinned_previews


static func _remove_single_opponent_target_blockers(reasons: Array,
		player_preview: Dictionary, opponent_preview: Dictionary) -> void:
	var mapped_rules_by_skill: Dictionary = {}
	for participant_preview: Dictionary in [player_preview, opponent_preview]:
		for target_value: Variant in participant_preview.get("rt_skill_target_preview", []):
			if typeof(target_value) != TYPE_DICTIONARY:
				continue
			var target_entry: Dictionary = target_value
			if String(target_entry.get("status", "")) == "source_target_mapped_exact_duel":
				var skill_id := String(target_entry.get("skill_id", ""))
				var target_rule := String(target_entry.get("source_target_rule", ""))
				var mapped_rules: Dictionary = mapped_rules_by_skill.get(skill_id, {})
				mapped_rules[target_rule] = true
				mapped_rules_by_skill[skill_id] = mapped_rules
	for reason_index in range(reasons.size() - 1, -1, -1):
		var reason: Dictionary = reasons[reason_index]
		var source_id := String(reason.get("source_id", ""))
		var target_rule := String(reason.get("target_rule", ""))
		var mapped_rules: Dictionary = mapped_rules_by_skill.get(source_id, {})
		if String(reason.get("code", "")) == "unmapped_world_target_rule" \
				and mapped_rules.has(target_rule):
			reasons.remove_at(reason_index)


## World records and EncounterSetup have no poise fields. This owner-selected
## pair-only profile supplies explicit candidate tuning inputs; it never writes
## canonical stats and cannot be reached until inspect_duel validates a 1v1.
static func _pin_exact_duel_poise_candidates(player_preview: Dictionary,
		opponent_preview: Dictionary) -> Dictionary:
	var player_value := _apply_exact_duel_poise_candidate(player_preview,
		WORLD_PLAYER_ACTOR_ID, DUEL_PLAYER_POISE)
	var rival_value := _apply_exact_duel_poise_candidate(opponent_preview,
		WORLD_RIVAL_ACTOR_ID, DUEL_RIVAL_POISE)
	return {
		"policy": DUEL_POISE_MAPPING_POLICY,
		"status": "owner_selected_candidate_tuning_value",
		"scope": "exact_one_player_one_rival_inspect_duel_only",
		"source": "poise is absent from world character stats and EncounterSetup; values are not world-derived",
		"actors": {
			WORLD_PLAYER_ACTOR_ID: player_value,
			WORLD_RIVAL_ACTOR_ID: rival_value,
		},
	}


static func _apply_exact_duel_poise_candidate(preview: Dictionary, actor_id: String,
		poise_value: int) -> Dictionary:
	var actor_stats: Dictionary = preview.get("rt_actor_stat_preview", {}).duplicate(true)
	actor_stats["poise"] = poise_value
	actor_stats["poise_max"] = poise_value
	preview["rt_actor_stat_preview"] = actor_stats
	var mapping := {
		"policy": DUEL_POISE_MAPPING_POLICY,
		"status": "owner_selected_candidate_tuning_value",
		"scope": "exact_one_player_one_rival_inspect_duel_only",
		"source": "not present in world character stats or EncounterSetup",
		"actor_id": actor_id,
		"poise": poise_value,
		"poise_max": poise_value,
	}
	preview["poise_mapping_candidate"] = mapping
	return mapping.duplicate(true)


static func _remove_exact_duel_poise_blockers(reasons: Array) -> void:
	var exact_duel_actor_sources := ["player", "npc.qinghe.rival"]
	for reason_index in range(reasons.size() - 1, -1, -1):
		var reason: Dictionary = reasons[reason_index]
		if String(reason.get("code", "")) == "unmapped_world_poise" \
				and exact_duel_actor_sources.has(String(reason.get("source_id", ""))):
			reasons.remove_at(reason_index)


## Source EncounterSetup qi_regen is per legacy turn. This exact-duel pin carries
## the chosen 30-tick interpretation into candidate actor profiles and hashes;
## it does not create a world battle entry route.
static func _pin_exact_duel_legacy_turn_effects(player_preview: Dictionary,
		opponent_preview: Dictionary, player_unit: Dictionary, rival_unit: Dictionary) -> Dictionary:
	var player_regen: Variant = player_unit.get("qi_regen", null)
	var rival_regen: Variant = rival_unit.get("qi_regen", null)
	if typeof(player_regen) != TYPE_INT or int(player_regen) < 0 \
			or typeof(rival_regen) != TYPE_INT or int(rival_regen) < 0:
		return {}
	var policy := {
		"policy": LEGACY_TURN_EFFECT_MAPPING_POLICY,
		"status": "candidate_only_pinned",
		"scope": "exact_one_player_one_rival_inspect_duel_only",
		"source_path": "EncounterSetup.units[].qi_regen",
		"rt_actor_field": "RtScenarioDef.units[].qi_regen_per_legacy_turn",
		"rt_ruleset_field": "RtRulesetDef.legacy_turn_ticks",
		"legacy_turn_ticks": LEGACY_TURN_TO_RT_TICKS,
	}
	player_preview["legacy_turn_effects_mapping_policy"] = policy.duplicate(true)
	player_preview["rt_legacy_turn_profile"] = {
		"source_unit_id": String(player_unit.get("id", "")),
		"source_qi_regen": int(player_regen),
		"qi_regen_per_legacy_turn": int(player_regen),
		"legacy_turn_ticks": LEGACY_TURN_TO_RT_TICKS,
		"status": "candidate_only_pinned",
	}
	opponent_preview["legacy_turn_effects_mapping_policy"] = policy.duplicate(true)
	opponent_preview["rt_legacy_turn_profile"] = {
		"source_unit_id": String(rival_unit.get("id", "")),
		"source_qi_regen": int(rival_regen),
		"qi_regen_per_legacy_turn": int(rival_regen),
		"legacy_turn_ticks": LEGACY_TURN_TO_RT_TICKS,
		"status": "candidate_only_pinned",
	}
	policy["actors"] = {
		WORLD_PLAYER_ACTOR_ID: player_preview["rt_legacy_turn_profile"].duplicate(true),
		WORLD_RIVAL_ACTOR_ID: opponent_preview["rt_legacy_turn_profile"].duplicate(true),
	}
	return policy


static func _pin_priority_controller_reason_details(reasons: Array,
		player_preview: Dictionary, opponent_preview: Dictionary) -> void:
	var details_by_skill: Dictionary = {}
	for participant_preview: Dictionary in [player_preview, opponent_preview]:
		for target_value: Variant in participant_preview.get("rt_skill_target_preview", []):
			if typeof(target_value) != TYPE_DICTIONARY:
				continue
			var target_entry: Dictionary = target_value
			if String(target_entry.get("source_target_rule", "")) != "priority_controller":
				continue
			var candidate: Dictionary = target_entry.get("candidate", {})
			details_by_skill[String(target_entry.get("skill_id", ""))] = \
				String(candidate.get("block_detail", ""))
	for reason_value: Variant in reasons:
		if typeof(reason_value) != TYPE_DICTIONARY:
			continue
		var reason: Dictionary = reason_value
		var skill_id := String(reason.get("source_id", ""))
		if String(reason.get("code", "")) == "unmapped_world_target_rule" \
				and String(reason.get("target_rule", "")) == "priority_controller" \
				and details_by_skill.has(skill_id):
			reason["detail"] = details_by_skill[skill_id]


static func _valid_player_stats(stats: Dictionary, hp_max: int) -> bool:
	if stats.size() != Stats.STAT_KEYS.size():
		return false
	for key in Stats.STAT_KEYS:
		if not stats.has(key) or typeof(stats[key]) != TYPE_INT or int(stats[key]) < 0:
			return false
	return int(stats["hp"]) >= 1 and int(stats["hp"]) <= hp_max


static func _map_damage_stat(value: int) -> int:
	return floori(float(value) / float(DAMAGE_SCALE_DIVISOR))


static func _map_equipment_hit_effect(status: StatusDef) -> Dictionary:
	# This mapper supports only the real Beiming source profile. Fail closed if its
	# definition grows another combat mechanic that the RT actor profile cannot carry.
	if status.id != "status.beiming" or status.qi_steal_bp < 1 or status.qi_steal_bp > 10000:
		return {}
	if status.action_gate != "none" or not status.stat_mods.is_empty() \
			or status.low_hp_attack_ramp != 0 or status.crit_chance_mod_bp != 0 \
			or status.crit_mult_mod_bp != 0 or status.armor_pen_flat != 0 \
			or status.lifesteal_bp != 0 or not status.resists.is_empty() \
			or status.damage_taken_mod_bp != 0 or status.reflect_bp != 0 \
			or status.immune or status.flat_reduction != 0 \
			or status.control_toughness != {"threshold": 0, "gain_per_attempt": 0, "decay_per_turn": 0} \
			or status.dot != {"amount": 0, "damage_type": "physical"} \
			or status.immobilize or status.max_stacks != 1 \
			or status.stack_rule != "refresh_duration" or status.stack_scaling != "none" \
			or status.consume_tag != null:
		return {}
	return {"source_status_id": status.id, "qi_steal_bp": status.qi_steal_bp}


static func _is_sha256(value: String) -> bool:
	if value.length() != 64:
		return false
	for i in value.length():
		if not "0123456789abcdef".contains(value[i]):
			return false
	return true


static func _world_effect_block_detail(effect: Dictionary) -> String:
	var kind := String(effect.get("type", ""))
	if kind == "apply_status":
		var status_id := String(effect.get("status", ""))
		var chance_bp := int(effect.get("chance", 10000))
		var duration := int(effect.get("duration", 0))
		if status_id == "status.stun":
			return "stun did not match the exact supported source profile (chance %d/10000, duration %d legacy turns)" % [chance_bp, duration]
		if status_id == "status.chill":
			return "chill did not match the selected action-window delay profile (chance %d/10000, duration %d legacy turns)" % [chance_bp, duration]
	return "No reviewed RT effect mapping exists for world effect '%s'" % kind


static func _is_skill_candidate_catalog(catalog: Dictionary) -> bool:
	if int(catalog.get("schema_version", 0)) != 1 \
			or String(catalog.get("status", "")) != "experiment_candidate_only" \
			or not bool(catalog.get("not_runtime_content", false)):
		return false
	var profiles: Variant = catalog.get("profiles", null)
	return typeof(profiles) == TYPE_ARRAY and not (profiles as Array).is_empty()


static func _skill_candidate_preview(skill: SkillDef, status_defs: Dictionary,
		catalog: Dictionary) -> Dictionary:
	if not _is_skill_candidate_catalog(catalog):
		return {}
	var matching_profiles: Array[Dictionary] = []
	for profile_value: Variant in catalog.get("profiles", []):
		if typeof(profile_value) == TYPE_DICTIONARY \
				and String((profile_value as Dictionary).get("source_skill_id", "")) == skill.id:
			matching_profiles.append(profile_value as Dictionary)
	if matching_profiles.size() != 1:
		return {}
	var profile: Dictionary = matching_profiles[0]
	var source_snapshot: Variant = profile.get("source_snapshot", null)
	if typeof(source_snapshot) != TYPE_DICTIONARY \
			or _normalize_candidate_json_numbers(source_snapshot) != _candidate_source_snapshot(skill):
		return {}
	var candidate_value: Variant = profile.get("candidate_skill", null)
	var blockers_value: Variant = profile.get("runtime_blockers", null)
	if typeof(candidate_value) != TYPE_DICTIONARY or typeof(blockers_value) != TYPE_ARRAY \
			or (blockers_value as Array).is_empty():
		return {}
	var candidate: Dictionary = candidate_value
	var candidate_id := "rt.skill.world_candidate_%s" % skill.id.get_slice(".", skill.id.get_slice_count(".") - 1)
	var source: Dictionary = skill.to_dict()
	var expected_action_kind := "attack" if String(source.get("action_type", "")) in ["attack", "control"] \
		else String(source.get("action_type", ""))
	var candidate_schema_version := int(_normalize_candidate_json_numbers(candidate.get("schema_version", null)))
	var source_element := String(source.get("element", "neutral"))
	var candidate_element := String(candidate.get("damage_element", "neutral"))
	if not [3, 4].has(candidate_schema_version) \
			or candidate_element != source_element \
			or (source_element != "neutral" and candidate_schema_version < 4) \
			or String(candidate.get("id", "")) != candidate_id \
			or String(candidate.get("display_name", "")) != skill.display_name + "（试招）" \
			or String(candidate.get("action_kind", "")) != expected_action_kind \
			or _normalize_candidate_json_numbers(candidate.get("qi_cost", null)) != int(source.get("qi_cost", -2)) \
			or _normalize_candidate_json_numbers(candidate.get("cooldown_action_windows", 0)) != int(source.get("cooldown", -1)) \
			or _normalize_candidate_json_numbers(candidate.get("damage", null)) != floori(float(source.get("power", -1)) / 5.0) \
			or String(candidate.get("damage_channel", "physical")) != String(source.get("damage_type", "")) \
			or _normalize_candidate_json_numbers(candidate.get("accuracy_mod_bp", 0)) != int(source.get("accuracy_mod", -1)) \
			or _normalize_candidate_json_numbers(candidate.get("range_cells", null)) != int(source.get("range", -2)):
		return {}
	var mapped_effects: Array[Dictionary] = []
	for effect_value: Variant in skill.effects:
		if typeof(effect_value) != TYPE_DICTIONARY:
			return {}
		var effect: Dictionary = effect_value
		if String(effect.get("type", "")) == "damage":
			continue
		var mapped_effect := _map_world_skill_effect(effect, status_defs)
		if mapped_effect.is_empty():
			return {}
		mapped_effects.append(mapped_effect)
	if typeof(candidate.get("effects", null)) != TYPE_ARRAY \
			or _normalize_candidate_json_numbers(candidate["effects"]) != mapped_effects:
		return {}
	var profile_hash := StateHash.of(profile)
	if profile_hash.is_empty():
		return {}
	return {
		"candidate_skill": candidate.duplicate(true),
		"source_profile_hash": profile_hash,
		"status": "experiment_candidate_only",
		"runtime_blockers": (blockers_value as Array).duplicate(true),
		"block_detail": "Source-matched candidate profile is pinned for detached review; it remains outside RtContentLoader. Runtime blockers: %s" % str(blockers_value),
	}


static func _candidate_source_snapshot(skill: SkillDef) -> Dictionary:
	var source: Dictionary = skill.to_dict()
	var snapshot := {
		"action_type": String(source.get("action_type", "")),
		"cooldown_rounds": int(source.get("cooldown", 0)),
		"qi_cost": int(source.get("qi_cost", 0)),
		"range_zone_hops": int(source.get("range", 0)),
		"aoe": source.get("aoe", null),
		"power": int(source.get("power", 0)),
		"damage_type": String(source.get("damage_type", "")),
		"accuracy_mod_bp": int(source.get("accuracy_mod", 0)),
		"effects": source.get("effects", []).duplicate(true),
	}
	var element := String(source.get("element", "neutral"))
	if element != "neutral":
		snapshot["element"] = element
	return snapshot


static func _skill_candidate_catalog_pin(profile_previews: Dictionary) -> Dictionary:
	if profile_previews.is_empty():
		return {}
	var profile_hashes: Dictionary = {}
	for skill_id_value: Variant in profile_previews.keys():
		var skill_id := String(skill_id_value)
		var profile: Dictionary = profile_previews[skill_id]
		profile_hashes[skill_id] = String(profile.get("source_profile_hash", ""))
	return {
		"catalog_id": SKILL_CANDIDATE_CATALOG_ID,
		"schema_version": 1,
		"status": "experiment_candidate_only",
		"not_runtime_content": true,
		"selected_profile_hashes": profile_hashes,
	}


static func _is_deck_candidate_catalog(catalog: Dictionary) -> bool:
	if int(catalog.get("schema_version", 0)) != 1 \
			or String(catalog.get("status", "")) != "experiment_candidate_only" \
			or not bool(catalog.get("not_runtime_content", false)) \
			or String(catalog.get("ruleset_id", "")).is_empty():
		return false
	var policy: Variant = catalog.get("deck_size_policy", null)
	var builds: Variant = catalog.get("builds", null)
	var opponents: Variant = catalog.get("opponents", null)
	return typeof(policy) == TYPE_DICTIONARY and typeof(builds) == TYPE_ARRAY \
		and typeof(opponents) == TYPE_ARRAY


static func _deck_candidate_preview(loadout_id: String, loadout: LoadoutDef,
		profile_previews: Dictionary, catalog: Dictionary, source_section: String,
		passive_reaction: Dictionary = {}) -> Dictionary:
	var normalized_catalog_value: Variant = _normalize_candidate_json_numbers(catalog)
	if typeof(normalized_catalog_value) != TYPE_DICTIONARY:
		return {}
	var normalized_catalog: Dictionary = normalized_catalog_value
	if not _is_deck_candidate_catalog(normalized_catalog):
		return {}
	var rows_value: Variant = normalized_catalog.get(source_section, null)
	if typeof(rows_value) != TYPE_ARRAY:
		return {}
	var matching_rows: Array[Dictionary] = []
	for row_value: Variant in rows_value:
		if typeof(row_value) == TYPE_DICTIONARY \
				and String((row_value as Dictionary).get("loadout_id", "")) == loadout_id:
			matching_rows.append(row_value as Dictionary)
	if matching_rows.size() != 1:
		return {}
	var candidate_entry: Dictionary = matching_rows[0]
	var policy: Dictionary = normalized_catalog.get("deck_size_policy", {})
	var copies_per_source_skill: Variant = policy.get("instances_per_source_skill", null)
	if typeof(copies_per_source_skill) != TYPE_INT or int(copies_per_source_skill) < 1:
		return {}
	var source_skill_ids: Array[String] = []
	var source_candidate_skill_ids: Array[String] = []
	var source_target_rules: Array[String] = []
	var source_slot_conditions: Array = []
	var expected_counts: Dictionary = {}
	for slot_value: Variant in loadout.slots:
		if typeof(slot_value) != TYPE_DICTIONARY:
			return {}
		var source_slot: Dictionary = slot_value
		var source_skill_id := String(source_slot.get("skill_id", ""))
		if source_skill_id.is_empty() or not profile_previews.has(source_skill_id):
			return {}
		var profile: Dictionary = profile_previews[source_skill_id]
		var candidate_skill: Dictionary = profile.get("candidate_skill", {})
		var candidate_skill_id := String(candidate_skill.get("id", ""))
		if candidate_skill_id.is_empty():
			return {}
		source_skill_ids.append(source_skill_id)
		source_candidate_skill_ids.append(candidate_skill_id)
		source_target_rules.append(String(source_slot.get("target_rule", "")))
		source_slot_conditions.append(source_slot.get("conditions", []))
		if not expected_counts.has(candidate_skill_id):
			expected_counts[candidate_skill_id] = int(copies_per_source_skill)
	var candidate_source_slots: Variant = candidate_entry.get("source_slot_skill_ids", null)
	if typeof(candidate_source_slots) != TYPE_ARRAY \
			or (candidate_source_slots as Array).size() != source_skill_ids.size():
		return {}
	for slot_index in source_skill_ids.size():
		if String(candidate_source_slots[slot_index]) != source_skill_ids[slot_index]:
			return {}
	var candidate_target_rules: Variant = candidate_entry.get("source_target_rules", null)
	var candidate_slot_conditions: Variant = candidate_entry.get("source_slot_conditions", null)
	if typeof(candidate_target_rules) != TYPE_ARRAY \
			or typeof(candidate_slot_conditions) != TYPE_ARRAY \
			or (candidate_target_rules as Array).size() != source_skill_ids.size() \
			or (candidate_slot_conditions as Array).size() != source_skill_ids.size() \
			or String(candidate_entry.get("source_passive_id", "")) != loadout.passive_id \
			or String(candidate_entry.get("source_stance", "")) != loadout.stance:
		return {}
	for slot_index in source_skill_ids.size():
		if String(candidate_target_rules[slot_index]) != source_target_rules[slot_index] \
				or candidate_slot_conditions[slot_index] != source_slot_conditions[slot_index]:
			return {}
	var source_card_policies_by_skill: Dictionary = {}
	for slot_index in source_skill_ids.size():
		var source_policy: Variant = _candidate_card_policy_for_source_target_rule(
			source_target_rules[slot_index])
		if source_policy == null:
			return {}
		var candidate_skill_id := source_candidate_skill_ids[slot_index]
		var policies: Array = source_card_policies_by_skill.get(candidate_skill_id, [])
		policies.append(String(source_policy))
		source_card_policies_by_skill[candidate_skill_id] = policies
	if candidate_entry.has("candidate_passive_reaction") \
			and candidate_entry["candidate_passive_reaction"] != passive_reaction:
		return {}
	var candidate_deck: Variant = candidate_entry.get("candidate_deck", null)
	if typeof(candidate_deck) != TYPE_DICTIONARY:
		return {}
	var deck: Dictionary = candidate_deck
	var cards_value: Variant = deck.get("cards", null)
	var deck_schema_version := int(deck.get("schema_version", 0))
	if not [2, 3].has(deck_schema_version) \
			or String(deck.get("id", "")).is_empty() \
			or String(deck.get("ruleset_id", "")).is_empty() \
			or source_candidate_skill_ids.is_empty() \
			or typeof(cards_value) != TYPE_ARRAY \
			or (cards_value as Array).size() != expected_counts.size() * int(copies_per_source_skill):
		return {}
	var instance_ids: Dictionary = {}
	var cards_by_instance: Dictionary = {}
	var actual_counts: Dictionary = {}
	var actual_card_policies_by_skill: Dictionary = {}
	for card_value: Variant in cards_value:
		if typeof(card_value) != TYPE_DICTIONARY:
			return {}
		var card: Dictionary = card_value
		var instance_id := String(card.get("instance_id", ""))
		var candidate_skill_id := String(card.get("skill_id", ""))
		if instance_id.is_empty() or instance_ids.has(instance_id) \
				or not expected_counts.has(candidate_skill_id):
			return {}
		instance_ids[instance_id] = true
		cards_by_instance[instance_id] = card
		actual_counts[candidate_skill_id] = int(actual_counts.get(candidate_skill_id, 0)) + 1
		var policies: Dictionary = actual_card_policies_by_skill.get(candidate_skill_id, {})
		var target_policy := String(card.get("target_policy", ""))
		if card.has("target_policy") != (not target_policy.is_empty()):
			return {}
		policies[target_policy] = int(policies.get(target_policy, 0)) + 1
		actual_card_policies_by_skill[candidate_skill_id] = policies
	if actual_counts != expected_counts:
		return {}
	var expected_card_policies_by_skill: Dictionary = {}
	for candidate_skill_id_value: Variant in expected_counts:
		var candidate_skill_id := String(candidate_skill_id_value)
		var source_policies: Array = source_card_policies_by_skill.get(candidate_skill_id, [])
		var copy_count := int(copies_per_source_skill)
		if source_policies.is_empty() or source_policies.size() > copy_count:
			return {}
		var expected_policies: Array = []
		if source_policies.size() == 1:
			for _copy_index in copy_count:
				expected_policies.append(source_policies[0])
		elif source_policies.size() == copy_count:
			expected_policies = source_policies.duplicate()
		else:
			return {}
		var policy_counts: Dictionary = {}
		for policy_value: Variant in expected_policies:
			var policy_name := String(policy_value)
			policy_counts[policy_name] = int(policy_counts.get(policy_name, 0)) + 1
		expected_card_policies_by_skill[candidate_skill_id] = policy_counts
	if actual_card_policies_by_skill != expected_card_policies_by_skill:
		return {}
	if String((cards_value as Array)[0].get("skill_id", "")) != source_candidate_skill_ids[0]:
		return {}
	var has_source_conditions := false
	for conditions_value: Variant in source_slot_conditions:
		if typeof(conditions_value) != TYPE_ARRAY:
			return {}
		if not (conditions_value as Array).is_empty():
			has_source_conditions = true
	if has_source_conditions:
		if deck_schema_version != 3:
			return {}
		var slot_instances_value: Variant = candidate_entry.get("source_slot_card_instances", null)
		if typeof(slot_instances_value) != TYPE_ARRAY \
				or (slot_instances_value as Array).size() != source_skill_ids.size():
			return {}
		var bound_instances: Dictionary = {}
		for slot_index in source_skill_ids.size():
			var instance_id := String(slot_instances_value[slot_index])
			if not cards_by_instance.has(instance_id) or bound_instances.has(instance_id):
				return {}
			var card: Dictionary = cards_by_instance[instance_id]
			if String(card.get("skill_id", "")) != source_candidate_skill_ids[slot_index]:
				return {}
			var mapped_conditions := _map_world_conditions(source_slot_conditions[slot_index])
			if not source_slot_conditions[slot_index].is_empty() and mapped_conditions.is_empty():
				return {}
			if card.get("conditions", []) != mapped_conditions:
				return {}
			bound_instances[instance_id] = true
		for instance_id_value in cards_by_instance:
			var instance_id := String(instance_id_value)
			var card: Dictionary = cards_by_instance[instance_id]
			if not bound_instances.has(instance_id) \
					and not (card.get("conditions", []) as Array).is_empty():
				return {}
	elif deck_schema_version == 3:
		for card_value: Variant in cards_value:
			if not (card_value as Dictionary).get("conditions", []).is_empty():
				return {}
	var pin_payload := {
		"catalog_id": DECK_CANDIDATE_CATALOG_ID,
		"schema_version": int(normalized_catalog["schema_version"]),
		"catalog_ruleset_id": String(normalized_catalog["ruleset_id"]),
		"status": String(normalized_catalog["status"]),
		"not_runtime_content": true,
		"source_section": source_section,
		"deck_size_policy": policy.duplicate(true),
		"candidate_entry": candidate_entry.duplicate(true),
	}
	var candidate_entry_hash := StateHash.of(pin_payload)
	var candidate_deck_hash := StateHash.of(deck)
	if candidate_entry_hash.is_empty() or candidate_deck_hash.is_empty():
		return {}
	return {
		"catalog_id": DECK_CANDIDATE_CATALOG_ID,
		"schema_version": int(normalized_catalog["schema_version"]),
		"catalog_ruleset_id": String(normalized_catalog["ruleset_id"]),
		"status": "experiment_candidate_only",
		"not_runtime_content": true,
		"source_loadout_id": loadout_id,
		"source_slot_skill_ids": source_skill_ids,
		"candidate_deck_id": String(deck["id"]),
		"candidate_deck": deck.duplicate(true),
		"candidate_deck_hash": candidate_deck_hash,
		"candidate_entry_hash": candidate_entry_hash,
		"block_detail": "Exact source slots and card instances are pinned for detached review; the candidate deck remains outside RtContentLoader.",
	}


static func _candidate_card_policy_for_source_target_rule(target_rule: String) -> Variant:
	match target_rule:
		"all_adjacent_enemies":
			return ""
		"nearest_enemy", "lowest_hp_enemy", "priority_controller":
			return target_rule
		_:
			return null


static func _normalize_candidate_json_numbers(value: Variant) -> Variant:
	if typeof(value) == TYPE_FLOAT:
		var rounded := roundf(float(value))
		return int(rounded) if is_equal_approx(float(value), rounded) else value
	if typeof(value) == TYPE_ARRAY:
		var normalized_array: Array = []
		for entry: Variant in value:
			normalized_array.append(_normalize_candidate_json_numbers(entry))
		return normalized_array
	if typeof(value) == TYPE_DICTIONARY:
		var normalized_dictionary: Dictionary = {}
		for key: Variant in value.keys():
			normalized_dictionary[key] = _normalize_candidate_json_numbers(value[key])
		return normalized_dictionary
	return value


static func _map_world_target_candidate(skill: SkillDef, target_rule: String) -> Dictionary:
	# Legacy execution consumes the slot target_rule and SkillDef.range; SkillDef.aoe
	# is parsed/serialized metadata with no BattleSim consumer. Derive the candidate
	# target set from the consumed selector, while keeping RT cell contact experimental.
	if target_rule == "all_adjacent_enemies" and skill.attack_range == 1 \
			and skill.action_type in ["attack", "control"]:
		return {
			"shape": "adjacent_all",
			"range_cells": 1,
			"target_policy": ADJACENT_ALL_TARGET_POLICY,
			"status": "experiment_candidate_only",
		}
	if target_rule in ["nearest_enemy", "lowest_hp_enemy", "priority_controller"] \
			and skill.action_type in ["attack", "control"] and skill.attack_range > 0:
		var target_policy := NEAREST_ENEMY_TARGET_POLICY
		var source_rank: Array[String] = ["zone_hops", "same_zone_chebyshev", "actor_id"]
		var candidate_rank: Array[String] = ["manhattan_cells", "actor_id"]
		if target_rule == "lowest_hp_enemy":
			target_policy = LOWEST_HP_ENEMY_TARGET_POLICY
			source_rank = ["hp_current", "zone_hops", "same_zone_chebyshev", "actor_id"]
			candidate_rank = ["hp_current", "manhattan_cells", "actor_id"]
		elif target_rule == "priority_controller":
			target_policy = PRIORITY_CONTROLLER_TARGET_POLICY
			source_rank = ["zone_hops", "same_zone_chebyshev", "actor_id"]
			candidate_rank = ["manhattan_cells", "actor_id"]
		var candidate := {
			"shape": "single_adjacent",
			"range_cells": skill.attack_range,
			"range_unit": "RT_board_cells",
			"target_policy": target_policy,
			"selection_binding": "per_card_target_policy",
			"source_rank": source_rank,
			"candidate_rank": candidate_rank,
			"topology_equivalence": "unproven",
			"block_detail": "%s has an executable per-card RT selector, but legacy zone-hop/Chebyshev ranking differs from board-cell ranking" % target_rule,
			"status": "experiment_candidate_only",
		}
		if target_rule == "priority_controller":
			candidate["target_roles_required"] = ["controller"]
			candidate["role_mapping_status"] = "scenario_roles_supported; source encounter annotation still required"
			candidate["block_detail"] = "priority_controller has an executable per-card RT selector and scenario role field; source encounter role annotation and zone-hop topology still need mapping"
		return candidate
	return {}


static func _world_target_source_profile(skill: SkillDef, target_rule: String) -> Dictionary:
	var profile := {
		"target_kind": "enemy" if target_rule in ["nearest_enemy", "lowest_hp_enemy",
			"priority_controller", "all_adjacent_enemies"] else "",
		"reach": skill.attack_range,
		"reach_unit": "legacy_zone_hops",
		"range_zero_behavior": "no_non_self_candidates",
		"alive_only": true,
		"source_rank": [],
		"source_role_filter": "",
	}
	match target_rule:
		"nearest_enemy":
			profile["selection"] = "select_one_by_source_rank"
			profile["source_rank"] = ["zone_hops", "same_zone_chebyshev", "actor_id"]
		"lowest_hp_enemy":
			profile["selection"] = "select_one_by_source_rank"
			profile["source_rank"] = ["hp_current", "zone_hops", "same_zone_chebyshev", "actor_id"]
		"priority_controller":
			profile["selection"] = "role_filter_then_select_one_by_source_rank"
			profile["source_role_filter"] = "controller"
			profile["source_rank"] = ["zone_hops", "same_zone_chebyshev", "actor_id"]
		"all_adjacent_enemies":
			profile["max_zone_hops"] = 1
			profile["selection"] = "all_ranked_candidates"
			profile["source_rank"] = ["zone_hops", "same_zone_chebyshev", "actor_id"]
		"_":
			profile["selection"] = "unsupported_source_rule"
	return profile


static func _world_target_block_detail(target_rule: String) -> String:
	match target_rule:
		"priority_controller":
			return "source filters living reachable opponents by role=controller; RT supports per-card policy and scenario target_roles, but source encounter annotation and zone-hop topology remain unverified"
		"lowest_hp_enemy":
			return "source ranks current HP then zone hops, same-zone Chebyshev distance and actor ID; RT has a per-card lowest-HP selector, but zone-hop topology differs"
		"nearest_enemy":
			return "RT has a per-card nearest selector, but legacy zone-hop/Chebyshev ranking differs from board-cell ranking"
		_:
			return target_rule if not target_rule.is_empty() else "no selected or default target rule"


static func _map_world_skill_effect(effect: Dictionary, status_defs: Dictionary) -> Dictionary:
	if String(effect.get("type", "")) != "apply_status":
		return {}
	var status_id := String(effect.get("status", ""))
	if not status_defs.has(status_id) or not (status_defs[status_id] is StatusDef):
		return {}
	var status: StatusDef = status_defs[status_id]
	var stacks: Variant = effect.get("stacks", null)
	var duration: Variant = effect.get("duration", null)
	var chance: Variant = effect.get("chance", 10000)
	if typeof(stacks) != TYPE_INT or int(stacks) != 1 \
			or typeof(duration) != TYPE_INT or int(duration) < 1 \
			or typeof(chance) != TYPE_INT or int(chance) < 0 or int(chance) > 10000:
		return {}
	var duration_ticks: int = int(duration) * LEGACY_TURN_TO_RT_TICKS
	if duration_ticks > 60:
		return {}
	if status_id == "status.stun" and _status_has_no_unmapped_combat_effects(status) \
			and status.action_gate == "skip" and status.stat_mods.is_empty() \
			and status.max_stacks == 1 and status.stack_rule == "refresh_duration" \
			and status.stack_scaling == "none":
		return {"kind": "stun", "duration_ticks": duration_ticks, "chance_bp": int(chance)}
	if status_id == "status.chill" and _status_has_no_unmapped_combat_effects(status) \
			and status.action_gate == "none" and status.stat_mods == {"speed": -2} \
			and status.max_stacks == 3 and status.stack_rule == "refresh_duration" \
			and status.stack_scaling == "linear":
		return {"kind": "action_delay", "duration_ticks": duration_ticks, "chance_bp": int(chance)}
	return {}


static func _status_has_no_unmapped_combat_effects(status: StatusDef) -> bool:
	return status.low_hp_attack_ramp == 0 and status.crit_chance_mod_bp == 0 \
		and status.crit_mult_mod_bp == 0 and status.armor_pen_flat == 0 \
		and status.lifesteal_bp == 0 and status.qi_steal_bp == 0 \
		and status.resists.is_empty() and status.damage_taken_mod_bp == 0 \
		and status.reflect_bp == 0 and not status.immune and status.flat_reduction == 0 \
		and status.control_toughness == {"threshold": 0, "gain_per_attempt": 0, "decay_per_turn": 0} \
		and status.dot == {"amount": 0, "damage_type": "physical"} \
		and not status.immobilize and status.consume_tag == null


static func _hit_chance_mapping_policy() -> Dictionary:
	return {"id": "legacy_skill_evasion_v1", "base_hit_bp": 8500,
		"evasion_to_bp": 100, "floor_bp": 500, "ceiling_bp": 9900,
		"roll": "actor-local deterministic integer in [1,10000]",
		"rng_compatibility": "separate versioned hit-chance stream; deck and effect streams unchanged"}


static func _skill_range_mapping_policy() -> Dictionary:
	return {"id": RANGE_MAPPING_POLICY, "source_field": "SkillDef.range",
		"rt_field": "RtSkillDef.range_cells",
		"target_unit": "RT board-cell Manhattan distance",
		"legacy_cross_zone_action_restriction_preserved": false,
		"opening_example": "Liuye Feidao range 3 reaches the two-cell B01 opening"}


static func _enabled_effect_kinds(hit_effect_preview: Dictionary,
		skill_effect_preview: Dictionary, passive_reaction: Dictionary = {},
		skill_candidate_profile_preview: Dictionary = {}) -> Array[String]:
	var enabled: Array[String] = []
	if not hit_effect_preview.is_empty():
		enabled.append("qi_steal")
	var passive_gate := _passive_ruleset_gate(passive_reaction)
	if not passive_gate.is_empty():
		enabled.append(passive_gate)
	for effects_value in skill_effect_preview.values():
		for effect_value in effects_value:
			var kind := String((effect_value as Dictionary).get("kind", ""))
			if not kind.is_empty() and not enabled.has(kind):
				enabled.append(kind)
	for candidate_value: Variant in skill_candidate_profile_preview.values():
		if typeof(candidate_value) != TYPE_DICTIONARY:
			continue
		var candidate_skill: Dictionary = candidate_value.get("candidate_skill", {})
		if String(candidate_skill.get("damage_element", "neutral")) != "neutral" \
				and not enabled.has("elemental_damage"):
			enabled.append("elemental_damage")
	enabled.sort()
	return enabled


static func _duel_ruleset_requirements(player_preview: Dictionary,
		opponent_preview: Dictionary) -> Dictionary:
	var enabled: Array[String] = []
	for participant: Dictionary in [player_preview, opponent_preview]:
		var requirements: Dictionary = participant.get("rt_ruleset_requirements", {})
		for kind_value: Variant in requirements.get("enabled_effect_kinds", []):
			var kind := String(kind_value)
			if not kind.is_empty() and not enabled.has(kind):
				enabled.append(kind)
	var player_stats: Dictionary = player_preview.get("rt_actor_stat_preview", {})
	var opponent_stats: Dictionary = opponent_preview.get("rt_actor_stat_preview", {})
	enabled.sort()
	return {
		"qi_cap_min": maxi(int(player_stats.get("qi_max", 0)), int(opponent_stats.get("qi_max", 0))),
		"hit_chance_policy": "legacy_skill_evasion_v1",
		"action_speed_policy": "source_ratio_v1",
		"action_speed_reference": ACTION_SPEED_REFERENCE,
		"minimum_ruleset_schema_version": 8,
		"legacy_turn_ticks": LEGACY_TURN_TO_RT_TICKS,
		"enabled_effect_kinds": enabled,
	}


static func _map_world_passive(passive: MindlawDef, status_defs: Dictionary) -> Dictionary:
	if passive.trigger == "on_battle_start":
		return _map_huiyan_passive(passive, status_defs)
	if not ["on_hit_taken", "on_hp_below"].has(passive.trigger) \
			or (passive.trigger == "on_hit_taken" and passive.trigger_param != null) \
			or (passive.trigger == "on_hp_below" and \
				(typeof(passive.trigger_param) != TYPE_INT or int(passive.trigger_param) < 1 \
					or int(passive.trigger_param) > 10000)) \
			or passive.charges_per_battle < 1 or passive.effects.size() != 1:
		return {}
	var effect: Dictionary = passive.effects[0]
	if String(effect.get("type", "")) != "shield" \
			or int(effect.get("chance", 10000)) != 10000 \
			or typeof(effect.get("amount", null)) != TYPE_INT or int(effect["amount"]) < 1:
		return {}
	var mapped := {"source_id": passive.id, "trigger": passive.trigger, "effect_kind": "shield",
		"amount": int(effect["amount"]), "charges_per_battle": passive.charges_per_battle}
	if passive.trigger == "on_hp_below":
		mapped["trigger_param"] = int(passive.trigger_param)
	return mapped


static func _map_huiyan_passive(passive: MindlawDef, status_defs: Dictionary) -> Dictionary:
	if passive.id != "mindlaw.huiyan_jue" or passive.trigger_param != null \
			or passive.charges_per_battle != 1 or passive.effects.size() != 1:
		return {}
	var effect: Dictionary = passive.effects[0]
	var status_id := "status.qinghe.huiyan"
	if String(effect.get("type", "")) != "apply_status" \
			or String(effect.get("status", "")) != status_id \
			or typeof(effect.get("stacks", null)) != TYPE_INT or int(effect["stacks"]) != 1 \
			or typeof(effect.get("duration", null)) != TYPE_INT or int(effect["duration"]) != -1 \
			or typeof(effect.get("chance", null)) != TYPE_INT or int(effect["chance"]) != 10000 \
			or not status_defs.has(status_id) or not (status_defs[status_id] is StatusDef):
		return {}
	var status: StatusDef = status_defs[status_id]
	if not _status_matches_huiyan_crit(status):
		return {}
	return {"source_id": passive.id, "trigger": "on_battle_start",
		"effect_kind": "guaranteed_crit", "crit_chance_bp": status.crit_chance_mod_bp,
		"crit_mult_delta_bp": status.crit_mult_mod_bp,
		"charges_per_battle": passive.charges_per_battle}


static func _status_matches_huiyan_crit(status: StatusDef) -> bool:
	return status.id == "status.qinghe.huiyan" \
		and status.crit_chance_mod_bp == 10000 and status.crit_mult_mod_bp == 10000 \
		and status.action_gate == "none" and status.stat_mods.is_empty() \
		and status.low_hp_attack_ramp == 0 and status.armor_pen_flat == 0 \
		and status.lifesteal_bp == 0 and status.qi_steal_bp == 0 \
		and status.resists.is_empty() and status.damage_taken_mod_bp == 0 \
		and status.reflect_bp == 0 and not status.immune and status.flat_reduction == 0 \
		and status.control_toughness == {"threshold": 0, "gain_per_attempt": 0, "decay_per_turn": 0} \
		and status.dot == {"amount": 0, "damage_type": "physical"} \
		and not status.immobilize and status.consume_tag == null \
		and status.max_stacks == 1 and status.stack_rule == "refresh_duration" \
		and status.stack_scaling == "none"


static func _passive_ruleset_gate(passive_reaction: Dictionary) -> String:
	var effect_kind := String(passive_reaction.get("effect_kind", ""))
	if effect_kind == "guaranteed_crit" and String(passive_reaction.get("trigger", "")) == "on_battle_start":
		return "guaranteed_crit"
	if effect_kind != "shield":
		return ""
	match String(passive_reaction.get("trigger", "")):
		"on_hit_taken":
			return "shield_on_hit"
		"on_hp_below":
			return "shield_on_hp_below"
	return ""


static func _map_world_conditions(raw: Variant) -> Array[Dictionary]:
	if typeof(raw) != TYPE_ARRAY or (raw as Array).size() > 1:
		return []
	var mapped: Array[Dictionary] = []
	for condition_value: Variant in raw:
		if typeof(condition_value) != TYPE_DICTIONARY:
			return []
		var condition: Dictionary = condition_value
		if condition.size() != 2 or String(condition.get("kind", "")) != "target_has_status":
			return []
		var status_id := String(condition.get("status", ""))
		if not status_id.begins_with("status.") or status_id.length() <= 7:
			return []
		mapped.append({"kind": "target_has_status", "status": status_id})
	return mapped


static func _add_reason(reasons: Array, code: String, source_id: String, detail: String) -> void:
	reasons.append({"code": code, "source_id": source_id, "detail": detail})


static func _add_deck_mapping_reason(reasons: Array, source_id: String,
		candidate_preview: Dictionary, missing_detail: String) -> void:
	if candidate_preview.is_empty():
		_add_reason(reasons, "unmapped_rt_deck", source_id, missing_detail)
		return
	_add_reason(reasons, "experiment_only_world_deck", source_id,
		"An exact source-slot deck is pinned only in an experiment catalog outside runtime content")


static func _add_target_rule_reason(reasons: Array, skill_id: String, target_rule: String,
		detail: String) -> void:
	reasons.append({"code": "unmapped_world_target_rule", "source_id": skill_id,
		"target_rule": target_rule, "detail": detail})
