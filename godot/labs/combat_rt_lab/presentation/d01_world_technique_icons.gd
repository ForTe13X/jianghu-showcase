extends RefCounted
## D01-only source IDs. Atlas art is presentation data, never a card definition.

const ROOT := "res://labs/combat_rt_lab/assets/d01_world_depth_v1/"
const SUPPORT_ICON = preload("res://assets/build_workspace_v1/icons/technique.huqishi.png")
const REGIONS := {"rt.skill.d01_hengsao_qianjun": "icon_sweep",
	"rt.skill.d01_hantan_zhang": "icon_palm", "rt.skill.d01_liuye_feidao": "icon_throw",
	"rt.skill.d01_pofeng_dao": "icon_saber"}
static var _textures: Dictionary = {}


static func kind_for_skill(skill_id: String) -> String:
	if skill_id == "rt.skill.huqishi":
		return "icon_shield"
	return String(REGIONS.get(skill_id, ""))


static func texture_for_skill(skill_id: String) -> Texture2D:
	if skill_id == "rt.skill.huqishi":
		return SUPPORT_ICON
	var name := kind_for_skill(skill_id)
	if name.is_empty():
		return null
	if _textures.has(name):
		return _textures[name] as Texture2D
	if not ResourceLoader.exists(ROOT + "production_atlas.png") \
			or not FileAccess.file_exists(ROOT + "manifest.json"):
		return null
	var manifest: Variant = JSON.parse_string(FileAccess.get_file_as_string(ROOT + "manifest.json"))
	if not manifest is Dictionary:
		return null
	var entry: Dictionary = manifest.get("regions", {}).get(name, {})
	var region: Array = entry.get("rect", [])
	if region.size() != 4:
		return null
	var texture := AtlasTexture.new()
	texture.atlas = load(ROOT + "production_atlas.png") as Texture2D
	texture.region = Rect2(region[0], region[1], region[2], region[3])
	texture.filter_clip = true
	_textures[name] = texture
	return texture
