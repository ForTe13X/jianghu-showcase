extends GutTest
## Presentation-only synthetic DTOs. No inventory/reducer/RNG/storage authority.

const SCENE := preload("res://labs/skeleton_lab/presentation/build_workspace/build_workspace.tscn")
const GRAMMAR := preload("res://labs/skeleton_lab/presentation/build_workspace/build_workspace_dto.gd")
const FIRST := "equip.player.i0000000000000000001"
const SECOND := "equip.player.i0000000000000000002"
const PROFILE := "build.player.p0000000000000000001"
const SAVED_DECK := "rt.deck.player.p0000000000000000001"

static func action(enabled: bool = true, reason: String = "") -> Dictionary:
	return {"enabled":enabled,"reason":reason}

static func fixture() -> Dictionary:
	var equipment: Dictionary = {}
	var slots: Array = []
	var names := ["主手","副手","衣甲","饰品","杂佩","头冠","护腕","手套","腰带","鞋履","披风","项链","左戒","右戒","左符","右符"]
	for index: int in GRAMMAR.SLOT_IDS.size():
		var identity: String = GRAMMAR.SLOT_IDS[index]
		equipment[identity] = ""
		slots.append({"slot_id":identity,"label":names[index],"visual_key":"slot."+identity,"side":"left" if index<8 else "right","order":index,"equipped_instance_id":"","occupied_by_instance_id":"","compatible_instance_ids":[FIRST,SECOND] if identity=="main_hand" else []})
	var instances: Array = []
	for identity: String in [FIRST,SECOND]:
		instances.append({"instance_id":identity,"definition_id":"item.weapon.old_iron_sword","label":"旧铁剑","variant_label":"厚刃" if identity==FIRST else "轻刃","distinguishing_label":"甲·0001" if identity==FIRST else "乙·0002","visual_key":"gear.sword.iron" if identity==FIRST else "gear.sword.jade","category_id":"main_hand","source_summary":"合成测试来源","equipped_slot_ids":[],"requirement_rows":[],"affix_rows":[],"set_part_rows":[],"choice":action()})
	var selection := {"equipment_by_slot":equipment,"main_mindlaw_id":"mindlaw.tiebushan","sub_mindlaw_id":"","meridian_node_ids":[],"deck_id":"rt.deck.player.baseline","cards":[{"occurrence_id":"card_0001","technique_id":"skill.hengsao_qianjun","target_option_id":"nearest","condition_option_ids":[]},{"occurrence_id":"card_0002","technique_id":"skill.hantan_zhang","target_option_id":"nearest","condition_option_ids":[]}]}
	var mindlaws: Array = []
	for identity: String in ["tiebushan","shouxi","xingxi"]:
		mindlaws.append({"mindlaw_id":"mindlaw."+identity,"label":{"tiebushan":"铁布衫","shouxi":"守息诀","xingxi":"行息诀"}[identity],"visual_key":"mindlaw."+identity,"learned":identity!="xingxi","main_choice":action(identity!="xingxi","需要典籍" if identity=="xingxi" else ""),"sub_choice":action(identity!="xingxi"),"learning_action_id":"learn.mindlaw.xingxi" if identity=="xingxi" else "","quote_binding":"quote:1","requirement_rows":[],"effect_rows":[],"budget_rows":[]})
	var nodes: Array = []
	for index: int in 3:
		var identity: String = ["xingqi","guizang","tongxing"][index]
		nodes.append({"node_id":"meridian.qinghe."+identity,"label":["行气","归藏","通行"][index],"visual_key":"meridian."+identity,"display_position":[[100,12],[36,120],[180,120]][index],"learned":index==0,"choice":action(index==0),"unlock":action(index!=0),"quote_binding":"quote:1","prerequisite_rows":[],"exclusive_group":"branch" if index!=0 else "","cost_rows":[],"effect_rows":[]})
	var techniques: Array = []
	for index: int in 3:
		var identity: String = ["skill.hengsao_qianjun","skill.hantan_zhang","skill.support.huqishi"][index]
		techniques.append({"technique_id":identity,"source_skill_id":identity,"label":["横扫千军","寒潭掌","护气式"][index],"category_id":"ordinary","visual_key":"technique."+["hengsao_qianjun","hantan_zhang","huqishi"][index],"learned":index!=2,"placement":action(index!=2,"需要习得" if index==2 else ""),"learning_action_id":"learn.skill.huqishi" if index==2 else "","quote_binding":"quote:1","requirement_rows":[],"stat_rows":[{"key":"qi","label":"气耗","unit":"","value":6}],"effect_rows":[],"target_options":[{"option_id":"nearest","label":"最近敌人","enabled":true,"reason":""}] if index!=2 else [],"condition_options":[{"option_id":"wounded","label":"受伤时","enabled":true,"reason":""}]})
	return {"schema_version":1,"session_id":"workspace:test:1","base_binding":"base:1","content_binding":"content:1","mode":"ready","actor":{"actor_id":"char.chen_yu","label":"陈羽","visual_key":"actor.chen_yu","stat_rows":[{"key":"attack","label":"攻击","unit":"","value":12}]},"slot_rows":slots,"instance_rows":instances,"stack_rows":[{"definition_id":"item.manual.huqishi","label":"护气式诀","visual_key":"item.manual","category_id":"manual","count":1,"learning_action_id":"learn.skill.huqishi","quote_binding":"quote:1","learn":action()}],"mindlaw_rows":mindlaws,"meridian":{"graph_id":"meridian.qinghe.xingqi","node_rows":nodes,"edge_rows":[{"from_node_id":"meridian.qinghe.xingqi","to_node_id":"meridian.qinghe.guizang"},{"from_node_id":"meridian.qinghe.xingqi","to_node_id":"meridian.qinghe.tongxing"}]},"technique_rows":techniques,"profile_rows":[],"applied_profile_id":"","applied_selection":selection,"applied_matches_saved":false,"actions":{"save_profile":action(),"apply_selection":action(),"delete_profile":action(),"learn":action(),"unlock_meridian":action()}}

