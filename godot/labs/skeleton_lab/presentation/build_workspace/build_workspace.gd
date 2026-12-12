class_name BuildWorkspaceView
extends Control
## A paused, local draft. Only parent responses can mark a save/apply committed.
signal preview_requested(request: Dictionary)
signal profile_save_requested(request: Dictionary)
signal profile_apply_requested(request: Dictionary)
signal profile_delete_requested(request: Dictionary)
signal learning_requested(request: Dictionary)
signal meridian_unlock_requested(request: Dictionary)
signal closed()

const DTO = preload("res://labs/skeleton_lab/presentation/build_workspace/build_workspace_dto.gd")
const UI = preload("res://assets/themes/jianghu_ui.gd")
const FONT = UI.BODY_FONT
const PLAYER = preload("res://labs/skeleton_lab/assets/qinghe_town_v3/actor_chen_yu.png")
const ART_ROOT := "res://assets/build_workspace_v1/"
const PAGES := ["行装", "武学", "人物"]
const MARTIAL := ["构筑", "心法", "经脉", "招式", "牌组"]
const INK := UI.INK
const IVORY := UI.TEXT
const JADE := UI.JADE
const GOLD := UI.BRASS

var _projection: Dictionary = {}
var _draft: Dictionary = {}
var _preview: Dictionary = {}
var _profile_id := ""
var _draft_name := ""
var _revision := 0
var _sequence := 0
var _preview_request := ""
var _pending_command: Dictionary = {}
var _page := 0
var _subpage := 0
var _selected_slot := ""
var _selected_instance := ""
var _selected_node := ""
var _selected_card := ""
var _filter := "全部"
var _mindlaw_role := "main"
var _diagnostic := ""
var _invalid := ""
var _shell: VBoxContainer
var _dialog: PanelContainer
var _name_edit: LineEdit
var _dialog_error: Label
var _detail_content: VBoxContainer
var _detail_scroll: ScrollContainer
var _instance_title: Label
var _instance_summary: Label
var _dialog_return_key := ""
var _focus_restore := ""
var _rebuild_pending := false
var _layout_generation := 0
var _navigation_restore_pending := false
var _reorder_backup: Array = []
var _held: Dictionary = {}
var _axis_held: Dictionary = {}
var _scrolls: Dictionary = {}
var _textures: Dictionary = {}
var _art_manifest: Dictionary = {}
var _context_body: VBoxContainer
var _context_kind := ""
var _selected_mindlaw := ""
var _selected_technique := ""
var _inspected_card := ""
var _selected_stack := ""
var _node_unlock_button: Button

func configure(context: Dictionary) -> void:
	_invalid = DTO.validate(context)
	if _invalid.is_empty():
		_projection = context.duplicate(true)
		_draft = _projection["applied_selection"].duplicate(true)
		_profile_id = _projection["applied_profile_id"]
		var profile: Dictionary = _row("profile_rows","profile_id",_profile_id)
		_draft_name = String(profile.get("name",""))
		_preview.clear()
		_pending_command.clear()
		_preview_request = ""
		_selected_slot = String(_projection["slot_rows"][0]["slot_id"]) if not _projection["slot_rows"].is_empty() else ""
	if is_node_ready():
		_queue_rebuild()

func _ready() -> void:
	set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	custom_minimum_size = Vector2(640, 360)
	mouse_filter = Control.MOUSE_FILTER_STOP
	add_theme_font_override("font", FONT)
	add_theme_color_override("font_color", IVORY)
	var shade := ColorRect.new()
	shade.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	shade.color = Color(UI.INK, 0.97)
	shade.mouse_filter = Control.MOUSE_FILTER_STOP
	add_child(shade)
	var margin := MarginContainer.new()
	margin.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
	for side: String in ["left","right"]:
		margin.add_theme_constant_override("margin_" + side, 10)
	for side: String in ["top","bottom"]:
		margin.add_theme_constant_override("margin_" + side, 8)
	add_child(margin)
	_shell = VBoxContainer.new()
	_shell.add_theme_constant_override("separation", 2)
	margin.add_child(_shell)
	if FileAccess.file_exists(ART_ROOT + "manifest.json"):
		var parsed: Variant = JSON.parse_string(FileAccess.get_file_as_string(ART_ROOT + "manifest.json"))
		if parsed is Dictionary:
			_art_manifest = parsed
	_rebuild()

func update_projection(context: Dictionary) -> void:
	var error: String = DTO.validate(context)
	if not error.is_empty():
		_diagnostic = "资料不可用：" + error
		_preview.clear()
		_queue_rebuild()
		return
	if not _projection.is_empty() and context["session_id"] != _projection["session_id"]:
		return
	_projection = context.duplicate(true)
	_preview.clear()
	_preview_request = ""
	_diagnostic = "资料已更新，草稿保留；请重新比较。"
	_queue_rebuild()

func receive_preview(response: Dictionary) -> void:
	if not DTO.validate(response, "Preview").is_empty() or _projection.is_empty():
		return
	if response["session_id"] != _projection["session_id"] or response["request_id"] != _preview_request \
			or response["draft_revision"] != _revision or response["base_binding"] != _projection["base_binding"] \
			or response["content_binding"] != _projection["content_binding"]:
		return
	_preview_request = ""
	_preview = response.duplicate(true)
	if response["status"] == "valid":
		_draft = response["resolved_selection"].duplicate(true)
	_diagnostic = "" if response["errors"].is_empty() else String(response["errors"][0]["message"])
	_queue_rebuild()

func receive_commit_result(result: Dictionary) -> void:
	if not DTO.validate(result, "Commit").is_empty() or _pending_command.is_empty():
		return
	if result["session_id"] != _projection["session_id"] or result["request_id"] != _pending_command["request_id"] \
			or result["draft_revision"] != _pending_command["draft_revision"]:
		return
	if result["projection"] != null and result["projection"]["session_id"] != _projection["session_id"]:
		return
	var kind: String = _pending_command["kind"]
	_pending_command.clear()
	_diagnostic = result["diagnostic"]
	if result["status"] in ["committed","no_change"]:
		_projection = result["projection"].duplicate(true)
		if kind == "save":
			_profile_id = result["profile_id"]
			var saved: Dictionary = _row("profile_rows","profile_id",_profile_id)
			if not saved.is_empty():
				_draft = saved["selection"].duplicate(true)
				_draft_name = saved["name"]
			_diagnostic = "方案已保存；应用配置另行确认。"
		elif kind == "apply":
			_draft = _projection["applied_selection"].duplicate(true)
			_profile_id = _projection["applied_profile_id"]
			_diagnostic = "配置已应用。"
		elif kind == "delete":
			_profile_id = ""
		_preview.clear()
		_hide_dialog()
	else:
		if is_instance_valid(_name_edit): _name_edit.editable = true
		if _dialog_error != null and is_instance_valid(_dialog_error):
			_dialog_error.text = _display_text(_diagnostic)
	_queue_rebuild()

func get_draft_selection() -> Dictionary:
	return _draft.duplicate(true)

func is_dirty() -> bool:
	if _projection.is_empty(): return false
	var named: Dictionary = _row("profile_rows","profile_id",_profile_id)
	return _draft != _projection["applied_selection"] or _draft_name != String(named.get("name",""))

func is_modal_open() -> bool:
	return visible and is_inside_tree() and not is_queued_for_deletion()

func focus_key() -> String:
	var owner: Control = get_viewport().gui_get_focus_owner() if is_inside_tree() else null
	return String(owner.get_meta("build_focus_key", "")) if owner != null and is_ancestor_of(owner) else ""

func capture_session() -> Dictionary:
	_capture_scrolls()
	return {"schema_version":1,"session_id":_projection.get("session_id",""),"base_binding":_projection.get("base_binding",""),"content_binding":_projection.get("content_binding",""),"profile_id":_profile_id,"name":_draft_name,"selection":_draft.duplicate(true),"draft_revision":_revision,"page":_page,"subpage":_subpage,"filter_id":_filter,"focus_key":focus_key(),"selected_slot_id":_selected_slot,"selected_instance_id":_selected_instance,"selected_node_id":_selected_node,"selected_occurrence_id":_selected_card,"scroll_anchors":_scrolls.duplicate(true),"dirty":is_dirty(),"reorder_state":_reorder_backup.duplicate(true)}

func restore_session(session: Dictionary) -> void:
	if _projection.is_empty() or session.get("session_id") != _projection["session_id"] \
			or not DTO.validate(session.get("selection"), "Selection").is_empty():
		return
	_draft = session["selection"].duplicate(true)
	_profile_id = String(session.get("profile_id",""))
	_draft_name = String(session.get("name",""))
	_revision = int(session.get("draft_revision",0))
	_page = clampi(int(session.get("page",0)),0,2)
	_subpage = clampi(int(session.get("subpage",0)),0,4)
	_filter = String(session.get("filter_id","全部"))
	_selected_slot = String(session.get("selected_slot_id",""))
	_selected_instance = String(session.get("selected_instance_id",""))
	_selected_node = String(session.get("selected_node_id",""))
	_selected_card = String(session.get("selected_occurrence_id",""))
	_focus_restore = String(session.get("focus_key",""))
	_scrolls = (session.get("scroll_anchors",{}) as Dictionary).duplicate(true)
	_navigation_restore_pending = true
	_preview.clear()
	_queue_rebuild(false)

func close_local() -> void:
	_held.clear()
	_axis_held.clear()
	_reorder_backup.clear()
	closed.emit()

func _header() -> Dictionary:
	_sequence += 1
	return {"schema_version":1,"session_id":_projection["session_id"],"request_id":String(_projection["session_id"])+":ui:"+str(_sequence),"draft_revision":_revision,"base_binding":_projection["base_binding"],"content_binding":_projection["content_binding"]}

func request_preview(edit: Variant = null) -> void:
	if _projection.is_empty() or not _invalid.is_empty() or not _pending_command.is_empty():
		return
	var request: Dictionary = _header()
	request["profile_id"] = _profile_id
	request["selection"] = _draft.duplicate(true)
	request["edit"] = edit
	_preview_request = request["request_id"]
	preview_requested.emit(request.duplicate(true))
	_queue_rebuild()

func _changed(edit: Variant = null) -> void:
	_revision += 1
	_preview.clear()
	request_preview(edit)

