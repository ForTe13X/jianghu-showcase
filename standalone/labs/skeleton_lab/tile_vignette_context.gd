class_name SkeletonTileVignetteContext
extends RefCounted
## Canonical state 与 player-safe tile facts 之间的只读 composition root。
## scene 只消费此 exact-key DTO；动画相位、背景纹理与氛围轨不在 DTO，也不进入 save。

const SCHEMA_VERSION: int = 1
const KEYS: PackedStringArray = [
	"schema_version", "snapshot_hash", "tile", "avatar", "actions", "receipt",
]
const AVATAR_KEYS: PackedStringArray = ["condition_key", "activity_key"]
const ACTION_KEYS: PackedStringArray = ["kind", "target_id", "enabled", "reason", "offer"]
const ACTION_KINDS: PackedStringArray = ["travel", "scavenge", "boss"]
const CONDITION_KEYS: PackedStringArray = ["ready", "wounded", "down", "terminal"]
const ACTIVITY_KEYS: PackedStringArray = ["idle"]


static func compose(state: Dictionary, tile_facts: Dictionary, actions: Array,
		receipt: Dictionary = {}) -> Variant:
	if not SkeletonGameState.is_valid(state) or not WorldTileDisplayFacts.is_valid(tile_facts):
		return null
	var player := state.get("player", {}) as Dictionary
	var hp: int = int((player.get("stats", {}) as Dictionary).get("hp", 0))
	var hp_max: int = int(player.get(SkeletonGameState.PLAYER_HP_MAX_KEY, 0))
	var condition := "ready"
	if SkeletonGameState.is_run_terminal(state):
		condition = "terminal"
	elif hp <= 0:
		condition = "down"
	elif hp_max > 0 and hp < hp_max:
		condition = "wounded"
	var out := {
		"schema_version": SCHEMA_VERSION,
		"snapshot_hash": StateHash.of(state),
		"tile": tile_facts.duplicate(true),
		"avatar": {"condition_key": condition, "activity_key": "idle"},
		"actions": actions.duplicate(true),
		"receipt": receipt.duplicate(true),
	}
	return out if is_valid(out) else null


static func is_valid(value: Variant) -> bool:
	if typeof(value) != TYPE_DICTIONARY:
		return false
	var context := value as Dictionary
	if context.keys() != Array(KEYS):
		return false
	if typeof(context["schema_version"]) != TYPE_INT or int(context["schema_version"]) != SCHEMA_VERSION:
		return false
	if typeof(context["snapshot_hash"]) != TYPE_STRING or String(context["snapshot_hash"]).is_empty():
		return false
	if not WorldTileDisplayFacts.is_valid(context["tile"]):
		return false
	if typeof(context["avatar"]) != TYPE_DICTIONARY:
		return false
	var avatar := context["avatar"] as Dictionary
	if avatar.keys() != Array(AVATAR_KEYS) \
			or not CONDITION_KEYS.has(String(avatar.get("condition_key", ""))) \
			or not ACTIVITY_KEYS.has(String(avatar.get("activity_key", ""))):
		return false
	if typeof(context["actions"]) != TYPE_ARRAY or typeof(context["receipt"]) != TYPE_DICTIONARY:
		return false
	for action_v in (context["actions"] as Array):
		if typeof(action_v) != TYPE_DICTIONARY:
			return false
		var action := action_v as Dictionary
		if action.keys() != Array(ACTION_KEYS) or not ACTION_KINDS.has(String(action.get("kind", ""))):
			return false
		if typeof(action.get("target_id")) != TYPE_STRING or String(action["target_id"]).is_empty() \
				or typeof(action.get("enabled")) != TYPE_BOOL or typeof(action.get("reason")) != TYPE_STRING \
				or typeof(action.get("offer")) != TYPE_DICTIONARY:
			return false
	return true
