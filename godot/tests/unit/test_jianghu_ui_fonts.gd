extends GutTest
## ADR-0051: bundled proportional UI typography, separate from the unchanged
## Fusion12 report-grid gate. These are glyph/shaping/layout prechecks, not a
## screenshot, whole-screen layout, contrast or human readability acceptance.

const UI := preload("res://assets/themes/jianghu_ui.gd")
const THEME_PATH := "res://assets/themes/jianghu_theme.tres"
const DATA_ROOTS := ["res://data", "res://labs"]
const SCENE_ROOTS := ["res://game", "res://labs/skeleton_lab", "res://labs/combat_rt_lab/presentation"]
const SCENE_TEXT_RE := "(?m)^(?:text|tooltip_text) = \"((?:[^\"\\\\]|\\\\.)*)\""


func test_font_chains_are_bundled_and_do_not_depend_on_machine_fonts() -> void:
	var seen: Dictionary = {}
	_assert_bundled_chain(UI.BODY_FONT, seen)
	_assert_bundled_chain(UI.TITLE_FONT, seen)
	assert_gt(seen.size(), 2, "both UI families and their bundled base fonts must be inspected")
	assert_ne(UI.BODY_FONT.get_font_name(), UI.TITLE_FONT.get_font_name(), "body and title retain distinct authored families")


func test_role_weights_reach_the_supported_backend_axis() -> void:
	# Font.get_supported_variation_list returns tag -> (min,max,default).
	# FontVariation coordinates may use either a tag or its name. Base family/style
	# metadata does not prove which variable-font weight is actually requested.
	var server := TextServerManager.get_primary_interface()
	var tag := server.name_to_tag("wght")
	for row: Dictionary in [{"font": UI.BODY_FONT, "weight": 450.0}, {"font": UI.TITLE_FONT, "weight": 600.0}]:
		var font := row["font"] as FontVariation
		assert_not_null(font)
		if font == null:
			continue
		var axes := font.get_supported_variation_list()
		assert_true(axes.has(tag), "bundled font must actually expose a weight axis")
		if not axes.has(tag):
			continue
		var limits: Variant = axes[tag]
		assert_true(limits is Vector3 or limits is Vector3i, "supported axis must supply its numeric range")
		if not (limits is Vector3 or limits is Vector3i):
			continue
		var requested: Variant = font.variation_opentype.get("wght", font.variation_opentype.get(tag))
		assert_not_null(requested, "the role must explicitly request its weight")
		if requested == null:
			continue
		assert_eq(float(requested), float(row["weight"]))
		assert_gte(float(requested), float(limits.x))
		assert_lte(float(requested), float(limits.y))
		assert_eq(font.variation_embolden, 0.0, "declared variable weight must not be replaced with simulated bold")
		# The initial actual probe retained valid-looking declared string keys but
		# EMPTY backend coordinates. Declarations/range checks alone missed it.
		# Inspect the primary font RID that will shape the role, not its base name.
		var rids := font.get_rids()
		assert_false(rids.is_empty(), "a role must resolve an actual backend font RID")
		if rids.is_empty():
			continue
		assert_true(rids[0].is_valid())
		var coordinates := server.font_get_variation_coordinates(rids[0])
		assert_true(coordinates.has(tag), "declared weight did not reach the actual TextServer RID")
		if coordinates.has(tag):
			assert_eq(float(coordinates[tag]), float(row["weight"]), "actual backend weight differs from the role")


func test_body_font_covers_actual_content_names_and_scene_copy() -> void:
	var entries := _rendered_corpus()
	var texts: Array[String] = []
	for entry: Dictionary in entries:
		texts.append(String(entry["text"]))
	assert_has(texts, "陈羽", "content scanner must reach the real player display_name")
	assert_has(texts, "行者江湖", "scene scanner must reach the launcher title")
	assert_has(texts, "内力不足", "rendered catalog scanner must reach the existing copy")
	_assert_glyphs(UI.BODY_FONT, entries)


func test_heading_font_covers_chinese_headings_and_both_roles_cover_ascii() -> void:
	var headings: Array[Dictionary] = []
	for text: String in ["行者江湖", "清河镇", "东郊田畴", "行囊理装", "武学", "札记"]:
		headings.append({"text": text, "file": "representative active UI headings"})
	_assert_glyphs(UI.TITLE_FONT, headings)
	for font: Font in [UI.BODY_FONT, UI.TITLE_FONT]:
		for codepoint: int in range(0x20, 0x7f):
			assert_true(font.has_char(codepoint), "%s misses printable ASCII U+%04X" % [font.get_font_name(), codepoint])


func test_global_theme_resolves_body_and_explicit_heading_roles() -> void:
	assert_eq(ProjectSettings.get_setting("gui/theme/custom", ""), THEME_PATH)
	var theme := load(THEME_PATH) as Theme
	assert_not_null(theme)
	if theme == null:
		return
	var fixture := Control.new()
	fixture.theme = theme
	var body := Label.new()
	body.text = "江湖"
	fixture.add_child(body)
	var heading := Label.new()
	heading.text = "清河镇"
	heading.theme_type_variation = "TownGoldLabel"
	fixture.add_child(heading)
	add_child_autofree(fixture)
	# Entering the tree refreshes theme caches. Unmounted Labels can retain
	# their construction-time default cache after theme/variation assignment.
	for frame: int in 3:
		await get_tree().process_frame
	assert_eq(body.get_theme_font("font"), UI.BODY_FONT)
	assert_eq(body.get_theme_font_size("font_size"), UI.BODY_SIZE)
	assert_eq(heading.get_theme_font("font"), UI.TITLE_FONT)
	assert_eq(heading.get_theme_font_size("font_size"), UI.HEADING_SIZE)