func _can_commit(action: String) -> bool:
	if _projection.is_empty() or not _invalid.is_empty() or _projection["mode"] != "ready" or not _pending_command.is_empty() \
			or not _reorder_backup.is_empty() or not _preview_request.is_empty():
		return false
	if not bool(_projection["actions"][action]["enabled"]):
		return false
	return not _preview.is_empty() and _preview["status"] == "valid" and bool(_preview["save" if action == "save_profile" else "apply"]["enabled"])

func _submit(kind: String) -> void:
	var action: String = "save_profile" if kind == "save" else "apply_selection"
	if not _can_commit(action):
		return
	var request: Dictionary = _header()
	request["profile_id"] = _profile_id
	request["selection"] = _draft.duplicate(true)
	if kind == "save":
		_draft_name = _name_edit.text if _name_edit != null and is_instance_valid(_name_edit) else _draft_name
		request["name"] = _draft_name
		if is_instance_valid(_name_edit): _name_edit.editable = false
	_pending_command = {"kind":kind,"request_id":request["request_id"],"draft_revision":_revision}
	if kind == "save": profile_save_requested.emit(request.duplicate(true))
	else: profile_apply_requested.emit(request.duplicate(true))
	_queue_rebuild()

func _queue_rebuild(capture_navigation: bool = true) -> void:
	if not is_node_ready() or _rebuild_pending:
		return
	if capture_navigation:
		_capture_scrolls()
		if _focus_restore.is_empty(): _focus_restore = focus_key()
	# Invalidate a previous tree's deferred restore before this rebuild runs.
	# Explicit restored anchors belong to the requested tree, not the old one.
	_layout_generation += 1
	_rebuild_pending = true
	call_deferred("_rebuild")

func _rebuild() -> void:
	_rebuild_pending = false
	_context_body = null
	_context_kind = ""
	_node_unlock_button = null
	if _shell == null or not is_inside_tree() or is_queued_for_deletion(): return
	for child: Node in _shell.get_children():
		_shell.remove_child(child)
		child.queue_free()
	var header: HBoxContainer = _hbox(_shell,4)
	_heading(header,"行者江湖").custom_minimum_size.x = 96
	for index: int in PAGES.size():
		_button(header,PAGES[index],"page:"+str(index),_switch_page.bind(index),Vector2(64,24),false,index==_page)
	var spacer := Control.new()
	spacer.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	header.add_child(spacer)
	_button(header,"返回 B","close",_request_close,Vector2(64,24))
	if not _invalid.is_empty() or _projection.is_empty():
		_label(_shell,"构筑资料不可用\n" + _invalid,14)
		return
	var body := HBoxContainer.new()
	body.size_flags_vertical = Control.SIZE_EXPAND_FILL
	body.add_theme_constant_override("separation",8)
	_shell.add_child(body)
	if _page == 0: _equipment_page(body)
	elif _page == 1: _martial_page(body)
	else: _character_page(body)
	var command: HBoxContainer = _hbox(_shell,6)
	var status: String = _diagnostic
	if status.is_empty(): status = "正在比较…" if not _preview_request.is_empty() else ("草稿未应用" if is_dirty() else "当前采用")
	var note: Label = _label(command,status,12)
	note.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	note.clip_text = true
	_button(command,"比较","compare",request_preview,Vector2(54,24),not _pending_command.is_empty())
	_button(command,"X 保存","save",_name_dialog,Vector2(64,24),not _can_commit("save_profile"))
	_button(command,"A 应用","apply",_submit.bind("apply"),Vector2(64,24),not _can_commit("apply_selection"))
	_label(_shell,"十字键 浏览   A 选择   Y 详情／移序   LB RB 翻页   LT RT 分类",11).custom_minimum_size.y = 14
	call_deferred("_restore_after_layout",_layout_generation)

func _equipment_page(body: Control) -> void:
	var left: PanelContainer = _panel(body,236)
	var paper_style := _style(UI.SURFACE,UI.LINE)
	paper_style.set_content_margin_all(1)
	left.add_theme_stylebox_override("panel",paper_style)
	var paper: HBoxContainer = _hbox(left,2)
	var first: VBoxContainer = _vbox(paper,2)
	first.custom_minimum_size.x = 34
	var center: VBoxContainer = _vbox(paper,4)
	center.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_heading(center,String(_projection["actor"]["label"])).horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	var portrait := TextureRect.new()
	var region := AtlasTexture.new()
	region.atlas = PLAYER
	region.region = Rect2(8,0,32,48)
	portrait.texture = region
	portrait.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	portrait.custom_minimum_size = Vector2(96,144)
	portrait.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	portrait.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	center.add_child(portrait)
	var slot: Dictionary = _row("slot_rows","slot_id",_selected_slot)
	_label(center,String(slot.get("label","选择部位")),12).horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	_button(center,"查看套装","sets",_set_detail,Vector2(100,24))
	_button(center,"卸下该部位","unequip",_unequip,Vector2(100,24),_selected_slot.is_empty() or not _editable())
	var second: VBoxContainer = _vbox(paper,2)
	second.custom_minimum_size.x = 34
	for value: Dictionary in _projection["slot_rows"]:
		var holder: Control = first if value["side"] == "left" else second
		var item: Dictionary = _row("instance_rows","instance_id",String(_draft["equipment_by_slot"].get(value["slot_id"],"")))
		var button: Button = _button(holder,"","slot:"+value["slot_id"],_select_slot.bind(value["slot_id"]),Vector2(32,32),false,value["slot_id"]==_selected_slot)
		button.icon = _icon(String(item.get("visual_key",value["visual_key"])))
		button.tooltip_text = _display_text(value["label"] + " · " + String(item.get("label","空")))
		button.set_meta("build_label",value["label"])
	var right: VBoxContainer = _vbox(body,1)
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var bag: VBoxContainer = _section(right,"行囊 · 装备 "+str(_projection["instance_rows"].size())+" 件")
	var filters: HBoxContainer = _hbox(bag,2)
	for text: String in ["全部","本部位","佩饰","典籍"]:
		_button(filters,text,"filter:"+text,_set_filter.bind(text),Vector2(58,20),false,_filter==text)
	var scroll: ScrollContainer = _scroll(bag,"inventory",104)
	var rows: Array = _filtered_instances()
	var manuals: Array = _projection["stack_rows"] if _filter == "典籍" else []
	if rows.is_empty() and manuals.is_empty():
		var empty: Label = _label(scroll,"暂无该类物品",12)
		empty.name = "InventoryEmptyState"
		empty.size_flags_horizontal = Control.SIZE_EXPAND_FILL
		empty.autowrap_mode = TextServer.AUTOWRAP_OFF
	else:
		var grid := GridContainer.new()
		grid.columns = 8
		grid.add_theme_constant_override("h_separation",3)
		grid.add_theme_constant_override("v_separation",3)
		scroll.add_child(grid)
		for value: Dictionary in rows:
			var button: Button = _button(grid,"","instance:"+value["instance_id"],_choose_instance.bind(value["instance_id"]),Vector2(36,36),false,value["instance_id"]==_selected_instance)
			button.icon = _icon(value["visual_key"])
			button.tooltip_text = _display_text(value["label"] + " " + value["variant_label"] + " " + value["distinguishing_label"])
			button.focus_entered.connect(_inspect_instance.bind(value["instance_id"]))
		for value: Dictionary in manuals:
			var button: Button = _button(grid,"","stack:"+value["definition_id"],_stack_detail.bind(value),Vector2(36,36))
			button.icon = _icon(value["visual_key"])
			button.tooltip_text = _display_text(value["label"]+" ×"+str(value["count"]))
			button.focus_entered.connect(_inspect_stack.bind(value["definition_id"]))
	var inspection: VBoxContainer = _section(right,"典籍" if _filter=="典籍" else "装备比较")
	var summary: VBoxContainer = _vbox(inspection,2)
	var selected: Dictionary = _row("instance_rows","instance_id",_selected_instance)
	_instance_title = _label(summary,String(selected.get("label","选择物品比较"))+" "+String(selected.get("variant_label","")),12)
	_instance_title.clip_text = true
	_instance_title.autowrap_mode = TextServer.AUTOWRAP_OFF
	_instance_summary = _label(summary,_instance_comparison(),12)
	_instance_summary.max_lines_visible = 2
	var tools: HBoxContainer = _hbox(summary,4)
	_button(tools,"Y 典籍详情" if _filter=="典籍" else "Y 词条详情","instance_details",_bag_detail,Vector2(106,24))
	_button(tools,"套装门槛","threshold_details",_set_detail,Vector2(90,24))

func _filtered_instances() -> Array:
	var rows: Array = []
	var slot: Dictionary = _row("slot_rows","slot_id",_selected_slot)
	for value: Dictionary in _projection["instance_rows"]:
		if _filter == "典籍": continue
		if _filter == "本部位" and not slot.get("compatible_instance_ids",[]).has(value["instance_id"]): continue
		if _filter == "佩饰" and value["category_id"] not in ["accessory","trinket","neck","ring","talisman"]: continue
		rows.append(value)
	return rows

func _select_slot(identity: String) -> void:
	_selected_slot = identity
	_filter = "本部位"
	_queue_rebuild()

func _set_filter(value: String) -> void:
	_filter = value
	_queue_rebuild()

func _inspect_instance(identity: String) -> void:
	_selected_instance = identity
	_selected_stack = ""
	var row: Dictionary = _row("instance_rows","instance_id",identity)
	if is_instance_valid(_instance_title):
		_instance_title.text = _display_text(String(row.get("label","选择物品比较"))+" "+String(row.get("variant_label",""))+" "+String(row.get("distinguishing_label","")))
	if is_instance_valid(_instance_summary): _instance_summary.text = _display_text(_instance_comparison())

func _inspect_stack(identity: String) -> void:
	_selected_stack = identity
	var row: Dictionary = _row("stack_rows","definition_id",identity)
	if row.is_empty(): return
	if is_instance_valid(_instance_title): _instance_title.text = _display_text(row["label"])
	if is_instance_valid(_instance_summary): _instance_summary.text = _display_text("持有 "+str(row["count"])+" · "+("可研习" if row["learn"]["enabled"] else "暂不可研习")+"\nY 查看条件与全文。")

func _bag_detail() -> void:
	var row: Dictionary = _row("stack_rows","definition_id",_selected_stack)
	if _filter=="典籍" and not row.is_empty(): _stack_detail(row)
	else: _instance_detail()

