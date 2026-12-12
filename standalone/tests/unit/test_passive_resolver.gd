extends GutTest
## C4 PassiveResolver 单测。覆盖：7 触发器求值（无参 5 + 带参 2 的条件）+ 反应预算门控 + 门控顺序
## （trigger 匹配 → 条件 → 预算）+ no_passive / unknown_mindlaw + passive_fire trace 形状 + 效果拷贝隔离
## + fail-loud（坏事件 / null loadout）+ 真实 seed 心法贯通。执行器不消费 RNG（效果掷骰归 C7）。


func _map() -> TacticalMapSpec:
	return TacticalMapSpec.from_dict({
		"id": "topology.arena.passive",
		"zones": [
			{"id": "p", "owner": "player", "width": 3, "height": 3},
			{"id": "e", "owner": "enemy", "width": 3, "height": 3},
		],
		"contact_edges": [{"a": "p", "b": "e"}],
		"enemy_max_onfield": 6,
	})


func _view(actor_extra: Dictionary = {}, actor := "hero") -> BattleView:
	var u: Dictionary = {"id": actor, "side": "player", "zone": "p"}
	for k in actor_extra:
		u[k] = actor_extra[k]
	return BattleView.create({"actor_id": actor, "units": [u, {"id": "e1", "side": "enemy", "zone": "e"}]}, _map())


func _mindlaw(trigger: String, param: Variant = null, charges := 3, effects: Array = []) -> MindlawDef:
	var d: Dictionary = {
		"id": "mindlaw.test", "trigger": trigger, "charges_per_battle": charges,
		"effects": effects if not effects.is_empty() else [{"type": "shield", "amount": 10}],
	}
	if param != null:
		d["trigger_param"] = param
	return MindlawDef.from_dict(d)


func _lib(ml: MindlawDef) -> Dictionary:
	return {ml.id: ml}


func _loadout(passive_id := "mindlaw.test") -> LoadoutDef:
	return LoadoutDef.from_dict({"character_id": "npc.test.hero", "passive_id": passive_id})


func _event(trigger: String, status := "") -> Dictionary:
	var e: Dictionary = {"trigger": trigger}
	if not status.is_empty():
		e["status"] = status
	return e


# ---------- 无参触发器：trigger 匹配即发动 ----------

func test_no_param_trigger_fires_on_match() -> void:
	var ml := _mindlaw("on_battle_start")
	var r := PassiveResolver.react(_view(), _loadout(), _lib(ml), _event("on_battle_start"))
	assert_true(r["fired"])
	assert_eq(r["reason"], PassiveResolver.R_SELECTED)
	assert_eq(r["mindlaw_id"], "mindlaw.test")
	assert_eq(r["effects"], [{"type": "shield", "amount": 10}], "发动返回待施效果")


func test_trigger_mismatch_skips() -> void:
	var ml := _mindlaw("on_hit_taken")
	var r := PassiveResolver.react(_view(), _loadout(), _lib(ml), _event("on_kill"))
	assert_false(r["fired"])
	assert_eq(r["reason"], PassiveResolver.R_TRIGGER_MISMATCH)
	assert_eq(r["effects"], [], "未发动无效果")
	assert_eq(r["passive_fire"]["event_trigger"], "on_kill")
	assert_eq(r["passive_fire"]["trigger"], "on_hit_taken", "trace 记心法自身 trigger")


# ---------- on_hp_below：hp 阈值条件 ----------

func test_on_hp_below_fires_when_under_threshold() -> void:
	# 阈值 40%（4000‱），hp 39/100 → 触发。
	var ml := _mindlaw("on_hp_below", 4000)
	var r := PassiveResolver.react(_view({"hp": 39, "hp_max": 100}), _loadout(), _lib(ml), _event("on_hp_below"))
	assert_true(r["fired"])


func test_on_hp_below_skips_at_threshold() -> void:
	# 恰 40/100 = 40% 不算「低于」（严格 <）→ condition_false。
	var ml := _mindlaw("on_hp_below", 4000)
	var r := PassiveResolver.react(_view({"hp": 40, "hp_max": 100}), _loadout(), _lib(ml), _event("on_hp_below"))
	assert_false(r["fired"])
	assert_eq(r["reason"], PassiveResolver.R_CONDITION_FALSE)


func test_on_hp_below_skips_above_threshold() -> void:
	var ml := _mindlaw("on_hp_below", 4000)
	var r := PassiveResolver.react(_view({"hp": 80, "hp_max": 100}), _loadout(), _lib(ml), _event("on_hp_below"))
	assert_false(r["fired"])
	assert_eq(r["reason"], PassiveResolver.R_CONDITION_FALSE)


# ---------- on_status_gained：状态匹配条件 ----------

func test_on_status_gained_fires_on_matching_status() -> void:
	var ml := _mindlaw("on_status_gained", "status.chill")
	var r := PassiveResolver.react(_view(), _loadout(), _lib(ml), _event("on_status_gained", "status.chill"))
	assert_true(r["fired"])


func test_on_status_gained_skips_on_other_status() -> void:
	var ml := _mindlaw("on_status_gained", "status.chill")
	var r := PassiveResolver.react(_view(), _loadout(), _lib(ml), _event("on_status_gained", "status.burn"))
	assert_false(r["fired"])
	assert_eq(r["reason"], PassiveResolver.R_CONDITION_FALSE)