static func preview_for(request: Dictionary, selection: Dictionary = {}) -> Dictionary:
	return {"schema_version":1,"session_id":request["session_id"],"request_id":request["request_id"],"draft_revision":request["draft_revision"],"base_binding":request["base_binding"],"content_binding":request["content_binding"],"status":"valid","resolved_selection":request["selection"].duplicate(true) if selection.is_empty() else selection.duplicate(true),"stat_changes":[{"key":"attack","label":"攻击","unit":"","before":12,"after":14,"delta":2}],"slot_changes":[],"technique_changes":[],"set_threshold_changes":[],"effect_sources":[],"budget_rows":[],"cost_rows":[],"errors":[],"save":action(),"apply":action()}

static func capture_fixture() -> Dictionary:
	# Explicit synthetic presentation sample; not a grant, build resolver or save.
	var dto: Dictionary = fixture()
	dto["actor"]["label"] = "陈羽 · 界面样本"
	dto["actor"]["stat_rows"].append({"key":"defense","label":"防御","unit":"","value":20})
	dto["actor"]["stat_rows"].append({"key":"speed","label":"身法","unit":"","value":14})
	dto["applied_selection"]["equipment_by_slot"]["main_hand"] = FIRST
	dto["instance_rows"][0]["equipped_slot_ids"] = ["main_hand"]
	dto["slot_rows"][0]["equipped_instance_id"] = FIRST
	var gear := [["head","basic_headwrap","粗布束额","gear.basic.head"],["wrist","basic_bracers","麻布护腕","gear.basic.wrist"],["gloves","basic_gloves","薄革手套","gear.basic.gloves"],["belt","basic_belt","束衣带","gear.basic.belt"],["feet","basic_shoes","布底行鞋","gear.basic.feet"],["cloak","basic_cloak","旧蓑披","gear.basic.cloak"],["neck","basic_necklace","木珠项链","gear.basic.neck"],["ring_left","basic_ring","铜戒","gear.basic.ring"],["ring_right","basic_ring","铜戒","gear.basic.ring"],["talisman_left","basic_talisman","护行符","gear.basic.talisman"],["talisman_right","basic_talisman","护行符","gear.basic.talisman"],["head","tieyi_head","夹衬头巾","gear.tieyi.head"],["wrist","tieyi_wrist","铁线护腕","gear.tieyi.wrist"],["belt","tieyi_belt","稳身腰带","gear.tieyi.belt"],["feet","tieyi_feet","铁衣厚底行鞋","gear.tieyi.feet"],["feet","tieyi_feet","铁衣厚底行鞋","gear.tieyi.feet"],["head","qingzhu_head","竹纹斗笠","gear.qingzhu.head"],["gloves","qingzhu_gloves","薄掌手套","gear.qingzhu.gloves"],["feet","qingzhu_feet","青竹轻底行鞋","gear.qingzhu.feet"],["cloak","qingzhu_cloak","青纹短披","gear.qingzhu.cloak"]]
	var alternative: Dictionary = dto["applied_selection"].duplicate(true)
	for index: int in gear.size():
		var spec: Array = gear[index]
		var identity: String = "equip.player.i%019d" % (index+3)
		var row: Dictionary = dto["instance_rows"][0].duplicate(true)
		row["instance_id"] = identity
		row["definition_id"] = "item.rich."+spec[1]
		row["label"] = spec[2]
		row["visual_key"] = spec[3]
		row["category_id"] = spec[0].split("_")[0]
		row["variant_label"] = "轻缝" if index==15 else ("厚衬" if index==14 else "")
		row["distinguishing_label"] = "样本·%04d" % (index+3)
		row["equipped_slot_ids"] = [spec[0]] if index<11 else []
		row["source_summary"] = "合成界面样本，未实际获取"
		if index in [14,15]:
			row["affix_rows"] = [{"effect_id":"affix.qinghe.quick_stitching" if index==15 else "affix.qinghe.thick_lining","label":row["variant_label"],"description":"速度+1，防御−5" if index==15 else "防御+5，速度−1","source_id":identity,"condition_label":"装备时","budget_label":"静态词条","source_kind":"affix","support_status":"supported"}]
		else: row["affix_rows"] = []
		row["set_part_rows"] = [{"set_id":"set.qinghe.tieyi" if index<16 else "set.qinghe.qingzhu","part_key":spec[0],"label":"铁衣" if index<16 else "青竹"}] if index>=11 else []
		dto["instance_rows"].append(row)
		for slot: Dictionary in dto["slot_rows"]:
			if slot["slot_id"] == spec[0]:
				slot["compatible_instance_ids"].append(identity)
				if index<11:
					slot["equipped_instance_id"] = identity
					dto["applied_selection"]["equipment_by_slot"][spec[0]] = identity
		if index<11 or index in [11,12,13,14]: alternative["equipment_by_slot"][spec[0]] = identity
	alternative["main_mindlaw_id"] = "mindlaw.shouxi"
	alternative["sub_mindlaw_id"] = "mindlaw.tiebushan"
	alternative["meridian_node_ids"] = ["meridian.qinghe.xingqi","meridian.qinghe.guizang"]
	dto["mindlaw_rows"][1]["effect_rows"] = [{"effect_id":"mindlaw.shouxi.huqi","label":"守息","description":"护气式护盾+2，起手+2刻","source_id":"mindlaw.shouxi","condition_label":"主修时","budget_label":"静态修正","source_kind":"mindlaw","support_status":"supported"}]
	dto["meridian"]["node_rows"][1]["learned"] = true
	dto["meridian"]["node_rows"][1]["choice"] = action()
	dto["meridian"]["node_rows"][1]["unlock"] = action(false,"样本已打通")
	for row: Dictionary in dto["meridian"]["node_rows"]:
		row["cost_rows"] = [{"key":"book","label":"前置","value":"行气小图","detail":"需要实际拥有来源典籍"}]
	dto["technique_rows"][2]["learned"] = true
	dto["technique_rows"][2]["placement"] = action()
	dto["technique_rows"][2]["effect_rows"] = [{"effect_id":"support.huqishi","label":"护气","description":"起手后为自身刷新护盾；不造成攻击伤害","source_id":"skill.support.huqishi","condition_label":"动作成功生效","budget_label":"每次施放消耗气","source_kind":"technique","support_status":"supported"}]
	alternative["cards"].append({"occurrence_id":"card_0003","technique_id":"skill.support.huqishi","target_option_id":"","condition_option_ids":[]})
	var first_selection: Dictionary = dto["applied_selection"].duplicate(true)
	first_selection["deck_id"] = SAVED_DECK
	dto["applied_selection"] = first_selection.duplicate(true)
	alternative["deck_id"] = "rt.deck.player.p0000000000000000002"
	dto["applied_profile_id"] = PROFILE
	dto["applied_matches_saved"] = true
	dto["profile_rows"] = [{"profile_id":PROFILE,"deck_id":SAVED_DECK,"name":"基础行装","selection":first_selection,"is_applied":true,"matches_applied":true,"validity":action()},{"profile_id":"build.player.p0000000000000000002","deck_id":alternative["deck_id"],"name":"铁衣护体","selection":alternative,"is_applied":false,"matches_applied":false,"validity":action()}]
	return dto