func _instance_comparison() -> String:
	if not _selected_instance.is_empty() and _draft["equipment_by_slot"].get(_selected_slot,"") != _selected_instance:
		return "A 加入草稿后比较 · Y 查看词条\n同名装备的词条可不同。"
	var line: String = _comparison_text(2)
	return line if not line.is_empty() else "当前装备 → 草稿预览\nA 选择具体物品；比较后应用。"

func _choose_instance(identity: String) -> void:
	_selected_instance = identity
	var slot: Dictionary = _row("slot_rows","slot_id",_selected_slot)
	var item: Dictionary = _row("instance_rows","instance_id",identity)
	if not _editable() or item.is_empty() or not item["choice"]["enabled"] \
			or not slot.get("compatible_instance_ids",[]).has(identity):
		_instance_detail()
		return
	_draft["equipment_by_slot"][_selected_slot] = identity
	_changed()

func _unequip() -> void:
	if _editable() and not _selected_slot.is_empty():
		_draft["equipment_by_slot"][_selected_slot] = ""
		_changed()

func _martial_page(body: Control) -> void:
	var stack: VBoxContainer = _vbox(body,4)
	stack.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var tabs: HBoxContainer = _hbox(stack,3)
	for index: int in MARTIAL.size():
		_button(tabs,MARTIAL[index],"martial:"+str(index),_switch_subpage.bind(index),Vector2(66,24),false,index==_subpage)
	var content: HBoxContainer = _hbox(stack,8)
	content.size_flags_vertical = Control.SIZE_EXPAND_FILL
	match _subpage:
		0: _profiles_page(content)
		1: _mindlaws_page(content)
		2: _meridian_page(content)
		3: _techniques_page(content)
		4: _deck_page(content)

func _profiles_page(body: Control) -> void:
	var catalogue: VBoxContainer = _section(body,"方案档",206)
	var list: VBoxContainer = _vbox(_scroll(catalogue,"profiles",180),4)
	list.custom_minimum_size.x = 190
	_button(list,"新建方案","profile:new",_new_profile,Vector2(190,28))
	for row: Dictionary in _projection["profile_rows"]:
		_button(list,row["name"]+(" · 采用" if row["matches_applied"] else ""),"profile:"+row["profile_id"],_load_profile.bind(row["profile_id"]),Vector2(190,30),false,row["profile_id"]==_profile_id)
	_label(catalogue,"保存范本与应用配置分开操作。",12)
	var info: VBoxContainer = _section(body,"当前编辑",0,true)
	var facts: VBoxContainer = _vbox(_scroll(info,"profile_context",0),5)
	facts.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	(facts.get_parent() as ScrollContainer).size_flags_vertical = Control.SIZE_EXPAND_FILL
	_source_heading(facts,"ui.profile",_draft_name if not _draft_name.is_empty() else "无名方案","草稿未应用" if is_dirty() else "当前配置")
	_selection_facts(facts)
	_fact(facts,"方案属性比较",_comparison_text(4),"比较后查看属性变化。")
	_fact(facts,"套装门槛",_threshold_summary(),"")
	_button(info,"删除选中范本","profile:delete",_delete_dialog,Vector2(180,26),_profile_id.is_empty() or not _action_enabled("delete_profile"))

func _new_profile() -> void:
	_profile_id = ""
	_draft_name = "方案 " + str(_projection["profile_rows"].size()+1)
	_changed()

func _load_profile(identity: String) -> void:
	var row: Dictionary = _row("profile_rows","profile_id",identity)
	if row.is_empty(): return
	_profile_id = identity
	_draft_name = row["name"]
	_draft = row["selection"].duplicate(true)
	_changed()

func _mindlaws_page(body: Control) -> void:
	var left: VBoxContainer = _section(body,"心法配置",206)
	_button(left,"主修 · "+_mindlaw_name(_draft["main_mindlaw_id"]),"mindlaw:main",_role.bind("main"),Vector2(190,28),false,_mindlaw_role=="main")
	_button(left,"辅修 · "+_mindlaw_name(_draft["sub_mindlaw_id"]),"mindlaw:sub",_role.bind("sub"),Vector2(190,28),false,_mindlaw_role=="sub")
	var tools: HBoxContainer = _hbox(left,4)
	_button(tools,"交换主辅","mindlaw:swap",_swap_mindlaws,Vector2(92,24),not _can_swap_mindlaws())
	_button(tools,"不主修" if _mindlaw_role=="main" else "不辅修","mindlaw:clear",_clear_mindlaw,Vector2(92,24),not _editable() or _draft[_mindlaw_role+"_mindlaw_id"].is_empty())
	var list: VBoxContainer = _vbox(_scroll(left,"mindlaws",116),3)
	for row: Dictionary in _projection["mindlaw_rows"]:
		var button: Button = _button(list,row["label"]+("" if row["learned"] else " · 未习得"),"mindlaw:"+row["mindlaw_id"],_choose_mindlaw.bind(row),Vector2(190,36),false,_draft[_mindlaw_role+"_mindlaw_id"]==row["mindlaw_id"])
		button.icon = _icon(row["visual_key"])
		button.focus_entered.connect(_inspect_mindlaw.bind(row["mindlaw_id"]))
	_context(body,"心法详解","mindlaw")
	if _row("mindlaw_rows","mindlaw_id",_selected_mindlaw).is_empty(): _selected_mindlaw = _draft["main_mindlaw_id"]
	_inspect_mindlaw(_selected_mindlaw)

func _role(value: String) -> void:
	_mindlaw_role = value
	_queue_rebuild()

func _choose_mindlaw(row: Dictionary) -> void:
	var choice: Dictionary = row["main_choice" if _mindlaw_role=="main" else "sub_choice"]
	if _editable() and row["learned"] and choice["enabled"]:
		var role_key: String = _mindlaw_role+"_mindlaw_id"
		var other_role: String = "sub" if _mindlaw_role=="main" else "main"
		var other_key: String = other_role+"_mindlaw_id"
		if _draft[role_key] == row["mindlaw_id"]: return
		if _draft[other_key] == row["mindlaw_id"]:
			if not _mindlaw_role_allowed(other_role,_draft[role_key]):
				_diagnostic = "原心法不能移入另一修习位置。"
				_queue_rebuild()
				return
			_draft[other_key] = _draft[role_key]
		_draft[role_key] = row["mindlaw_id"]
		_changed()
	else:
		_mindlaw_detail(row)

func _mindlaw_role_allowed(role: String, identity: String) -> bool:
	if identity.is_empty(): return true
	var row: Dictionary = _row("mindlaw_rows","mindlaw_id",identity)
	return not row.is_empty() and row["learned"] and row[role+"_choice"]["enabled"]

func _can_swap_mindlaws() -> bool:
	return _editable() and _draft["main_mindlaw_id"] != _draft["sub_mindlaw_id"] \
		and _mindlaw_role_allowed("main",_draft["sub_mindlaw_id"]) \
		and _mindlaw_role_allowed("sub",_draft["main_mindlaw_id"])

func _swap_mindlaws() -> void:
	if not _can_swap_mindlaws(): return
	var previous: String = _draft["main_mindlaw_id"]
	_draft["main_mindlaw_id"] = _draft["sub_mindlaw_id"]
	_draft["sub_mindlaw_id"] = previous
	_changed()

func _clear_mindlaw() -> void:
	var key: String = _mindlaw_role+"_mindlaw_id"
	if not _editable() or _draft[key].is_empty(): return
	_draft[key] = ""
	_changed()

func _mindlaw_detail(row: Dictionary, role: String = "") -> void:
	var chosen_role: String = _mindlaw_role if role.is_empty() else role
	var choice: Dictionary = row["main_choice" if chosen_role=="main" else "sub_choice"]
	_detail(row["label"],_effects_text(row["effect_rows"])+_infos_text(row["requirement_rows"])+_infos_text(row["budget_rows"])+choice["reason"])
	if not row["learned"] and not row["learning_action_id"].is_empty() and _action_enabled("learn"):
		_button(_detail_content,"研习典籍","learn:mindlaw",_learn.bind(row["learning_action_id"],row["quote_binding"]),Vector2(180,28))

func _meridian_page(body: Control) -> void:
	var atlas: VBoxContainer = _section(body,"经脉图谱",270)
	var graph := Control.new()
	graph.custom_minimum_size = Vector2(254,210)
	graph.size_flags_vertical = Control.SIZE_EXPAND_FILL
	atlas.add_child(graph)
	for edge: Dictionary in _projection["meridian"]["edge_rows"]:
		var from_row: Dictionary = _node_row(edge["from_node_id"])
		var to_row: Dictionary = _node_row(edge["to_node_id"])
		if from_row.is_empty() or to_row.is_empty(): continue
		var line := Line2D.new()
		line.width = 2
		line.default_color = GOLD.darkened(0.15)
		line.add_point(_node_position(from_row)+Vector2(17,17))
		line.add_point(_node_position(to_row)+Vector2(17,17))
		graph.add_child(line)
	for row: Dictionary in _projection["meridian"]["node_rows"]:
		var button: Button = _button(graph,"","node:"+row["node_id"],_choose_node.bind(row),Vector2(34,34),false,_draft["meridian_node_ids"].has(row["node_id"]))
		button.position = _node_position(row)
		button.icon = _icon(row["visual_key"])
		button.tooltip_text = _display_text(row["label"])
		button.focus_entered.connect(_inspect_node.bind(row["node_id"]))
		var caption: Label = _label(graph,row["label"],12)
		caption.position = button.position+Vector2(-15,36 if button.position.y<156 else -16)
		caption.size = Vector2(64,14)
		caption.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		caption.mouse_filter = Control.MOUSE_FILTER_IGNORE
	var info: VBoxContainer = _context(body,"分支详解","node")
	_node_unlock_button = _button(info,"研习经脉图","node:unlock",_unlock_selected_node,Vector2(160,26),true)
	if _selected_node.is_empty() and not _projection["meridian"]["node_rows"].is_empty(): _selected_node = _projection["meridian"]["node_rows"][0]["node_id"]
	_inspect_node(_selected_node)

func _node_position(row: Dictionary) -> Vector2:
	return Vector2(clampi(row["display_position"][0],4,216),clampi(row["display_position"][1],4,166))