# ---------- 反应预算 ----------

func test_charges_exhausted_skips() -> void:
	var ml := _mindlaw("on_hit_taken", null, 3)
	var r := PassiveResolver.react(_view({"charges_spent": {"mindlaw.test": 3}}), _loadout(), _lib(ml), _event("on_hit_taken"))
	assert_false(r["fired"])
	assert_eq(r["reason"], PassiveResolver.R_NO_CHARGES)


func test_charges_last_one_fires() -> void:
	var ml := _mindlaw("on_hit_taken", null, 3)
	var r := PassiveResolver.react(_view({"charges_spent": {"mindlaw.test": 2}}), _loadout(), _lib(ml), _event("on_hit_taken"))
	assert_true(r["fired"], "已耗 2/3 → 尚有 1 次")


func test_condition_checked_before_charges() -> void:
	# 门控顺序：条件不满足的被动不算「本可发动但没预算」——即便预算耗尽也应报 condition_false。
	var ml := _mindlaw("on_hp_below", 4000, 3)
	var r := PassiveResolver.react(
		_view({"hp": 90, "hp_max": 100, "charges_spent": {"mindlaw.test": 3}}),
		_loadout(), _lib(ml), _event("on_hp_below"))
	assert_eq(r["reason"], PassiveResolver.R_CONDITION_FALSE, "条件先于预算")


# ---------- 无被动 / 未知心法 ----------

func test_no_passive_when_loadout_has_none() -> void:
	var ml := _mindlaw("on_hit_taken")
	var r := PassiveResolver.react(_view(), _loadout(""), _lib(ml), _event("on_hit_taken"))
	assert_false(r["fired"])
	assert_eq(r["reason"], PassiveResolver.R_NO_PASSIVE)
	assert_eq(r["mindlaw_id"], "")


func test_unknown_mindlaw() -> void:
	var ml := _mindlaw("on_hit_taken")
	var r := PassiveResolver.react(_view(), _loadout("mindlaw.ghost"), _lib(ml), _event("on_hit_taken"))
	assert_false(r["fired"])
	assert_eq(r["reason"], PassiveResolver.R_UNKNOWN_MINDLAW)
	assert_eq(r["mindlaw_id"], "mindlaw.ghost")


# ---------- 效果拷贝隔离 + trace 形状 ----------

func test_returned_effects_are_copies() -> void:
	var ml := _mindlaw("on_battle_start")
	var r := PassiveResolver.react(_view(), _loadout(), _lib(ml), _event("on_battle_start"))
	(r["effects"][0] as Dictionary)["amount"] = 99999    # 篡改返回值
	assert_eq(ml.effects[0]["amount"], 10, "返回效果是深拷贝，不得别名到 def")


func test_passive_fire_trace_shape() -> void:
	var ml := _mindlaw("on_hit_taken")
	var r := PassiveResolver.react(_view(), _loadout(), _lib(ml), _event("on_hit_taken"))
	for key in ["actor_id", "mindlaw_id", "trigger", "event_trigger", "fired", "reason", "effects", "passive_fire"]:
		assert_true(r.has(key), "Reaction 必含字段 %s" % key)
	var pf: Dictionary = r["passive_fire"]
	for key in ["mindlaw_id", "trigger", "event_trigger", "outcome", "reason", "detail"]:
		assert_true(pf.has(key), "passive_fire 必含 %s" % key)
	assert_eq(pf["outcome"], "fired")
	assert_ne(pf["detail"], "", "detail 供战报归因，非空")


# ---------- fail-loud ----------

func test_bad_event_trigger_fail_loud() -> void:
	var ml := _mindlaw("on_hit_taken")
	var r := PassiveResolver.react(_view(), _loadout(), _lib(ml), _event("on_teleport"))
	assert_false(r["fired"])
	assert_push_error("event.trigger 必须 ∈")


func test_null_loadout_fail_loud() -> void:
	var ml := _mindlaw("on_hit_taken")
	var r := PassiveResolver.react(_view(), null, _lib(ml), _event("on_hit_taken"))
	assert_false(r["fired"])
	assert_push_error("view/loadout 不能为 null")


# ---------- seed 内容贯通 ----------

func test_seed_mindlaw_reacts() -> void:
	# 真实 seed 心法 + chen_yu loadout（passive_id = mindlaw.tiebushan, on_hit_taken）跑一次反应求值。
	var lib: Dictionary = {}
	var dir := "res://labs/combat_lab/data/mindlaws/"
	var da := DirAccess.open(dir)
	for f in da.get_files():
		if f.ends_with(".json"):
			var ml := MindlawDef.from_json_string(FileAccess.get_file_as_string(dir + f))
			lib[ml.id] = ml
	var lo := LoadoutDef.from_json_string(FileAccess.get_file_as_string("res://labs/combat_lab/data/loadouts/chen_yu.json"))
	assert_eq(lo.passive_id, "mindlaw.tiebushan")
	var v := BattleView.create({"actor_id": "chen_yu", "units": [
		{"id": "chen_yu", "side": "player", "zone": "p"},
		{"id": "e1", "side": "enemy", "zone": "e"},
	]}, _map())
	var r := PassiveResolver.react(v, lo, lib, _event("on_hit_taken"))
	assert_true(r["fired"], "铁布衫在受击时发动")
	assert_eq(r["effects"][0]["type"], "shield")