static func capture_preview_for(request: Dictionary) -> Dictionary:
	# Fixed illustrative responses for capture_fixture profiles only.
	var response: Dictionary = preview_for(request)
	var alternate: bool = request["profile_id"] == "build.player.p0000000000000000002"
	response["stat_changes"] = [{"key":"defense","label":"防御","unit":"","before":20,"after":25 if alternate else 20,"delta":5 if alternate else 0},{"key":"speed","label":"身法","unit":"","before":14,"after":13 if alternate else 14,"delta":-1 if alternate else 0}]
	response["set_threshold_changes"] = [{"set_id":"set.qinghe.tieyi","label":"铁衣","before_parts":0,"after_parts":4 if alternate else 0,"thresholds":[{"required_parts":2,"before_active":false,"after_active":alternate,"effect_rows":[{"effect_id":"set.tieyi.2","label":"稳身","description":"防御+5，速度−1","source_id":"set.qinghe.tieyi","condition_label":"两件独特部位","budget_label":"静态修正","source_kind":"set","support_status":"supported"}]},{"required_parts":4,"before_active":false,"after_active":alternate,"effect_rows":[{"effect_id":"set.tieyi.4","label":"护气","description":"护气式护盾+2、收势+3；受击护盾另有一次预算","source_id":"set.qinghe.tieyi","condition_label":"四件独特部位","budget_label":"受击护盾一次","source_kind":"set","support_status":"supported"}]}]}]
	response["budget_rows"] = [{"key":"reaction","label":"套装响应","value":"一次","detail":"固定展示样本，非领域验收"}]
	return response