func _node_row(identity: String) -> Dictionary:
	for row: Dictionary in _projection.get("meridian",{}).get("node_rows",[]):
		if row["node_id"] == identity: return row
	return {}

func _choose_node(row: Dictionary) -> void:
	_selected_node = row["node_id"]
	if _editable() and row["learned"] and row["choice"]["enabled"]:
		var chosen: Array = _draft["meridian_node_ids"].duplicate()
		if chosen.has(row["node_id"]): chosen.erase(row["node_id"])
		else:
			if not row["exclusive_group"].is_empty():
				for identity: String in _draft["meridian_node_ids"]:
					var previous: Dictionary = _node_row(identity)
					if not previous.is_empty() and previous["exclusive_group"] == row["exclusive_group"]:
						chosen.erase(identity)
			chosen.append(row["node_id"])
		_draft["meridian_node_ids"] = chosen
		_changed()
	else: _queue_rebuild()

func _unlock_node(row: Dictionary) -> void:
	if not _action_enabled("unlock_meridian") or not row["unlock"]["enabled"]: return
	var request: Dictionary = _header()
	request["node_id"] = row["node_id"]
	request["quote_binding"] = row["quote_binding"]
	_pending_command = {"kind":"unlock","request_id":request["request_id"],"draft_revision":_revision}
	meridian_unlock_requested.emit(request.duplicate(true))
	_queue_rebuild()

func _techniques_page(body: Control) -> void:
	var catalogue: VBoxContainer = _section(body,"招式典籍",206)
	var list: VBoxContainer = _vbox(_scroll(catalogue,"techniques",210),3)
	for row: Dictionary in _projection["technique_rows"]:
		var button: Button = _button(list,row["label"]+("" if row["learned"] else " · 未习得"),"technique:"+row["technique_id"],_technique_detail.bind(row),Vector2(190,36))
		button.icon = _icon(row["visual_key"])
		button.focus_entered.connect(_inspect_technique.bind(row["technique_id"]))
	_context(body,"招式详解","technique")
	if _row("technique_rows","technique_id",_selected_technique).is_empty() and not _projection["technique_rows"].is_empty(): _selected_technique = _projection["technique_rows"][0]["technique_id"]
	_inspect_technique(_selected_technique)

func _deck_page(body: Control) -> void:
	var catalogue: VBoxContainer = _section(body,"学得招式",164)
	var catalog: VBoxContainer = _vbox(_scroll(catalogue,"deck_catalog",194),3)
	for row: Dictionary in _projection["technique_rows"]:
		_button(catalog,row["label"],"add:"+row["technique_id"],_add_card.bind(row),Vector2(148,30),not row["placement"]["enabled"] or not _editable())
	var order: VBoxContainer = _section(body,"牌组编排 · "+str(_draft["cards"].size())+" 张",228)
	var grid := GridContainer.new()
	grid.columns = 2
	grid.add_theme_constant_override("h_separation",4)
	grid.add_theme_constant_override("v_separation",4)
	_scroll(order,"deck_cards",154).add_child(grid)
	for index: int in _draft["cards"].size():
		var card: Dictionary = _draft["cards"][index]
		var row: Dictionary = _row("technique_rows","technique_id",card["technique_id"])
		var button: Button = _button(grid,"","card:"+card["occurrence_id"],_card_detail.bind(card),Vector2(96,56),false,card["occurrence_id"]==_selected_card)
		var contents := VBoxContainer.new()
		contents.mouse_filter = Control.MOUSE_FILTER_IGNORE
		contents.set_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)
		contents.offset_top = 3
		contents.offset_bottom = -3
		contents.add_theme_constant_override("separation",1)
		button.add_child(contents)
		_glyph(contents,String(row.get("visual_key","")))
		var caption: Label = _label(contents,str(index+1)+" "+String(row.get("label",card["technique_id"])),12)
		caption.autowrap_mode = TextServer.AUTOWRAP_OFF
		caption.clip_text = true
		caption.horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
		caption.mouse_filter = Control.MOUSE_FILTER_IGNORE
		button.tooltip_text = _display_text(str(index+1)+" "+String(row.get("label",card["technique_id"])))
		button.focus_entered.connect(_focus_card.bind(card["occurrence_id"]))
	_label(order,"Y 拿起／移动\nA 放下 · B 取消" if not _reorder_backup.is_empty() else "首张普通招为开场核心\nY 调序，A 查看目标与条件",12)
	_context(body,"当前牌","card")
	if _inspected_card.is_empty() and not _draft["cards"].is_empty(): _inspected_card = _draft["cards"][0]["occurrence_id"]
	_inspect_card(_inspected_card)

func _add_card(row: Dictionary) -> void:
	if _editable() and row["placement"]["enabled"]:
		var target := ""
		for option: Dictionary in row["target_options"]:
			if option["enabled"]: target = option["option_id"]; break
		_changed({"kind":"add_card","technique_id":row["technique_id"],"target_option_id":target,"condition_option_ids":[]})

func _focus_card(identity: String) -> void:
	_inspected_card = identity
	if _reorder_backup.is_empty(): _selected_card = identity
	_inspect_card(identity)

func _character_page(body: Control) -> void:
	var identity: VBoxContainer = _section(body,"行者档案",166)
	_heading(identity,_projection["actor"]["label"]).horizontal_alignment = HORIZONTAL_ALIGNMENT_CENTER
	var portrait := TextureRect.new()
	var region := AtlasTexture.new()
	region.atlas = PLAYER
	region.region = Rect2(8,0,32,48)
	portrait.texture = region
	portrait.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	portrait.custom_minimum_size = Vector2(96,144)
	portrait.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	portrait.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	identity.add_child(portrait)
	_label(identity,_draft_name if not _draft_name.is_empty() else "未命名方案",12)
	_label(identity,"草稿未应用" if is_dirty() else "当前配置",12)
	var right: VBoxContainer = _vbox(body,6)
	right.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var top: HBoxContainer = _hbox(right,6)
	var current: VBoxContainer = _section(top,"当前属性",210)
	var current_facts: VBoxContainer = _vbox(_scroll(current,"character",96),3)
	current_facts.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	for row: Dictionary in _projection["actor"]["stat_rows"]: _label(current_facts,row["label"]+"  "+str(row["value"])+row["unit"],14)
	var compare: VBoxContainer = _section(top,"当前 → 草稿",0,true)
	_label(compare,_comparison_text(4) if not _comparison_text(4).is_empty() else "比较后查看变化。",12)
	var bottom: VBoxContainer = _section(right,"方案与效果",0,true)
	var facts: VBoxContainer = _vbox(_scroll(bottom,"character_sources",0),3)
	facts.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	(facts.get_parent() as ScrollContainer).size_flags_vertical = Control.SIZE_EXPAND_FILL
	_selection_facts(facts)
	if _preview_is_current(): _fact(facts,"预览效果来源",_effects_text(_preview["effect_sources"]),"")

func _comparison_text(limit: int) -> String:
	if not _preview_is_current(): return ""
	var lines := PackedStringArray()
	var changes: Array = []
	for row: Dictionary in _preview.get("stat_changes",[]):
		if row["delta"] != 0: changes.append(row)
	if changes.is_empty(): return "无属性变化" if not _preview.is_empty() and _preview.get("status") == "valid" else ""
	# Show a gain and a cost before additional same-sign changes, using supplied deltas.
	var visible: Array = []
	for sign_value: int in [1,-1]:
		for row: Dictionary in changes:
			if (sign_value==1 and row["delta"]>0) or (sign_value==-1 and row["delta"]<0):
				visible.append(row)
				break
	for row: Dictionary in changes:
		if not visible.has(row): visible.append(row)
	for index: int in mini(maxi(1,limit),visible.size()):
		lines.append(_change_text(visible[index]))
	if visible.size() > lines.size(): lines[lines.size()-1] += " · 另 "+str(visible.size()-lines.size())+" 项，Y 详情"
	return "\n".join(lines)

func _set_detail() -> void:
	var lines := PackedStringArray()
	var rows: Array = _preview.get("set_threshold_changes",[]) if _preview_is_current() else []
	for row: Dictionary in rows:
		lines.append(row["label"]+"  "+str(row["before_parts"])+" → "+str(row["after_parts"])+" 件")
		for threshold: Dictionary in row["thresholds"]:
			lines.append(str(threshold["required_parts"])+" 件 · "+("生效" if threshold["after_active"] else "未生效")+"\n"+_effects_text(threshold["effect_rows"]))
	_detail("套装与取舍","\n".join(lines) if not lines.is_empty() else "选择装备并比较，查看套装门槛与效果。")

func _instance_detail() -> void:
	var row: Dictionary = _row("instance_rows","instance_id",_selected_instance)
	if row.is_empty(): _detail("物品详情","先选择具体物品实例。")
	else: _detail(row["label"],row["variant_label"]+" · "+row["distinguishing_label"]+"\n"+row["source_summary"]+"\n当前 → 草稿\n"+_comparison_text(128)+"\n"+_infos_text(row["requirement_rows"])+_effects_text(row["affix_rows"])+"\n"+row["choice"]["reason"])

func _stack_detail(row: Dictionary) -> void:
	var copy: String = "持有 "+str(row["count"])+"\n"+row["learn"]["reason"]
	if row["definition_id"] == "item.manual.zhuifeng_zong":
		# Read the already supplied current technique; no catalog, rule or
		# learning authority belongs to this paused detail view.
		var technique := _row("technique_rows","technique_id","skill.lightness.zhuifeng_zong")
		if not technique.is_empty():
			var lines := PackedStringArray()
			for effect: Dictionary in technique["effect_rows"]:
				if effect["effect_id"] == "skill.lightness.zhuifeng_zong:authored_link":
					lines.append(effect["label"]+" · "+effect["description"])
			for stat: Dictionary in technique["stat_rows"]:
				if stat["key"] == "qi_cost": lines.append("内息消耗 "+str(stat["value"]))
			lines.append("持有 "+str(row["count"]))
			lines.append(_infos_text(technique["requirement_rows"]).strip_edges())
			lines.append("研习后须加入有序牌组并应用；开战理招时准备该牌后才能出招。")
			if not String(row["learn"]["reason"]).is_empty(): lines.append(row["learn"]["reason"])
			copy = "\n".join(lines)
	_detail(row["label"],copy)
	if row["learn"]["enabled"] and _action_enabled("learn"):
		_button(_detail_content,"参悟典籍","learn:"+row["definition_id"],_learn.bind(row["learning_action_id"],row["quote_binding"]),Vector2(180,28))

