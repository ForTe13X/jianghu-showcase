class_name RtProjectileRecord
extends RefCounted
## The appended height format is explicit. Old records retain their old parser.

const MARKER := "height_line_v1"
const LIGHTNESS_MARKER := "height_line_fp_v1"
const HEIGHT_FIELDS := 24
const ElementRules = preload("res://labs/combat_rt_lab/runtime/rt_damage_element_rules.gd")


static func decode(encoded: String, elevation_enabled: bool = false,
		lightness_enabled: bool = false) -> Dictionary:
	var fields := encoded.split("|", false)
	if not elevation_enabled:
		if fields.size() not in [13, 14, 15, 16, 17, 18, 19]:
			return {}
		return {"fields": fields, "height_line": false}
	var fixedpoint := lightness_enabled and fields.size() == HEIGHT_FIELDS \
		and fields[19] == LIGHTNESS_MARKER
	if fields.size() != HEIGHT_FIELDS or (fields[19] != MARKER and not fixedpoint) \
			or (lightness_enabled and not fixedpoint):
		return {}
	for index: int in [3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 15, 17, 20, 21, 22, 23]:
		if not fields[index].is_valid_int() or str(int(fields[index])) != fields[index]:
			return {}
	if fields[0].is_empty() or fields[1].is_empty() or fields[2] not in ["player", "enemy"] \
			or absi(int(fields[5])) + absi(int(fields[6])) != 1 \
			or int(fields[7]) < 0 or int(fields[7]) > 1000000000000 \
			or int(fields[8]) < 1 or int(fields[8]) > 4096 \
			or int(fields[9]) < 0 or int(fields[9]) > 1000000 \
			or int(fields[10]) < 1 or int(fields[10]) > 1000000 \
			or int(fields[11]) < 0 or int(fields[11]) > 1000000 \
			or fields[12] not in ["0", "1"] \
			or fields[13] not in ["none", "root", "stun", "action_delay"] \
			or int(fields[14]) < 0 or int(fields[14]) > 1000000 \
			or int(fields[15]) < 0 or int(fields[15]) > 10000 \
			or fields[16] not in ["physical", "internal"] \
			or int(fields[17]) < -10000 or int(fields[17]) > 10000 \
			or not ElementRules.ELEMENTS.has(fields[18]) \
			or int(fields[20]) not in [96, 224] \
			or int(fields[23]) < 0 or int(fields[23]) + int(fields[8]) > 4096:
		return {}
	if fixedpoint:
		if int(fields[20]) + int(fields[21]) < 96 or int(fields[20]) + int(fields[21]) > 1000000 \
				or int(fields[22]) < 128 or int(fields[22]) > 4096 * 128:
			return {}
	elif int(fields[21]) not in [-128, 0, 128] \
			or int(fields[20]) + int(fields[21]) not in [96, 224] \
			or int(fields[22]) < 1 or int(fields[22]) > 4096:
		return {}
	var result := {"fields": fields, "height_line": true, "projectile_id": fields[0],
		"owner_id": fields[1], "owner_side": fields[2], "x": int(fields[3]), "y": int(fields[4]),
		"dx": int(fields[5]), "dy": int(fields[6]), "next_tick": int(fields[7]),
		"remaining": int(fields[8]), "damage": int(fields[9]), "ticks_per_cell": int(fields[10]),
		"poise_damage": int(fields[11]), "can_counter": fields[12] == "1",
		"control_kind": "" if fields[13] == "none" else fields[13],
		"control_ticks": int(fields[14]), "control_chance_bp": int(fields[15]),
		"damage_channel": fields[16], "accuracy_mod_bp": int(fields[17]), "damage_element": fields[18],
		"z0": int(fields[20]), "dz": int(fields[21]), "aim_distance": int(fields[22]),
		"travelled": int(fields[23])}
	if fixedpoint:
		result["lightness_line"] = true
		result["aim_distance_fp"] = int(fields[22])
		@warning_ignore("integer_division")
		result["aim_distance"] = (int(fields[22]) + 127) / 128
	return result


static func encode_height(shot: Dictionary) -> String:
	var fields: Array[String] = [String(shot["projectile_id"]), String(shot["owner_id"]),
		String(shot["owner_side"]), str(shot["x"]), str(shot["y"]), str(shot["dx"]), str(shot["dy"]),
		str(shot["next_tick"]), str(shot["remaining"]), str(shot["damage"]), str(shot["ticks_per_cell"]),
		str(shot["poise_damage"]), str(int(shot["can_counter"])),
		String(shot["control_kind"]) if not String(shot["control_kind"]).is_empty() else "none",
		str(shot["control_ticks"]), str(shot["control_chance_bp"]), String(shot["damage_channel"]),
		str(shot["accuracy_mod_bp"]), String(shot["damage_element"]), MARKER,
		str(shot["z0"]), str(shot["dz"]), str(shot["aim_distance"]), str(shot["travelled"])]
	return "|".join(fields)


static func encode_lightness(shot: Dictionary) -> String:
	var copy := shot.duplicate()
	copy["aim_distance"] = int(shot["aim_distance_fp"])
	var fields := encode_height(copy).split("|", false)
	fields[19] = LIGHTNESS_MARKER
	return "|".join(fields)