static func progression_fixture() -> Dictionary:
	# Acquired presentation facts only; these are not ordinary world acquisition.
	var dto: Dictionary = fixture()
	for row: Dictionary in dto["mindlaw_rows"]:
		row["learned"] = true
		row["main_choice"] = action()
		row["sub_choice"] = action()
		row["learning_action_id"] = ""
	for index: int in dto["meridian"]["node_rows"].size():
		var row: Dictionary = dto["meridian"]["node_rows"][index]
		row["learned"] = true
		row["choice"] = action(index!=0)
		row["unlock"] = action(false,"图谱已研习")
	dto["applied_selection"]["sub_mindlaw_id"] = "mindlaw.shouxi"
	dto["applied_selection"]["meridian_node_ids"] = ["meridian.qinghe.guizang"]
	dto["applied_selection"]["cards"].append({"occurrence_id":"card_0003","technique_id":"skill.support.huqishi","target_option_id":"","condition_option_ids":[]})
	var support: Dictionary = dto["technique_rows"][2]
	support["learned"] = true
	support["placement"] = action()
	support["stat_rows"] = [{"key":"source_tick_rate_hz","label":"来源模拟步频","unit":"刻/秒","value":60},{"key":"qi_cost","label":"气耗","unit":"","value":6},{"key":"authored_startup_ticks","label":"来源配置起手（速度缩放前）","unit":"刻","value":12},{"key":"authored_active_ticks","label":"来源配置生效（速度缩放前）","unit":"刻","value":1},{"key":"authored_recovery_ticks","label":"来源配置收势（速度缩放前）","unit":"刻","value":18},{"key":"source_startup_ticks","label":"来源速度起手（不含爆发）","unit":"刻","value":12},{"key":"source_active_ticks","label":"来源速度生效（不含爆发）","unit":"刻","value":1},{"key":"source_recovery_ticks","label":"来源速度收势（不含爆发）","unit":"刻","value":18},{"key":"shield_amount","label":"护盾","unit":"","value":10}]
	support["effect_rows"] = [{"effect_id":"support.huqishi","label":"护气","description":"起手后为自身刷新护盾","source_id":"skill.support.huqishi","condition_label":"动作成功生效","budget_label":"合成完整来源预算标识","source_kind":"technique","support_status":"supported"}]
	return dto