func _learn(action: String, binding: String) -> void:
	if not _action_enabled("learn") or action.is_empty(): return
	var request: Dictionary = _header()
	request["source_action_id"] = action
	request["quote_binding"] = binding
	_pending_command = {"kind":"learn","request_id":request["request_id"],"draft_revision":_revision}
	learning_requested.emit(request.duplicate(true))
	_queue_rebuild()

func _technique_detail(row: Dictionary) -> void:
	_detail(row["label"],_technique_detail_text(row)+"\n"+_infos_text(row["requirement_rows"])+row["placement"]["reason"])
	if not row["learned"] and not row["learning_action_id"].is_empty() and _action_enabled("learn"):
		_button(_detail_content,"研习典籍","learn:technique",_learn.bind(row["learning_action_id"],row["quote_binding"]),Vector2(180,28))
	_button(_detail_content,"完整参数与来源","detail:sources",_technique_source_detail.bind(row),Vector2(180,26))

func _card_detail(card: Dictionary) -> void:
	if not _reorder_backup.is_empty(): _finish_reorder(true); return
	_selected_card = card["occurrence_id"]
	var row: Dictionary = _row("technique_rows","technique_id",card["technique_id"])
	var text: String = _technique_detail_text(row)+"\n"
	if _has_named_option(row.get("target_options",[])) or not String(card["target_option_id"]).is_empty():
		text += "目标选择\n"+_option_name(row.get("target_options",[]),card["target_option_id"],"无需选择目标")+"\n"
	var conditions := PackedStringArray()
	for identity: String in card["condition_option_ids"]: conditions.append(_option_name(row.get("condition_options",[]),identity,""))
	if not row.get("condition_options",[]).is_empty() or not conditions.is_empty():
		text += "出手条件\n"+("、".join(conditions) if not conditions.is_empty() else "无额外条件")
	_detail(String(row.get("label",card["technique_id"])),text)
	var box: Control = _detail_content
	_button(box,"移除此牌","card:remove",_remove_card.bind(card["occurrence_id"]),Vector2(180,26),not _editable())
	_button(box,"完整参数与来源","detail:sources",_technique_source_detail.bind(row),Vector2(180,26))
	if _has_named_option(row.get("target_options",[])):
		for option: Dictionary in row.get("target_options",[]):
			var label: String = option["label"] if not String(option["label"]).is_empty() else "默认"
			_button(box,"目标 · "+label,"policy:"+option["option_id"],_card_option.bind(card["occurrence_id"],option["option_id"],false),Vector2(260,24),not option["enabled"] or not _editable())
	for option: Dictionary in row.get("condition_options",[]):
		_button(box,"条件 · "+option["label"],"condition:"+option["option_id"],_card_option.bind(card["occurrence_id"],option["option_id"],true),Vector2(260,24),not option["enabled"] or not _editable())

## Empty target ID is the admitted default, not a selectable policy by itself.
## Keep it alongside real alternatives; never change the projection or draft.
func _has_named_option(options: Array) -> bool:
	for option: Dictionary in options:
		if not String(option["option_id"]).is_empty(): return true
	return false

func _technique_detail_text(row: Dictionary) -> String:
	var identity: String = row.get("technique_id", "")
	var heading := "草稿出手" if not _accepted_technique_change(identity).is_empty() else "当前招式"
	return _effects_summary(_shown_technique_effects(row))+"\n\n"+heading+"\n" \
		+_technique_summary(_shown_technique_stats(row),row.get("category_id",""))+"\n"+_technique_preview_text(identity)

func _technique_source_detail(row: Dictionary) -> void:
	var change: Dictionary = _accepted_technique_change(row.get("technique_id",""))
	var text: String = "当前配置参数\n"+_stats_text(row.get("stat_rows",[]))+"\n"+_effects_text(row.get("effect_rows",[]))
	if not change.is_empty():
		var changes: String = _stat_changes_text(change["stat_changes"])
		if not changes.is_empty(): text += "\n当前 → 草稿\n"+changes+"\n"
		text += "\n草稿完整来源\n"+_effects_text(change["effect_sources"])
	_detail(String(row.get("label","招式"))+" · 参数与来源",text+"\n"+_infos_text(row.get("requirement_rows",[])))

func _shown_technique_stats(row: Dictionary) -> Array:
	var result: Array = row.get("stat_rows",[]).duplicate(true)
	var change: Dictionary = _accepted_technique_change(row.get("technique_id",""))
	for update: Dictionary in change.get("stat_changes",[]):
		var found := false
		for stat: Dictionary in result:
			if stat["key"] == update["key"]:
				stat["value"] = update["after"]; found = true; break
		if not found: result.append({"key":update["key"],"label":update["label"],"unit":update["unit"],"value":update["after"]})
	return result

func _shown_technique_effects(row: Dictionary) -> Array:
	var change: Dictionary = _accepted_technique_change(row.get("technique_id",""))
	if change.is_empty(): return row.get("effect_rows",[])
	# Authored effects remain; draft source rows replace matching effects and
	# retired current-build modifiers do not leak into the accepted draft.
	var effects: Array = []
	for effect: Dictionary in row.get("effect_rows",[]):
		if effect["source_kind"] == "technique": effects.append(effect)
	for effect: Dictionary in change["effect_sources"]:
		for index: int in range(effects.size()-1,-1,-1):
			if effects[index]["effect_id"] == effect["effect_id"]: effects.remove_at(index)
		effects.append(effect)
	return effects

func _remove_card(identity: String) -> void:
	if not _editable(): return
	_hide_dialog()
	_changed({"kind":"remove_card","occurrence_id":identity})

func _card_option(identity: String, option: String, condition: bool) -> void:
	if not _editable(): return
	for card: Dictionary in _draft["cards"]:
		if card["occurrence_id"] != identity: continue
		if condition:
			if card["condition_option_ids"].has(option): card["condition_option_ids"].erase(option)
			else: card["condition_option_ids"].append(option)
		else: card["target_option_id"] = option
	_hide_dialog()
	_changed()

func _editable() -> bool:
	return not _projection.is_empty() and _invalid.is_empty() and _projection["mode"] == "ready" and _pending_command.is_empty() and _reorder_backup.is_empty() and _preview_request.is_empty()

func _action_enabled(action: String) -> bool:
	return _editable() and _projection["actions"][action]["enabled"]

func _row(array_key: String, id_key: String, identity: String) -> Dictionary:
	for row: Dictionary in _projection.get(array_key,[]):
		if row[id_key] == identity: return row
	return {}

func _mindlaw_name(identity: String) -> String:
	return String(_row("mindlaw_rows","mindlaw_id",identity).get("label","未配置"))

func _infos_text(rows: Array) -> String:
	var lines := PackedStringArray()
	for row: Dictionary in rows: lines.append(row["label"]+" "+row["value"]+" "+row["detail"])
	return "\n".join(lines)+("\n" if not lines.is_empty() else "")

func _effects_text(rows: Array) -> String:
	var lines := PackedStringArray()
	var availability := {"supported":"可用","unmapped":"尚未开放","unsupported":"不可用"}
	for row: Dictionary in rows: lines.append(row["label"]+" · "+row["description"]+"\n"+row["condition_label"]+" "+row["budget_label"]+"〔"+availability[row["support_status"]]+"〕")
	return "\n".join(lines)+("\n" if not lines.is_empty() else "")

func _switch_page(index: int) -> void:
	if not _reorder_backup.is_empty(): return
	_page = index
	_queue_rebuild()

func _switch_subpage(index: int) -> void:
	if not _reorder_backup.is_empty(): return
	_subpage = index
	_queue_rebuild()

func _detail(title: String, text: String) -> void:
	var box: VBoxContainer = _dialog_box(title)
	_button(box,"↑↓ 阅读正文 · A 前往操作","detail:read",_focus_detail_actions,Vector2(360,24))
	_detail_scroll = _scroll(box,"detail",168)
	_detail_content = _vbox(_detail_scroll,4)
	_detail_content.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var label: Label = _label(_detail_content,text,12)
	label.custom_minimum_size.x = 462
	_button(box,"返回 B","dialog:back",_hide_dialog,Vector2(100,26))

func _focus_detail_actions() -> void:
	if not is_instance_valid(_detail_content): return
	for control: Control in _focus_candidates():
		if _detail_content.is_ancestor_of(control):
			_focus(String(control.get_meta("build_focus_key","")))
			return
	_focus("dialog:back")

func _name_dialog() -> void:
	if not _can_commit("save_profile"): return
	var box: VBoxContainer = _dialog_box("保存方案 · 不自动应用")
	_name_edit = LineEdit.new()
	_name_edit.text = _draft_name if not _draft_name.is_empty() else "方案 " + str(_projection["profile_rows"].size()+1)
	_name_edit.max_length = 32
	_name_edit.add_theme_font_override("font",FONT)
	_name_edit.add_theme_font_size_override("font_size",14)
	_name_edit.set_meta("build_focus_key","name:text")
	_name_edit.text_changed.connect(_name_changed)
	box.add_child(_name_edit)
	_dialog_error = _label(box,"方向键选字；也可使用键盘／输入法。",12)
	var words := GridContainer.new()
	words.columns = 6
	box.add_child(words)
	for word: String in ["清风","铁衣","行气","护体","青竹","游侠","一","二","三","四","空格","退格"]:
		_button(words,word,"name:word:"+word,_name_word.bind(word),Vector2(72,28))
	var commands: HBoxContainer = _hbox(box,8)
	_button(commands,"A 确认保存","name:save",_submit.bind("save"),Vector2(150,28))
	_button(commands,"B 返回","name:cancel",_hide_dialog,Vector2(100,28))
	call_deferred("_focus", "name:save")

func _name_word(word: String) -> void:
	if _name_edit == null or not _pending_command.is_empty(): return
	if word == "退格": _name_edit.text = _name_edit.text.left(-1)
	elif word == "空格": _name_edit.text += " "
	else: _name_edit.text += word
	_draft_name = _name_edit.text

func _name_changed(value: String) -> void:
	_draft_name = value

func _delete_dialog() -> void:
	if _profile_id.is_empty() or not _action_enabled("delete_profile"): return
	var box: VBoxContainer = _dialog_box("删除选中范本？")
	_label(box,"仅删除这个方案；保留当前装备与武学配置。",12)
	_button(box,"确认删除","delete:yes",_delete_profile,Vector2(160,30))
	_button(box,"返回","delete:no",_hide_dialog,Vector2(160,30))

