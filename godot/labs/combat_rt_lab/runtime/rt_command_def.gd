class_name RtCommandDef
extends RefCounted

const Schema = preload("res://labs/combat_rt_lab/runtime/rt_schema.gd")
const SCHEMA_VERSION: int = 3
const KEYS := ["schema_version", "battle_id", "delivery_tick", "seq", "request_id",
	"actor_id", "source", "kind", "payload"]
const SOURCES := ["manual", "assist", "auto", "npc", "session"]
const KINDS := ["move", "basic_attack", "guard", "play_prepared", "discard_prepared", "cycle_prepared",
	"set_focus", "set_order", "set_mode", "draft_commit", "pause", "resume", "activate_burst",
	"surrender"]

var schema_version: int = 1
var battle_id: String = ""
var delivery_tick: int = 0
var seq: int = 0
var request_id: String = ""
var actor_id: String = ""
var source: String = ""
var kind: String = ""
var payload: Dictionary = {}


static func from_dict(raw: Variant) -> RtCommandDef:
	if not Schema.exact_keys(raw, KEYS, KEYS, "RtCommandDef"):
		return null
	var d: Dictionary = raw
	var sv: Variant = Schema.integer(d["schema_version"], 1, SCHEMA_VERSION, "command.schema_version")
	var battle: Variant = Schema.namespaced_id(d["battle_id"], "rt.battle.", "command.battle_id")
	var tick: Variant = Schema.integer(d["delivery_tick"], 0, 2147483647, "command.delivery_tick")
	var sequence: Variant = Schema.integer(d["seq"], 0, 2147483647, "command.seq")
	var request: Variant = Schema.simple_id(d["request_id"], "command.request_id")
	var actor: Variant = Schema.simple_id(d["actor_id"], "command.actor_id")
	var parsed_source: Variant = Schema.enum_string(d["source"], SOURCES, "command.source")
	var parsed_kind: Variant = Schema.enum_string(d["kind"], KINDS, "command.kind")
	for value in [sv, battle, tick, sequence, request, actor, parsed_source, parsed_kind]:
		if value == null:
			return null
	var parsed_payload: Variant = _payload(String(parsed_kind), d["payload"], int(sv))
	if parsed_payload == null:
		return null
	var result := RtCommandDef.new()
	result.schema_version = int(sv)
	result.battle_id = battle
	result.delivery_tick = tick
	result.seq = sequence
	result.request_id = request
	result.actor_id = actor
	result.source = parsed_source
	result.kind = parsed_kind
	result.payload = parsed_payload
	return result