func _mount(context: Dictionary = fixture()) -> BuildWorkspaceView:
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640,360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var view := SCENE.instantiate() as BuildWorkspaceView
	view.configure(context)
	viewport.add_child(view)
	return view

func _settle() -> void:
	for index: int in 3: await get_tree().process_frame

func _listen(view: BuildWorkspaceView, signal_name: String) -> Array:
	var receipts: Array = []
	view.connect(signal_name,func(request: Dictionary) -> void: receipts.append(request.duplicate(true)))
	return receipts

func test_closed_dto_rejects_unknown_fields_wrong_types_and_ambiguous_ids() -> void:
	var source: Dictionary = fixture()
	assert_eq(GRAMMAR.validate(source),"")
	assert_eq(GRAMMAR.validate(capture_fixture()),"","the labelled native presentation sample uses the same public grammar")
	var extra: Dictionary = source.duplicate(true)
	extra["inventory"] = {}
	assert_ne(GRAMMAR.validate(extra),"")
	var wrong: Dictionary = source.duplicate(true)
	wrong["stack_rows"][0]["count"] = true
	assert_ne(GRAMMAR.validate(wrong),"")
	wrong = source.duplicate(true)
	wrong["instance_rows"][1]["instance_id"] = FIRST
	assert_ne(GRAMMAR.validate(wrong),"")
	wrong = source.duplicate(true)
	wrong["applied_selection"]["cards"][1]["occurrence_id"] = "card_0001"
	assert_ne(GRAMMAR.validate(wrong),"")
	wrong = source.duplicate(true)
	wrong["meridian"]["edge_rows"][0]["to_node_id"] = "missing"
	assert_ne(GRAMMAR.validate(wrong),"")
	wrong = source.duplicate(true)
	wrong["slot_rows"][0]["slot_id"] = "made_up_slot"
	assert_ne(GRAMMAR.validate(wrong),"")

func test_sixteen_slots_and_two_same_name_instances_stage_ids_without_source_mutation() -> void:
	var source: Dictionary = fixture()
	var before: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var previews: Array = _listen(view,"preview_requested")
	await _settle()
	var slots := 0
	for node: Node in view.find_children("*","Button",true,false):
		if String(node.get_meta("build_focus_key","")).begins_with("slot:"): slots += 1
	assert_eq(slots,16)
	view.call("_choose_instance",SECOND)
	assert_eq(previews.size(),1)
	assert_eq(view.get_draft_selection()["equipment_by_slot"]["main_hand"],SECOND)
	assert_eq(previews[0]["selection"]["equipment_by_slot"]["main_hand"],SECOND)
	assert_false(previews[0].has("stat_changes"))
	assert_false(previews[0].has("inventory"))
	assert_eq(source,before,"presentation cannot mutate source ownership or applied equipment")
	assert_eq(view.get("_projection")["applied_selection"],before["applied_selection"])
	var detached: Dictionary = view.get_draft_selection()
	detached["equipment_by_slot"]["main_hand"] = FIRST
	assert_eq(view.get_draft_selection()["equipment_by_slot"]["main_hand"],SECOND)