func _delete_profile() -> void:
	if _profile_id.is_empty() or not _action_enabled("delete_profile"): return
	var request: Dictionary = _header()
	request["profile_id"] = _profile_id
	_pending_command = {"kind":"delete","request_id":request["request_id"],"draft_revision":_revision}
	profile_delete_requested.emit(request.duplicate(true))
	_queue_rebuild()

func _request_close() -> void:
	if not _pending_command.is_empty(): return
	if not is_dirty(): close_local(); return
	var box: VBoxContainer = _dialog_box("保留编辑还是放弃草稿？")
	_button(box,"继续编辑","discard:no",_hide_dialog,Vector2(180,30))
	_button(box,"放弃草稿并返回","discard:yes",close_local,Vector2(180,30))

func _dialog_box(title: String) -> VBoxContainer:
	if _dialog != null and is_instance_valid(_dialog):
		remove_child(_dialog)
		_dialog.queue_free()
	else: _dialog_return_key = focus_key()
	_dialog = PanelContainer.new()
	_dialog.position = Vector2(68,42)
	_dialog.size = Vector2(504,276)
	_dialog.z_index = 30
	_dialog.mouse_filter = Control.MOUSE_FILTER_STOP
	_dialog.add_theme_stylebox_override("panel",_style(UI.RAISED,GOLD,2))
	add_child(_dialog)
	var box: VBoxContainer = _vbox(_dialog,6)
	_heading(box,title)
	_name_edit = null
	_dialog_error = null
	_detail_content = null
	_detail_scroll = null
	call_deferred("_focus_dialog")
	return box

func _hide_dialog() -> void:
	if _dialog == null or not is_instance_valid(_dialog): return
	remove_child(_dialog)
	_dialog.queue_free()
	_dialog = null
	_name_edit = null
	_dialog_error = null
	_detail_content = null
	_detail_scroll = null
	call_deferred("_focus",_dialog_return_key)

func _input(event: InputEvent) -> void:
	if is_modal_open() and not get_viewport().is_input_handled(): handle_modal_input(event)

## OS focus recovery clears edge latches without touching draft/dialog/pending state.
func reset_input_latches() -> void:
	_held.clear()
	_axis_held.clear()

func handle_modal_input(event: InputEvent) -> bool:
	if not is_modal_open(): return false
	if event is InputEventKey and _name_edit != null and get_viewport().gui_get_focus_owner() == _name_edit \
			and not event.is_action("ui_cancel") and not event.is_action("ui_accept"):
		return false
	if event is InputEventJoypadButton:
		var button_event := event as InputEventJoypadButton
		var key: String = str(button_event.device)+":"+str(button_event.button_index)
		if not button_event.pressed: _held.erase(key); return false
		if _held.has(key): get_viewport().set_input_as_handled(); return true
		_held[key] = true
		match button_event.button_index:
			JOY_BUTTON_A:
				_accept()
				return _handled()
			JOY_BUTTON_B:
				_cancel()
				return _handled()
			JOY_BUTTON_X:
				if _dialog == null: _name_dialog()
				return _handled()
			JOY_BUTTON_Y:
				if _dialog == null: _y_action()
				return _handled()
			JOY_BUTTON_LEFT_SHOULDER:
				if _dialog == null: _switch_page(posmod(_page-1,3))
				return _handled()
			JOY_BUTTON_RIGHT_SHOULDER:
				if _dialog == null: _switch_page(posmod(_page+1,3))
				return _handled()
	if event is InputEventJoypadMotion:
		var motion := event as InputEventJoypadMotion
		var key: String = str(motion.device)+":"+str(motion.axis)
		if absf(motion.axis_value) < 0.35: _axis_held.erase(key); return false
		if absf(motion.axis_value) < 0.65 or _axis_held.has(key): return false
		_axis_held[key] = true
		if motion.axis == JOY_AXIS_LEFT_X: _direction(Vector2.RIGHT if motion.axis_value>0 else Vector2.LEFT); return _handled()
		if motion.axis == JOY_AXIS_LEFT_Y: _direction(Vector2.DOWN if motion.axis_value>0 else Vector2.UP); return _handled()
		if _dialog == null and motion.axis in [JOY_AXIS_TRIGGER_LEFT,JOY_AXIS_TRIGGER_RIGHT]:
			var step: int = -1 if motion.axis==JOY_AXIS_TRIGGER_LEFT else 1
			if _page==1: _switch_subpage(posmod(_subpage+step,5))
			else: _set_filter(["全部","本部位","佩饰","典籍"][posmod(["全部","本部位","佩饰","典籍"].find(_filter)+step,4)])
			return _handled()
	if event.is_echo(): return false
	if event.is_action_pressed("ui_cancel"): _cancel(); return _handled()
	if event.is_action_pressed("ui_accept"): _accept(); return _handled()
	for pair: Array in [["ui_left",Vector2.LEFT],["ui_right",Vector2.RIGHT],["ui_up",Vector2.UP],["ui_down",Vector2.DOWN]]:
		if event.is_action_pressed(pair[0]): _direction(pair[1]); return _handled()
	if event is InputEventKey and event.pressed and _dialog == null:
		if event.keycode == KEY_X: _name_dialog(); return _handled()
		if event.keycode == KEY_Y: _y_action(); return _handled()
	return false

func _handled() -> bool:
	get_viewport().set_input_as_handled()
	return true

func _accept() -> void:
	if not _reorder_backup.is_empty(): _finish_reorder(true); return
	var owner := get_viewport().gui_get_focus_owner() as Button
	if owner != null and _in_scope(owner) and not owner.disabled: owner.pressed.emit()

func _cancel() -> void:
	if not _pending_command.is_empty(): return
	if not _reorder_backup.is_empty(): _finish_reorder(false)
	elif _dialog != null: _hide_dialog()
	else: _request_close()

func _y_action() -> void:
	var key: String = focus_key()
	if key.begins_with("card:") and _editable() and _preview_request.is_empty():
		_selected_card = key.substr(5)
		_reorder_backup = _draft["cards"].duplicate(true)
		_queue_rebuild()
	elif key.begins_with("node:"):
		var row: Dictionary = _node_row(key.substr(5))
		if not row.is_empty(): _detail(row["label"],_infos_text(row["prerequisite_rows"])+_infos_text(row["cost_rows"])+_effects_text(row["effect_rows"]))
	elif key.begins_with("mindlaw:"):
		var identity: String = key.substr(8)
		var role: String = identity if identity in ["main","sub"] else _mindlaw_role
		if identity in ["main","sub","clear","swap"]: identity = _draft[role+"_mindlaw_id"]
		var row: Dictionary = _row("mindlaw_rows","mindlaw_id",identity)
		if not row.is_empty(): _mindlaw_detail(row,role)
	elif key.begins_with("technique:"):
		var row: Dictionary = _row("technique_rows","technique_id",key.substr(10))
		if not row.is_empty(): _technique_detail(row)
	elif key.begins_with("stack:"):
		var row: Dictionary = _row("stack_rows","definition_id",key.substr(6))
		if not row.is_empty(): _stack_detail(row)
	elif _page == 2 or (_page==1 and _subpage==0):
		_character_detail()
	else: _instance_detail()

func _finish_reorder(accept: bool) -> void:
	if not accept: _draft["cards"] = _reorder_backup.duplicate(true)
	_reorder_backup.clear()
	if accept: _changed()
	else: _queue_rebuild()

func _direction(direction: Vector2) -> void:
	if _dialog != null and focus_key() == "detail:read" and is_instance_valid(_detail_scroll) and direction.y != 0:
		_detail_scroll.scroll_vertical += -48 if direction.y < 0 else 48
		return
	if not _reorder_backup.is_empty():
		var index := -1
		for at: int in _draft["cards"].size():
			if _draft["cards"][at]["occurrence_id"] == _selected_card: index = at
		var target: int = clampi(index+(-1 if direction.x<0 or direction.y<0 else 1),0,_draft["cards"].size()-1)
		if index>=0 and target!=index:
			var card: Dictionary = _draft["cards"].pop_at(index)
			_draft["cards"].insert(target,card)
			_focus_restore = "card:"+_selected_card
			_queue_rebuild()
		return
	var current: Control = get_viewport().gui_get_focus_owner()
	var candidates: Array[Control] = _focus_candidates()
	if candidates.is_empty(): return
	if current == null or not _in_scope(current): candidates[0].grab_focus(); return
	var origin: Vector2 = current.get_global_rect().get_center()
	var winner: Control = null
	var best: float = INF
	for candidate: Control in candidates:
		if candidate == current: continue
		var delta: Vector2 = candidate.get_global_rect().get_center()-origin
		var forward: float = delta.dot(direction)
		if forward <= 1: continue
		var cross: float = absf(delta.cross(direction))
		var score: float = forward+cross*3.0
		if score<best: best=score; winner=candidate
	if winner != null: winner.grab_focus(); _reveal(winner)

func _focus_candidates() -> Array[Control]:
	var result: Array[Control] = []
	var scope: Node = _dialog if _dialog != null else _shell
	for node: Node in scope.find_children("*","Control",true,false):
		var control := node as Control
		if control.is_visible_in_tree() and control.focus_mode != Control.FOCUS_NONE and control.has_meta("build_focus_key"):
			result.append(control)
	return result

func _in_scope(control: Control) -> bool:
	return control != null and control.is_visible_in_tree() and (_dialog.is_ancestor_of(control) if _dialog != null else _shell.is_ancestor_of(control))

func _focus(key: String) -> void:
	if not is_modal_open(): return
	for control: Control in _focus_candidates():
		if control.get_meta("build_focus_key") == key: control.grab_focus(); _reveal(control); return

func _focus_dialog() -> void:
	var candidates: Array[Control] = _focus_candidates()
	if not candidates.is_empty(): candidates[0].grab_focus()

func _restore_after_layout(generation: int) -> void:
	if generation != _layout_generation or _rebuild_pending or not is_modal_open(): return
	for node: Node in _shell.find_children("*","ScrollContainer",true,false):
		var scroll := node as ScrollContainer
		scroll.scroll_vertical = int(_scrolls.get(scroll.get_meta("build_scroll_key",""),0))
	_navigation_restore_pending = false
	if _dialog != null: return
	var target: String = _focus_restore
	_focus_restore = ""
	_focus(target if not target.is_empty() else "page:"+str(_page))
	if focus_key().is_empty(): _focus("page:"+str(_page))

