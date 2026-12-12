extends GutTest
## Versioned authored projectile travel with old-content and in-flight replay pins.

const CONTENT_DIR := "res://labs/combat_rt_lab/data/rt_c01_group_decisions"
const SCENARIO_ID := "rt.scenario.rt10_2v3"
const SKILL_ID := "rt.skill.causeway_heart_arrow"
const BATTLE_ID := "rt.battle.projectile_travel_v5"
const C01_CONTENT_HASH := "9978167c1af6578181001bd96ae429302df67e052bc5c1a45a7876d3b4e95f12"
const ContentLoader = preload("res://labs/combat_rt_lab/runtime/rt_content_loader.gd")
const SkillDef = preload("res://labs/combat_rt_lab/runtime/rt_skill_def.gd")
const BattleFactory = preload("res://labs/combat_rt_lab/runtime/rt_battle_factory.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const ActionRules = preload("res://labs/combat_rt_lab/runtime/action_rules.gd")
const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const ReplayVerifier = preload("res://labs/combat_rt_lab/runtime/rt_replay_segment_verifier.gd")
const Reducer = preload("res://core/reducer.gd")


func test_v5_projectile_speed_is_required_bounded_and_shape_specific() -> void:
	var content: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_typeof(content, TYPE_DICTIONARY)
	if typeof(content) != TYPE_DICTIONARY:
		return
	var ruleset: RtRulesetDef = content["rulesets"].values()[0]
	var old_raw: Dictionary = (content["skills"][SKILL_ID] as RtSkillDef).to_dict()
	assert_eq(String(content["content_hash"]), C01_CONTENT_HASH,
		"the unchanged C01 source bytes retain their pinned loader hash")
	assert_eq(old_raw["schema_version"], 2)
	assert_false(old_raw.has("projectile_ticks_per_cell"))
	var v5_raw := _v5_projectile_raw(old_raw, 3)
	var v5: RtSkillDef = SkillDef.from_dict(v5_raw, ruleset)
	assert_not_null(v5)
	if v5 == null:
		return
	assert_eq(v5.projectile_ticks_per_cell, 3)
	assert_eq(v5.to_dict(), v5_raw,
		"the authored travel delay is part of the serialized skill and content identity")
	for valid_speed in [1, 60]:
		var bounded := SkillDef.from_dict(_v5_projectile_raw(old_raw, valid_speed), ruleset)
		assert_not_null(bounded)
		if bounded != null:
			assert_eq(bounded.projectile_ticks_per_cell, valid_speed)
	var missing := v5_raw.duplicate(true)
	missing.erase("projectile_ticks_per_cell")
	assert_null(SkillDef.from_dict(missing, ruleset))
	assert_push_error("缺少必填键 'projectile_ticks_per_cell'")
	for invalid_speed in [0, 61, 1.5, true]:
		var invalid := _v5_projectile_raw(old_raw, invalid_speed)
		assert_null(SkillDef.from_dict(invalid, ruleset))
		assert_push_error("skill.projectile_ticks_per_cell")
	var melee := v5_raw.duplicate(true)
	melee["shape"] = "single_adjacent"
	melee["range_cells"] = 1
	assert_null(SkillDef.from_dict(melee, ruleset))
	assert_push_error("projectile_ticks_per_cell requires shape line_projectile")
	melee.erase("projectile_ticks_per_cell")
	var v5_melee: RtSkillDef = SkillDef.from_dict(melee, ruleset)
	assert_not_null(v5_melee)
	if v5_melee != null:
		assert_false(v5_melee.to_dict().has("projectile_ticks_per_cell"))
	for old_version in [2, 3, 4]:
		var legacy := _versioned_raw(old_raw, old_version)
		var unchanged: RtSkillDef = SkillDef.from_dict(legacy, ruleset)
		assert_not_null(unchanged)
		if unchanged != null:
			assert_eq(unchanged.to_dict(), legacy,
				"schema-v%d serialization must retain its exact old shape" % old_version)
			assert_false(unchanged.to_dict().has("projectile_ticks_per_cell"))
		legacy["projectile_ticks_per_cell"] = 3
		assert_null(SkillDef.from_dict(legacy, ruleset))
		assert_push_error("未知键 'projectile_ticks_per_cell'")


func test_authored_three_tick_projectile_restores_midflight_and_replays_identically() -> void:
	var loaded: Variant = ContentLoader.load_directory(CONTENT_DIR)
	assert_typeof(loaded, TYPE_DICTIONARY)
	if typeof(loaded) != TYPE_DICTIONARY:
		return
	var content: Dictionary = loaded.duplicate()
	var ruleset: RtRulesetDef = content["rulesets"].values()[0]
	var raw: Dictionary = (content["skills"][SKILL_ID] as RtSkillDef).to_dict()
	var authored: RtSkillDef = SkillDef.from_dict(_v5_projectile_raw(raw, 3), ruleset)
	assert_not_null(authored)
	if authored == null:
		return
	# This test-only content identity is independent of the shipped C01 source bytes.
	content["skills"] = (content["skills"] as Dictionary).duplicate()
	content["skills"][SKILL_ID] = authored
	content["content_hash"] = StateHash.of({"base": C01_CONTENT_HASH,
		"authored_skill": authored.to_dict()})
	var begun: Variant = BattleFactory.begin(content, SCENARIO_ID, BATTLE_ID, 351)
	assert_typeof(begun, TYPE_DICTIONARY)
	if typeof(begun) != TYPE_DICTIONARY:
		return
	var state: Dictionary = begun
	_relocate_actor(state, "hero", 1, 0)
	_relocate_actor(state, "archer", 6, 0)
	for actor_value in state["actors"].values():
		(actor_value as Dictionary)["control_mode"] = "manual"
	state["phase"] = "action"
	state["draft_pending_actors"] = []
	var started := ActionRules.start_skill_deltas(state, "archer", "hero",
		"authored_three_tick_arrow", authored)
	assert_false(started["deltas"].is_empty(), String(started.get("diagnostic", "")))
	if started["deltas"].is_empty():
		return
	var applied: Variant = Reducer.apply(state, started["deltas"])
	assert_typeof(applied, TYPE_DICTIONARY)
	if typeof(applied) != TYPE_DICTIONARY:
		return
	state = applied
	assert_eq(int(state["actors"]["archer"]["action_projectile_ticks_per_cell"]), 3)
	for _index in range(5):
		var step := BattleStep.step(state, [])
		assert_true(bool(step.get("ok", false)), str(step.get("diagnostics", [])))
		if not bool(step.get("ok", false)):
			return
		state = step["state"]
		if not state["projectiles"].is_empty():
			break
	assert_eq(state["projectiles"].size(), 1, "the v5 arrow must be released")
	if state["projectiles"].is_empty():
		return
	var released_fields: PackedStringArray = String(state["projectiles"][0]).split("|", false)
	assert_eq(released_fields[3], "6")
	assert_eq(released_fields[10], "3", "the canonical projectile carries the authored speed")
	var first_move_tick := int(released_fields[7])
	assert_eq(first_move_tick, int(state["combat_tick"]) + 2)
	var before_first_move := BattleStep.step(state, [])
	assert_true(bool(before_first_move.get("ok", false)))
	if not bool(before_first_move.get("ok", false)):
		return
	state = before_first_move["state"]
	assert_eq(String(state["projectiles"][0]).split("|", false)[3], "6",
		"the arrow remains at its release cell before the authored travel boundary")
	var captured := SnapshotCodec.capture_checkpoint(state)
	assert_true(bool(captured.get("ok", false)), String(captured.get("diagnostic", "")))
	if not bool(captured.get("ok", false)):
		return
	var checkpoint := SnapshotCodec.encode_checkpoint(captured["checkpoint"])
	var restored := SnapshotCodec.decode_checkpoint(checkpoint, content)
	assert_true(bool(restored.get("ok", false)), String(restored.get("diagnostic", "")))
	if not bool(restored.get("ok", false)):
		return
	assert_eq(restored["state"], state)
	var begun_segment := SnapshotCodec.begin(state)
	assert_true(bool(begun_segment.get("ok", false)))
	if not bool(begun_segment.get("ok", false)):
		return
	var transcript: Dictionary = begun_segment["transcript"]
	var impact_tick := -1
	var step_count := 0
	for _index in range(20):
		var result := BattleStep.step(state, [])
		assert_true(bool(result.get("ok", false)), str(result.get("diagnostics", [])))
		if not bool(result.get("ok", false)):
			return
		var appended := SnapshotCodec.append_step(transcript, state, [], result)
		assert_true(bool(appended.get("ok", false)), String(appended.get("diagnostic", "")))
		if not bool(appended.get("ok", false)):
			return
		transcript = appended["transcript"]
		state = result["state"]
		step_count += 1
		for event_value in result.get("events", []):
			var event: Dictionary = event_value
			if String(event.get("kind", "")) == "projectile_contact" \
					and String(event.get("target_id", "")) == "hero":
				impact_tick = int(event["tick"])
		if impact_tick >= 0:
			break
	assert_eq(impact_tick, first_move_tick + 12,
		"five cells at three ticks each reach the hero on the fifth scheduled move")
	assert_eq(step_count, 14)
	assert_true(state["projectiles"].is_empty())
	var verified := ReplayVerifier.verify(checkpoint, content, transcript)
	assert_true(bool(verified.get("ok", false)), String(verified.get("diagnostic", "")))
	if bool(verified.get("ok", false)):
		assert_eq(verified["final_state_hash"], StateHash.of(state))
		assert_eq(verified["state"], state)


func _v5_projectile_raw(old_raw: Dictionary, speed: Variant) -> Dictionary:
	var raw := _versioned_raw(old_raw, 5)
	raw["startup_ticks"] = 1
	raw["active_ticks"] = 1
	raw["recovery_ticks"] = 0
	raw["projectile_ticks_per_cell"] = speed
	return raw


func _versioned_raw(old_raw: Dictionary, version: int) -> Dictionary:
	var raw := old_raw.duplicate(true)
	raw["schema_version"] = version
	if version >= 3:
		raw["accuracy_mod_bp"] = 0
	if version >= 4:
		raw["damage_element"] = "neutral"
	return raw


func _relocate_actor(state: Dictionary, actor_id: String, x: int, y: int) -> void:
	var actor: Dictionary = state["actors"][actor_id]
	state["occupancy"].erase("%d,%d=%s" % [actor["cell_x"], actor["cell_y"], actor_id])
	actor["cell_x"] = x
	actor["cell_y"] = y
	state["occupancy"].append("%d,%d=%s" % [x, y, actor_id])
	state["occupancy"].sort()