func test_stale_preview_cannot_replace_newest_draft_or_allocate_cards_in_view() -> void:
	var view := _mount()
	var previews: Array = _listen(view,"preview_requested")
	view.request_preview()
	var wrong: Dictionary = preview_for(previews[0])
	wrong["request_id"] = "old"
	wrong["resolved_selection"]["equipment_by_slot"]["main_hand"] = FIRST
	view.receive_preview(wrong)
	assert_eq(view.get_draft_selection()["equipment_by_slot"]["main_hand"],"")
	wrong = preview_for(previews[0])
	wrong["base_binding"] = "other"
	view.receive_preview(wrong)
	assert_true((view.get("_preview") as Dictionary).is_empty())
	view.receive_preview(preview_for(previews[0]))
	var old_cards: Array = view.get_draft_selection()["cards"].duplicate(true)
	view.call("_add_card",fixture()["technique_rows"][0])
	assert_eq(view.get_draft_selection()["cards"],old_cards,"allocation is domain preview work")
	assert_eq(previews[1]["edit"],{"kind":"add_card","technique_id":"skill.hengsao_qianjun","target_option_id":"nearest","condition_option_ids":[]})
	var admitted: Dictionary = view.get_draft_selection()
	admitted["cards"].append({"occurrence_id":"card_0003","technique_id":"skill.hengsao_qianjun","target_option_id":"nearest","condition_option_ids":[]})
	view.receive_preview(preview_for(previews[1],admitted))
	assert_eq(view.get_draft_selection()["cards"][2]["occurrence_id"],"card_0003")

func test_save_new_uses_receipt_profile_id_without_applying_and_apply_is_separate() -> void:
	var source: Dictionary = fixture()
	var view := _mount(source)
	var previews: Array = _listen(view,"preview_requested")
	var saves: Array = _listen(view,"profile_save_requested")
	var applies: Array = _listen(view,"profile_apply_requested")
	view.call("_choose_instance",FIRST)
	view.receive_preview(preview_for(previews[0]))
	view.call("_name_dialog")
	var name: LineEdit = view.get("_name_edit") as LineEdit
	name.text = "铁衣护体"
	view.call("_submit","save")
	assert_eq(saves.size(),1)
	assert_eq(applies.size(),0)
	assert_eq(saves[0]["name"],"铁衣护体")
	var saved: Dictionary = view.get_draft_selection()
	saved["deck_id"] = SAVED_DECK
	var projection: Dictionary = source.duplicate(true)
	projection["base_binding"] = "base:2"
	projection["profile_rows"] = [{"profile_id":PROFILE,"deck_id":SAVED_DECK,"name":"铁衣护体","selection":saved.duplicate(true),"is_applied":false,"matches_applied":false,"validity":action()}]
	var result := {"schema_version":1,"session_id":source["session_id"],"request_id":saves[0]["request_id"],"draft_revision":saves[0]["draft_revision"],"status":"committed","diagnostic":"","receipt_id":"receipt:save:1","profile_id":PROFILE,"projection":projection}
	assert_eq(GRAMMAR.validate(result,"Commit"),"")
	view.receive_commit_result(result)
	assert_eq(view.get("_profile_id"),PROFILE)
	assert_eq(view.get_draft_selection()["deck_id"],SAVED_DECK)
	assert_eq(view.get("_projection")["applied_selection"],source["applied_selection"])
	assert_eq(view.get("_projection")["applied_profile_id"],"")
	view.request_preview()
	view.receive_preview(preview_for(previews[1]))
	view.call("_submit","apply")
	assert_eq(applies.size(),1)
	assert_eq(applies[0]["profile_id"],PROFILE)
	assert_false(applies[0].has("name"))
	projection["applied_selection"] = saved.duplicate(true)
	projection["applied_profile_id"] = PROFILE
	result["request_id"] = applies[0]["request_id"]
	result["draft_revision"] = applies[0]["draft_revision"]
	result["receipt_id"] = "receipt:apply:1"
	result["projection"] = projection
	view.receive_commit_result(result)
	assert_false(view.is_dirty())