func _capture_scrolls() -> void:
	if _shell == null or _navigation_restore_pending: return
	var scopes: Array[Node] = [_shell]
	if is_instance_valid(_dialog): scopes.append(_dialog)
	for scope: Node in scopes:
		for node: Node in scope.find_children("*","ScrollContainer",true,false):
			var scroll := node as ScrollContainer
			_scrolls[scroll.get_meta("build_scroll_key","")] = scroll.scroll_vertical

func _reveal(control: Control) -> void:
	var ancestor: Node = control.get_parent()
	while ancestor != null and ancestor != self:
		if ancestor is ScrollContainer: (ancestor as ScrollContainer).ensure_control_visible(control)
		ancestor = ancestor.get_parent()

func _notification(what: int) -> void:
	if what == NOTIFICATION_APPLICATION_FOCUS_OUT:
		_held.clear()
		_axis_held.clear()

func _section(parent: Node, title: String, width: int = 0, expand: bool = false) -> VBoxContainer:
	var panel: PanelContainer = _panel(parent,width)
	panel.size_flags_vertical = Control.SIZE_EXPAND_FILL
	if expand: panel.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	var box: VBoxContainer = _vbox(panel,3)
	var heading: Label = _label(box,title,12)
	heading.add_theme_font_override("font",UI.TITLE_FONT)
	heading.add_theme_color_override("font_color",UI.BRASS)
	var rule := ColorRect.new()
	rule.custom_minimum_size.y = 1
	rule.color = GOLD.darkened(0.4)
	rule.mouse_filter = Control.MOUSE_FILTER_IGNORE
	box.add_child(rule)
	return box

func _character_detail() -> void:
	var text: String = _stats_text(_projection["actor"]["stat_rows"])+"\n当前 → 草稿\n"+_comparison_text(128)
	text += "\n主修  "+_mindlaw_name(_draft["main_mindlaw_id"])+"\n辅修  "+_mindlaw_name(_draft["sub_mindlaw_id"])
	if _preview_is_current(): text += "\n"+_effects_text(_preview["effect_sources"])
	_detail("人物与方案",text)

func _glyph(parent: Node, key: String) -> TextureRect:
	var glyph := TextureRect.new()
	glyph.texture = _icon(key)
	glyph.custom_minimum_size = Vector2(32,32)
	glyph.expand_mode = TextureRect.EXPAND_IGNORE_SIZE
	glyph.stretch_mode = TextureRect.STRETCH_KEEP_ASPECT_CENTERED
	glyph.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	glyph.mouse_filter = Control.MOUSE_FILTER_IGNORE
	parent.add_child(glyph)
	return glyph

func _source_heading(parent: Node, icon_key: String, title: String, subtitle: String = "") -> void:
	var row: HBoxContainer = _hbox(parent,6)
	_glyph(row,icon_key)
	var labels: VBoxContainer = _vbox(row,2)
	labels.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_heading(labels,title)
	if not subtitle.is_empty(): _label(labels,subtitle,12)

func _fact(parent: Node, title: String, value: String, empty: String = "") -> void:
	if value.is_empty() and empty.is_empty(): return
	var label: Label = _label(parent,title,12)
	label.add_theme_color_override("font_color",JADE)
	_label(parent,value if not value.is_empty() else empty,12)

func _context(parent: Node, title: String, kind: String) -> VBoxContainer:
	var section: VBoxContainer = _section(parent,title,0,true)
	var scroll: ScrollContainer = _scroll(section,"context:"+kind,0)
	scroll.size_flags_vertical = Control.SIZE_EXPAND_FILL
	_context_body = _vbox(scroll,4)
	_context_body.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	_context_kind = kind
	return section

func _clear_context(kind: String) -> bool:
	if _context_kind != kind or not is_instance_valid(_context_body): return false
	for child: Node in _context_body.get_children():
		_context_body.remove_child(child)
		child.queue_free()
	return true

func _inspect_mindlaw(identity: String) -> void:
	_selected_mindlaw = identity
	if not _clear_context("mindlaw"): return
	var row: Dictionary = _row("mindlaw_rows","mindlaw_id",identity)
	if row.is_empty(): _label(_context_body,"选择心法查看效果与次数。",12); return
	_source_heading(_context_body,row["visual_key"],row["label"],"已习得" if row["learned"] else "未习得")
	_fact(_context_body,"心法效果",_effects_text(row["effect_rows"]),"暂无效果说明。")
	_fact(_context_body,"条件与次数",_infos_text(row["budget_rows"]),"")
	_fact(_context_body,"研习要求",_infos_text(row["requirement_rows"]),"")
	var role_key: String = "main_mindlaw_id" if _mindlaw_role=="main" else "sub_mindlaw_id"
	_fact(_context_body,"主修选择" if _mindlaw_role=="main" else "辅修选择",_mindlaw_name(_projection["applied_selection"][role_key])+" → "+_mindlaw_name(_draft[role_key]))
	_fact(_context_body,"方案属性比较",_comparison_text(3),"")
	_label(_context_body,"A 加入方案 · Y 完整详情",12)

func _inspect_technique(identity: String) -> void:
	_selected_technique = identity
	if not _clear_context("technique"): return
	var row: Dictionary = _row("technique_rows","technique_id",identity)
	if row.is_empty(): _label(_context_body,"选择招式查看出手效果。",12); return
	_source_heading(_context_body,row["visual_key"],row["label"],"已习得" if row["learned"] else "未习得")
	_render_technique_preview(_context_body,identity)
	_fact(_context_body,"出手",_technique_summary(_shown_technique_stats(row),row["category_id"]),"暂无参数说明。")
	_fact(_context_body,"效果",_effects_summary(_shown_technique_effects(row)),"暂无效果说明。")
	_fact(_context_body,"研习要求",_infos_text(row["requirement_rows"]),"")
	var copies := 0
	for card: Dictionary in _draft["cards"]:
		if card["technique_id"] == identity: copies += 1
	_fact(_context_body,"当前草稿牌组",str(copies)+" 张")
	if not row["placement"]["reason"].is_empty(): _label(_context_body,row["placement"]["reason"],12)
	_label(_context_body,"A / Y 查看详情",12)

func _inspect_node(identity: String) -> void:
	_selected_node = identity
	if not _clear_context("node"): return
	var row: Dictionary = _node_row(identity)
	if row.is_empty(): _label(_context_body,"选择分支查看前置与效果。",12); return
	_source_heading(_context_body,row["visual_key"],row["label"],"已加入方案" if _draft["meridian_node_ids"].has(identity) else ("可选择" if row["choice"]["enabled"] else "已研习 · 不加入方案" if row["learned"] else "待研习"))
	_fact(_context_body,"分支效果",_effects_text(row["effect_rows"]),"暂无分支效果说明。")
	_fact(_context_body,"前置条件",_infos_text(row["prerequisite_rows"]),"")
	_fact(_context_body,"图谱与费用",_infos_text(row["cost_rows"]),"")
	if not row["exclusive_group"].is_empty(): _label(_context_body,"同路互斥，选择另一支将替换；再选可取消。",12)
	if not row["choice"]["reason"].is_empty(): _label(_context_body,row["choice"]["reason"],12)
	_label(_context_body,"A 加入方案 · Y 完整详情",12)
	if is_instance_valid(_node_unlock_button): _node_unlock_button.disabled = not row["unlock"]["enabled"] or not _action_enabled("unlock_meridian")

func _unlock_selected_node() -> void:
	var row: Dictionary = _node_row(_selected_node)
	if not row.is_empty(): _unlock_node(row)

func _inspect_card(identity: String) -> void:
	_inspected_card = identity
	if not _clear_context("card"): return
	var selected: Dictionary = {}
	for card: Dictionary in _draft["cards"]:
		if card["occurrence_id"] == identity: selected = card
	if selected.is_empty(): _label(_context_body,"选择牌查看目标与条件。",12); return
	var row: Dictionary = _row("technique_rows","technique_id",selected["technique_id"])
	_source_heading(_context_body,String(row.get("visual_key","")),String(row.get("label",selected["technique_id"])))
	_render_technique_preview(_context_body,selected["technique_id"])
	_fact(_context_body,"出手",_technique_summary(_shown_technique_stats(row),row.get("category_id","")),"")
	if _has_named_option(row.get("target_options",[])) or not String(selected["target_option_id"]).is_empty():
		_fact(_context_body,"目标选择",_option_name(row.get("target_options",[]),selected["target_option_id"],"无需选择目标"))
	var conditions := PackedStringArray()
	for option: String in selected["condition_option_ids"]: conditions.append(_option_name(row.get("condition_options",[]),option,""))
	if not row.get("condition_options",[]).is_empty() or not conditions.is_empty():
		_fact(_context_body,"出手条件","、".join(conditions),"无额外条件")
	_fact(_context_body,"效果",_effects_summary(_shown_technique_effects(row)),"")
	_label(_context_body,"A 编辑 · Y 调整顺序",12)

func _accepted_technique_change(identity: String) -> Dictionary:
	if not _preview_is_current(): return {}
	for row: Dictionary in _preview["technique_changes"]:
		if row["technique_id"] == identity: return row
	return {}

func _preview_is_current() -> bool:
	if _preview.is_empty() or not _preview_request.is_empty() or _preview.get("status") != "valid" \
			or _preview.get("session_id") != _projection.get("session_id") \
			or _preview.get("draft_revision") != _revision \
			or _preview.get("base_binding") != _projection.get("base_binding") \
			or _preview.get("content_binding") != _projection.get("content_binding") \
			or _preview.get("resolved_selection") != _draft:
		return false
	return true

func _stat_changes_text(rows: Array) -> String:
	var lines := PackedStringArray()
	for row: Dictionary in rows:
		if row["delta"] != 0: lines.append(_change_text(row))
	return "\n".join(lines)

func _change_text(row: Dictionary) -> String:
	return row["label"]+"  "+str(row["before"])+" → "+str(row["after"])+"  "+("+" if row["delta"]>0 else "")+str(row["delta"])+row["unit"]