func test_real_font_metrics_fit_compact_controls_without_pixel_grid_assumptions() -> void:
	var theme := load(THEME_PATH) as Theme
	assert_not_null(theme)
	if theme == null:
		return
	var viewport := SubViewport.new()
	viewport.size = Vector2i(640, 360)
	viewport.disable_3d = true
	add_child_autofree(viewport)
	var root := Control.new()
	root.theme = theme
	root.size = Vector2(640, 360)
	viewport.add_child(root)
	var body := Label.new()
	body.text = "陈羽 · 气血 120 / 120"
	body.position = Vector2(8, 8)
	body.size = Vector2(184, 24)
	root.add_child(body)
	var button := Button.new()
	button.text = "返回江湖"
	button.position = Vector2(8, 40)
	button.size = Vector2(96, 28)
	root.add_child(button)
	var title := Label.new()
	title.text = "行者江湖"
	title.add_theme_font_override("font", UI.TITLE_FONT)
	title.add_theme_font_size_override("font_size", UI.TITLE_SIZE)
	title.position = Vector2(8, 80)
	title.size = Vector2(160, 36)
	root.add_child(title)
	for frame: int in 3:
		await get_tree().process_frame
	# Actual shaped text, line metrics and settled controls must fit their small
	# representative slots. This does not substitute for each real screen's tests.
	assert_eq(body.get_theme_font("font"), UI.BODY_FONT)
	var font := body.get_theme_font("font")
	var size := body.get_theme_font_size("font_size")
	assert_gt(font.get_string_size("W", HORIZONTAL_ALIGNMENT_LEFT, -1, size).x,
		font.get_string_size("i", HORIZONTAL_ALIGNMENT_LEFT, -1, size).x,
		"ordinary body typography is proportional; report mono assumptions must not leak here")
	assert_lte(font.get_string_size(body.text, HORIZONTAL_ALIGNMENT_LEFT, -1, size).x, 184.0)
	assert_lte(font.get_height(size), 24.0)
	assert_lte(body.get_minimum_size().x, 184.0)
	assert_lte(body.get_minimum_size().y, 24.0)
	assert_lte(button.get_minimum_size().x, 96.0)
	assert_lte(button.get_minimum_size().y, 28.0)
	assert_lte(title.get_minimum_size().x, 160.0)
	assert_lte(title.get_minimum_size().y, 36.0)
	assert_eq(body.get_line_count(), 1)
	assert_eq(title.get_line_count(), 1)
	assert_lte(title.get_rect().end.y, root.size.y)


func _assert_bundled_chain(font: Font, seen: Dictionary) -> void:
	assert_not_null(font)
	if font == null or seen.has(font.get_instance_id()):
		return
	seen[font.get_instance_id()] = true
	assert_true(font.resource_path.begins_with("res://assets/fonts/"), "font chain must be reproducible from bundled assets: %s" % font.resource_path)
	if font is FontFile:
		assert_false((font as FontFile).allow_system_fallback, "OS fallback would hide a missing bundled glyph")
	elif font is FontVariation:
		_assert_bundled_chain((font as FontVariation).base_font, seen)
	else:
		fail_test("unreviewed UI font provider: %s" % font.get_class())
	for fallback: Font in font.fallbacks:
		_assert_bundled_chain(fallback, seen)


func _assert_glyphs(font: Font, entries: Array[Dictionary]) -> void:
	var missing: Dictionary = {}
	for entry: Dictionary in entries:
		var text := String(entry["text"])
		for index: int in text.length():
			var character := text[index]
			if character in ["\n", "\r", "\t"] or font.has_char(character.unicode_at(0)):
				continue
			if not missing.has(character):
				missing[character] = entry["file"]
	var lines: Array[String] = []
	for character: String in missing:
		lines.append("U+%04X '%s' in %s" % [character.unicode_at(0), character, missing[character]])
	lines.sort()
	assert_true(missing.is_empty(), "%s lacks %d rendered glyphs:\n%s" % [font.get_font_name(), missing.size(), "\n".join(lines)])


func _rendered_corpus() -> Array[Dictionary]:
	var entries: Array[Dictionary] = []
	for root: String in DATA_ROOTS:
		for path: String in _files(root, ".json"):
			_walk_names(JSON.parse_string(FileAccess.get_file_as_string(path)), path, entries)
	var pattern := RegEx.create_from_string(SCENE_TEXT_RE)
	assert_not_null(pattern)
	if pattern != null:
		for root: String in SCENE_ROOTS:
			for path: String in _files(root, ".tscn"):
				for found: RegExMatch in pattern.search_all(FileAccess.get_file_as_string(path)):
					entries.append({"text": found.get_string(1).replace("\\n", "\n").replace("\\\"", "\""), "file": path})
	for text: String in SkeletonBattleLog.all_display_text():
		entries.append({"text": text, "file": "SkeletonBattleLog.all_display_text"})
	return entries


func _walk_names(value: Variant, path: String, entries: Array[Dictionary]) -> void:
	if value is Dictionary:
		for key: Variant in value:
			if key == "display_name" and value[key] is String:
				entries.append({"text": value[key], "file": path})
			else:
				_walk_names(value[key], path, entries)
	elif value is Array:
		for child: Variant in value:
			_walk_names(child, path, entries)


func _files(root: String, extension: String) -> Array[String]:
	var result: Array[String] = []
	var directory := DirAccess.open(root)
	assert_not_null(directory, "corpus root must exist: %s" % root)
	if directory == null:
		return result
	directory.list_dir_begin()
	var name := directory.get_next()
	while not name.is_empty():
		var path := root.path_join(name)
		if directory.current_is_dir():
			result.append_array(_files(path, extension))
		elif name.ends_with(extension):
			result.append(path)
		name = directory.get_next()
	directory.list_dir_end()
	return result