func test_failed_save_retains_name_draft_focus_scroll_and_applied_projection() -> void:
	var view := _mount()
	var previews: Array = _listen(view,"preview_requested")
	var saves: Array = _listen(view,"profile_save_requested")
	view.call("_choose_instance",SECOND)
	view.receive_preview(preview_for(previews[0]))
	view.call("_name_dialog")
	(view.get("_name_edit") as LineEdit).text = "青竹游侠"
	await _settle()
	view.call("_focus","name:save")
	var before: Dictionary = view.capture_session()
	var projection: Dictionary = (view.get("_projection") as Dictionary).duplicate(true)
	view.call("_submit","save")
	var failure := {"schema_version":1,"session_id":projection["session_id"],"request_id":saves[0]["request_id"],"draft_revision":saves[0]["draft_revision"],"status":"save_failed","diagnostic":"磁盘写入失败","receipt_id":"","profile_id":"","projection":null}
	view.receive_commit_result(failure)
	await _settle()
	assert_eq(view.get_draft_selection(),before["selection"])
	assert_eq((view.get("_name_edit") as LineEdit).text,"青竹游侠")
	assert_eq(view.focus_key(),"name:save")
	assert_eq(view.capture_session()["scroll_anchors"],before["scroll_anchors"])
	assert_eq(view.get("_projection"),projection)
	assert_true(view.is_dirty())
	assert_eq((view.get("_dialog_error") as Label).text,"磁盘写入失败")
	view.call("_submit","save")
	assert_eq(saves.size(),2,"failed durable save leaves an explicit retry")

func test_wrong_commit_and_duplicate_success_cannot_replace_current_projection() -> void:
	var view := _mount()
	var previews: Array = _listen(view,"preview_requested")
	var applies: Array = _listen(view,"profile_apply_requested")
	view.request_preview()
	view.receive_preview(preview_for(previews[0]))
	view.call("_submit","apply")
	var projection: Dictionary = fixture()
	projection["base_binding"] = "winner"
	var result := {"schema_version":1,"session_id":projection["session_id"],"request_id":"wrong","draft_revision":applies[0]["draft_revision"],"status":"committed","diagnostic":"","receipt_id":"receipt","profile_id":"","projection":projection}
	view.receive_commit_result(result)
	assert_eq(view.get("_projection")["base_binding"],"base:1")
	result["request_id"] = applies[0]["request_id"]
	view.receive_commit_result(result)
	assert_eq(view.get("_projection")["base_binding"],"winner")
	result["projection"]["base_binding"] = "duplicate"
	view.receive_commit_result(result)
	assert_eq(view.get("_projection")["base_binding"],"winner")

func test_read_only_and_invalid_projection_cannot_emit_mutating_intents() -> void:
	var source: Dictionary = fixture()
	source["mode"] = "pending_read_only"
	var view := _mount(source)
	var before: Dictionary = view.get_draft_selection()
	var learned: Array = _listen(view,"learning_requested")
	var unlocked: Array = _listen(view,"meridian_unlock_requested")
	var saves: Array = _listen(view,"profile_save_requested")
	var applies: Array = _listen(view,"profile_apply_requested")
	view.call("_choose_instance",FIRST)
	view.call("_learn","learn.skill.huqishi","quote:1")
	view.call("_unlock_node",source["meridian"]["node_rows"][1])
	view.call("_submit","save")
	view.call("_submit","apply")
	assert_eq(view.get_draft_selection(),before)
	assert_eq(learned.size()+unlocked.size()+saves.size()+applies.size(),0)
	var invalid: Dictionary = fixture()
	invalid["unexpected"] = true
	view.configure(invalid)
	view.call("_choose_instance",FIRST)
	assert_eq(view.get_draft_selection(),before)

func test_learning_and_meridian_intents_use_only_parent_quotes_and_never_learn_locally() -> void:
	var view := _mount()
	var learned: Array = _listen(view,"learning_requested")
	var unlocked: Array = _listen(view,"meridian_unlock_requested")
	var before: Dictionary = (view.get("_projection") as Dictionary).duplicate(true)
	view.call("_learn","learn.skill.huqishi","quote:1")
	assert_eq(learned.size(),1)
	assert_eq(learned[0]["source_action_id"],"learn.skill.huqishi")
	assert_eq(learned[0]["quote_binding"],"quote:1")
	assert_false(learned[0].has("learned"))
	assert_false(learned[0].has("cost"))
	view.receive_commit_result({"schema_version":1,"session_id":before["session_id"],"request_id":learned[0]["request_id"],"draft_revision":learned[0]["draft_revision"],"status":"rejected","diagnostic":"来源报价已过期","receipt_id":"","profile_id":"","projection":null})
	view.call("_unlock_node",before["meridian"]["node_rows"][1])
	assert_eq(unlocked.size(),1)
	assert_eq(unlocked[0]["node_id"],"meridian.qinghe.guizang")
	assert_eq(view.get("_projection"),before)