func _technique_summary(rows: Array, category: String = "") -> String:
	var stats: Dictionary = {}
	for row: Dictionary in rows: stats[row["key"]] = row
	var lines := PackedStringArray()
	var costs := PackedStringArray()
	for key: String in ["qi_cost","qi","range_cells","poise_damage","cooldown_action_windows"]:
		if key == "qi" and stats.has("qi_cost"): continue
		if stats.has(key):
			if key in ["range_cells","poise_damage","cooldown_action_windows"] and stats[key]["value"] == 0: continue
			costs.append(stats[key]["label"]+" "+str(stats[key]["value"])+stats[key]["unit"])
	if not costs.is_empty(): lines.append(" · ".join(costs))
	for key: String in ["damage_before_defense","shield_amount"]:
		if stats.has(key): lines.append(("防御前伤害" if key=="damage_before_defense" else "自身护盾")+" "+str(stats[key]["value"])+stats[key]["unit"])
	var phases := PackedStringArray()
	var hz: int = int(stats.get("source_tick_rate_hz",{}).get("value",0))
	for pair: Array in [["source_startup_ticks","起手"],["source_active_ticks","生效"],["source_recovery_ticks","收势"]]:
		if not stats.has(pair[0]): continue
		var phase: Dictionary = stats[pair[0]]
		var value: String = "约%.2f秒" % (float(phase["value"])/float(hz)) if hz>0 else str(phase["value"])+phase["unit"]
		phases.append(pair[1]+" "+value)
	if not phases.is_empty():
		lines.append(" · ".join(phases))
		if category != "move": lines.append("当前身法，不含爆发")
	return "\n".join(lines)

func _brief_technique_changes(rows: Array) -> String:
	var lines := PackedStringArray()
	var labels := {"source_startup_ticks":"起手","source_active_ticks":"生效","source_recovery_ticks":"收势"}
	# Keep both commitment costs beside a changed shield/damage amount.
	var keys := ["shield_amount","damage_before_defense","qi_cost","qi","range_cells","poise_damage","cooldown_action_windows","source_startup_ticks","source_recovery_ticks","source_active_ticks","startup_ticks","recovery_ticks","active_ticks"]
	var changed := 0
	var before_hz := 0
	var after_hz := 0
	for row: Dictionary in rows:
		if row["delta"] != 0: changed += 1
		if row["key"] == "source_tick_rate_hz":
			before_hz = int(row["before"])
			after_hz = int(row["after"])
	for key: String in keys:
		for row: Dictionary in rows:
			if row["key"] != key or row["delta"] == 0 or lines.size()>=3: continue
			var display: Dictionary = row.duplicate(true)
			display["label"] = labels.get(row["key"],row["label"])
			if labels.has(key) and before_hz>0 and after_hz>0:
				lines.append(display["label"]+"  约%.2f → %.2f秒" % [float(row["before"])/float(before_hz),float(row["after"])/float(after_hz)])
			else: lines.append(_change_text(display))
	if changed>lines.size(): lines.append("另 "+str(changed-lines.size())+" 项变化 · 完整详情")
	return "\n".join(lines)

func _effects_summary(rows: Array) -> String:
	var lines := PackedStringArray()
	var availability := {"supported":"","unmapped":"〔尚未开放〕","unsupported":"〔不可用〕"}
	for row: Dictionary in rows:
		if lines.size()>=2: break
		lines.append(row["label"]+" · "+row["description"]+availability[row["support_status"]])
	if rows.size()>lines.size(): lines.append("另 "+str(rows.size()-lines.size())+" 项来源 · 完整详情")
	return "\n".join(lines)

func _render_technique_preview(parent: Node, identity: String) -> void:
	var change: Dictionary = _accepted_technique_change(identity)
	if change.is_empty(): return
	_fact(parent,"当前 → 草稿",_brief_technique_changes(change["stat_changes"]),"")

func _technique_preview_text(identity: String) -> String:
	var change: Dictionary = _accepted_technique_change(identity)
	if change.is_empty(): return ""
	var changes: String = _brief_technique_changes(change["stat_changes"])
	return "当前 → 草稿\n"+changes+"\n" if not changes.is_empty() else ""

func _option_name(rows: Array, identity: String, empty: String) -> String:
	if identity.is_empty(): return empty
	for row: Dictionary in rows:
		if row["option_id"] == identity: return row["label"]
	return "未识别选项："+identity

func _stats_text(rows: Array) -> String:
	var lines := PackedStringArray()
	for row: Dictionary in rows: lines.append(row["label"]+"  "+str(row["value"])+row["unit"])
	return "\n".join(lines)

func _selection_facts(parent: Node) -> void:
	_label(parent,"主修  "+_mindlaw_name(_draft["main_mindlaw_id"])+"    辅修  "+_mindlaw_name(_draft["sub_mindlaw_id"]),12)
	var names := PackedStringArray()
	for identity: String in _draft["meridian_node_ids"]: names.append(String(_node_row(identity).get("label",identity)))
	_label(parent,"经脉  "+("、".join(names) if not names.is_empty() else "未选择分支"),12)
	_label(parent,"牌组  "+str(_draft["cards"].size())+" 张",12)

func _threshold_summary() -> String:
	if not _preview_is_current(): return ""
	var lines := PackedStringArray()
	for row: Dictionary in _preview.get("set_threshold_changes",[]):
		var active := PackedStringArray()
		for threshold: Dictionary in row["thresholds"]:
			if threshold["after_active"]: active.append(str(threshold["required_parts"])+" 件")
		lines.append(row["label"]+"  "+str(row["after_parts"])+" 件"+(" · "+" / ".join(active)+"生效" if not active.is_empty() else " · 未成套"))
	return "\n".join(lines)

func _icon(key: String) -> Texture2D:
	if key.is_empty(): return null
	if _textures.has(key): return _textures[key]
	var entries: Dictionary = _art_manifest.get("icons",{})
	if not entries.has(key): return null
	var entry: Dictionary = entries[key]
	var file: String = String(entry.get("file",""))
	if file.contains("..") or not file.begins_with("icons/"): return null
	# Source PNGs are present in the development checkout; exported PCKs may remap
	# them to imported textures. The retained manifest remains the source receipt.
	if FileAccess.file_exists(ART_ROOT+file) and FileAccess.get_sha256(ART_ROOT+file) != entry.get("sha256",""): return null
	var texture: Texture2D = load(ART_ROOT+file) as Texture2D
	if texture == null or texture.get_width() != 32 or texture.get_height() != 32: return null
	_textures[key] = texture
	return texture

func _style(background: Color, border: Color, width: int = 1) -> StyleBoxFlat:
	var style := StyleBoxFlat.new()
	style.bg_color = background
	style.border_color = border
	style.set_border_width_all(width)
	style.set_content_margin_all(4)
	return style

func _display_text(text: String) -> String:
	# Keep the established display spelling; DTOs and editable names stay exact.
	return text.replace("−","-")

func _button(parent: Node, text: String, key: String, callback: Callable, dimensions: Vector2 = Vector2(80,26), disabled: bool = false, selected: bool = false) -> Button:
	var button := Button.new()
	button.text = _display_text(text)
	button.custom_minimum_size = dimensions
	button.clip_text = true
	button.icon_alignment = HORIZONTAL_ALIGNMENT_CENTER if text.is_empty() else HORIZONTAL_ALIGNMENT_LEFT
	button.texture_filter = CanvasItem.TEXTURE_FILTER_NEAREST
	button.add_theme_font_override("font",FONT)
	button.add_theme_font_size_override("font_size",12)
	button.add_theme_color_override("font_color",IVORY)
	button.add_theme_color_override("font_disabled_color",UI.DISABLED)
	button.add_theme_stylebox_override("disabled",_style(UI.DISABLED_SURFACE,UI.LINE))
	button.add_theme_constant_override("icon_max_width",32)
	var selected_color: Color = UI.RAISED
	button.add_theme_stylebox_override("normal",_style(selected_color if selected else INK,UI.FOCUS if selected else UI.LINE))
	button.add_theme_stylebox_override("focus",UI.focus_box())
	button.add_theme_stylebox_override("hover",_style(UI.RAISED,UI.FOCUS))
	button.add_theme_stylebox_override("pressed",_style(UI.RAISED,UI.FOCUS,2))
	for state: String in ["normal","hover","pressed","disabled"]:
		var style := button.get_theme_stylebox(state) as StyleBoxFlat
		style.content_margin_top = 2
		style.content_margin_bottom = 2
	if text.is_empty():
		for state: String in ["normal","focus","hover","pressed","disabled"]:
			(button.get_theme_stylebox(state) as StyleBoxFlat).set_content_margin_all(0)
	button.set_meta("build_focus_key",key)
	button.disabled = disabled
	button.pressed.connect(callback)
	parent.add_child(button)
	return button

func _label(parent: Node, text: String, font_size: int = 12) -> Label:
	var label := Label.new()
	label.text = _display_text(text)
	label.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	label.add_theme_font_override("font",FONT)
	label.add_theme_font_size_override("font_size",font_size)
	label.add_theme_color_override("font_color",UI.MUTED if font_size < UI.BODY_SIZE else IVORY)
	parent.add_child(label)
	return label

func _heading(parent: Node, text: String) -> Label:
	var label := _label(parent,text,UI.HEADING_SIZE)
	label.add_theme_font_override("font",UI.TITLE_FONT)
	return label

func _panel(parent: Node, width: int = 0) -> PanelContainer:
	var panel := PanelContainer.new()
	panel.custom_minimum_size.x = width
	panel.add_theme_stylebox_override("panel",_style(UI.SURFACE,UI.LINE))
	parent.add_child(panel)
	return panel

func _vbox(parent: Node, separation: int = 4) -> VBoxContainer:
	var box := VBoxContainer.new()
	box.add_theme_constant_override("separation",separation)
	parent.add_child(box)
	return box

func _hbox(parent: Node, separation: int = 4) -> HBoxContainer:
	var box := HBoxContainer.new()
	box.add_theme_constant_override("separation",separation)
	parent.add_child(box)
	return box

func _scroll(parent: Node, key: String, height: int) -> ScrollContainer:
	var scroll := ScrollContainer.new()
	scroll.custom_minimum_size.y = height
	scroll.size_flags_horizontal = Control.SIZE_EXPAND_FILL
	scroll.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED
	scroll.set_meta("build_scroll_key",key)
	parent.add_child(scroll)
	return scroll