static func _payload(kind_value: String, raw: Variant, version: int = 1) -> Variant:
	if kind_value == "cycle_prepared" and version < 3:
		push_error("cycle_prepared requires command schema 3")
		return null
	if typeof(raw) != TYPE_DICTIONARY:
		push_error("command.payload 必须是对象")
		return null
	var payload_value: Dictionary = raw
	var required := PackedStringArray()
	var allowed := PackedStringArray()
	match kind_value:
		"move":
			required = PackedStringArray(["cell"])
			allowed = required
		"basic_attack", "set_focus":
			required = PackedStringArray(["target_id"])
			allowed = required
		"play_prepared":
			required = PackedStringArray(["card_instance_id"])
			allowed = PackedStringArray(["card_instance_id", "target_id"])
			if version >= 2:
				allowed.append("link_id")
		"discard_prepared", "cycle_prepared":
			required = PackedStringArray(["card_instance_id"])
			allowed = required
		"set_order":
			required = PackedStringArray(["order"])
			allowed = PackedStringArray(["order", "target_id", "cell"])
		"set_mode":
			required = PackedStringArray(["mode"])
			allowed = required
		"draft_commit":
			required = PackedStringArray(["card_instance_ids"])
			allowed = required
		"guard", "pause", "resume", "activate_burst", "surrender":
			pass
		_:
			push_error("command.kind 没有 payload 合同")
			return null
	if not Schema.exact_keys(payload_value, allowed, required, "command.payload(%s)" % kind_value):
		return null
	var out := payload_value.duplicate(true)
	match kind_value:
		"move":
			var cell: Variant = _command_cell(out["cell"])
			if cell == null:
				return null
			out["cell"] = cell
		"basic_attack", "set_focus":
			var target: Variant = Schema.simple_id(out["target_id"], "command.payload.target_id")
			if target == null:
				return null
			out["target_id"] = target
		"play_prepared":
			if out.has("target_id") and out.has("link_id"):
				push_error("play_prepared target_id and link_id are mutually exclusive")
				return null
			var instance: Variant = Schema.simple_id(out["card_instance_id"], "command.payload.card_instance_id")
			if instance == null:
				return null
			out["card_instance_id"] = instance
			if out.has("link_id"):
				var link_id: Variant = Schema.simple_id(out["link_id"], "command.payload.link_id")
				if link_id == null:
					return null
				out["link_id"] = link_id
			if out.has("target_id"):
				var target_id: Variant = Schema.simple_id(out["target_id"], "command.payload.target_id")
				if target_id == null:
					return null
				out["target_id"] = target_id
		"discard_prepared", "cycle_prepared":
			var instance_id: Variant = Schema.simple_id(out["card_instance_id"], "command.payload.card_instance_id")
			if instance_id == null:
				return null
			out["card_instance_id"] = instance_id
		"set_order":
			var order: Variant = Schema.enum_string(out["order"], PackedStringArray([
				"follow", "hold_cell", "focus_target", "protect_unit", "withdraw"]), "command.payload.order")
			if order == null:
				return null
			out["order"] = order
			var needs_target := String(order) in ["follow", "focus_target", "protect_unit"]
			var needs_cell := String(order) in ["hold_cell", "withdraw"]
			if needs_target != out.has("target_id") or needs_cell != out.has("cell"):
				push_error("set_order must supply exactly the target or cell required by its order")
				return null
			if needs_target:
				var target_id: Variant = Schema.simple_id(out["target_id"], "command.payload.target_id")
				if target_id == null:
					return null
				out["target_id"] = target_id
			if needs_cell:
				var cell: Variant = _command_cell(out["cell"])
				if cell == null:
					return null
				out["cell"] = cell
		"set_mode":
			var mode: Variant = Schema.enum_string(out["mode"], PackedStringArray(["manual", "assist", "auto"]), "command.payload.mode")
			if mode == null:
				return null
			out["mode"] = mode
		"draft_commit":
			var cards: Variant = _instance_ids(out["card_instance_ids"])
			if cards == null:
				return null
			out["card_instance_ids"] = cards
	return out


static func _command_cell(value: Variant) -> Variant:
	if typeof(value) != TYPE_ARRAY or value.size() != 2:
		push_error("command.payload.cell 必须是 [x,y]")
		return null
	var x: Variant = Schema.integer(value[0], 0, 4095, "command.payload.cell.x")
	var y: Variant = Schema.integer(value[1], 0, 4095, "command.payload.cell.y")
	if x == null or y == null:
		return null
	return [int(x), int(y)]


static func _instance_ids(value: Variant) -> Variant:
	if typeof(value) != TYPE_ARRAY or value.size() > 3:
		push_error("command.payload.card_instance_ids 必须含 0..3 张牌")
		return null
	var result: Array[String] = []
	var seen: Dictionary = {}
	for index in value.size():
		var item: Variant = Schema.simple_id(value[index], "command.payload.card_instance_ids[%d]" % index)
		if item == null:
			return null
		if seen.has(item):
			push_error("command.payload.card_instance_ids 不得重复")
			return null
		seen[item] = true
		result.append(item)
	return result


func to_dict() -> Dictionary:
	return {"schema_version": schema_version, "battle_id": battle_id, "delivery_tick": delivery_tick,
		"seq": seq, "request_id": request_id, "actor_id": actor_id, "source": source,
		"kind": kind, "payload": payload.duplicate(true)}