func test_capture_restore_preserves_local_selection_but_rejects_another_session() -> void:
	var view := _mount()
	view.call("_choose_instance",FIRST)
	var session: Dictionary = view.capture_session()
	var restored := _mount()
	restored.restore_session(session)
	assert_eq(restored.get_draft_selection(),session["selection"])
	assert_eq(restored.get("_selected_slot"),"main_hand")
	session["session_id"] = "another_session"
	session["selection"]["equipment_by_slot"]["main_hand"] = SECOND
	restored.restore_session(session)
	assert_eq(restored.get_draft_selection()["equipment_by_slot"]["main_hand"],FIRST)

func test_new_mindlaw_edits_keep_destination_capabilities_and_pending_readonly_guards() -> void:
	var source: Dictionary = progression_fixture()
	source["mindlaw_rows"][0]["sub_choice"] = action(false,"此来源不允许辅修")
	var before: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var previews: Array = _listen(view,"preview_requested")
	await _settle()
	view.call("_swap_mindlaws")
	view.call("_choose_mindlaw",source["mindlaw_rows"][1])
	assert_eq(view.get_draft_selection(),before["applied_selection"],"choosing the opposite role cannot bypass its destination capability")
	assert_eq(previews.size(),0)
	var learning: Array = _listen(view,"learning_requested")
	view.call("_learn","study:synthetic.manual","quote:1")
	assert_eq(learning.size(),1,"an actual pending view intent supplies the hold")
	view.call("_clear_mindlaw")
	view.call("_swap_mindlaws")
	assert_eq(view.get_draft_selection(),before["applied_selection"])
	assert_eq(previews.size(),0)
	for mode: String in ["legacy_read_only","pending_read_only","terminal_read_only","unavailable"]:
		var readonly: Dictionary = progression_fixture()
		readonly["mode"] = mode
		var held := _mount(readonly)
		var held_previews: Array = _listen(held,"preview_requested")
		await _settle()
		held.call("_clear_mindlaw")
		held.call("_swap_mindlaws")
		held.call("_choose_mindlaw",readonly["mindlaw_rows"][1])
		held.call("_choose_node",readonly["meridian"]["node_rows"][2])
		assert_eq(held.get_draft_selection(),readonly["applied_selection"],mode+" must keep the draft")
		assert_eq(held_previews.size(),0)
	assert_eq(source,before)
	assert_eq(view.get("_projection"),before)

func test_exclusive_branch_edit_preserves_other_and_unknown_nodes_for_parent_validation() -> void:
	var source: Dictionary = progression_fixture()
	var other: Dictionary = source["meridian"]["node_rows"][1].duplicate(true)
	other["node_id"] = "meridian.other.kept"
	other["exclusive_group"] = "another_branch"
	source["meridian"]["node_rows"].append(other)
	source["applied_selection"]["meridian_node_ids"].append("meridian.other.kept")
	source["applied_selection"]["meridian_node_ids"].append("meridian.unknown.kept")
	var before: Dictionary = source.duplicate(true)
	var view := _mount(source)
	var previews: Array = _listen(view,"preview_requested")
	var commits: Array = _listen(view,"profile_apply_requested")
	await _settle()
	view.call("_choose_node",source["meridian"]["node_rows"][2])
	assert_eq(previews.size(),1)
	assert_eq(previews[0]["selection"]["meridian_node_ids"],["meridian.other.kept","meridian.unknown.kept","meridian.qinghe.tongxing"])
	var refusal: Dictionary = preview_for(previews[0])
	refusal["status"] = "invalid"
	refusal["errors"] = [{"code":"selection","field_key":"meridian_node_ids","subject_id":"meridian.unknown.kept","message":"来源分支未知"}]
	view.receive_preview(refusal)
	view.call("_submit","apply")
	assert_eq(commits.size(),0,"local switching cannot authorize an invalid parent selection")
	assert_eq(view.get("_projection"),before)
	assert_eq(source,before)
