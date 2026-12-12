class_name RtReplaySegmentVerifier
extends RefCounted
## Verifies an RT transcript segment against a host-supplied committed checkpoint.
## The caller owns the checkpoint's provenance; this class never grants world authority.

const SnapshotCodec = preload("res://labs/combat_rt_lab/runtime/snapshot_codec.gd")
const BattleStep = preload("res://labs/combat_rt_lab/runtime/rt_battle_step.gd")
const EMPTY_POLICY_TRACE := {"evaluation_deltas": [], "policy_commands": []}


static func verify(base_checkpoint: String, content: Dictionary, transcript: Variant) -> Dictionary:
	var restored: Dictionary = SnapshotCodec.decode_checkpoint(base_checkpoint, content)
	if not bool(restored.get("ok", false)):
		return _failed("committed base checkpoint is invalid: %s" % String(
			restored.get("diagnostic", "checkpoint restore failed")))
	var base_state: Dictionary = restored["state"]
	var base_hash := StateHash.of(base_state)
	if base_hash.is_empty() or typeof(transcript) != TYPE_DICTIONARY:
		return _failed("replay transcript or committed base is invalid")
	var recording: Dictionary = transcript
	var structural: Dictionary = SnapshotCodec.validate(recording)
	if not bool(structural.get("ok", false)):
		return _failed(String(structural.get("diagnostic", "replay transcript is malformed")))
	if typeof(recording.get("initial_state_hash", null)) != TYPE_STRING \
			or String(recording["initial_state_hash"]) != base_hash \
			or recording["initial_state"] != base_state:
		return _failed("replay transcript does not start from the committed base")

	var state := base_state.duplicate(true)
	var steps: Array = recording["steps"]
	for index in range(steps.size()):
		var entry: Dictionary = steps[index]
		if not _valid_step_shape(entry, index):
			return _failed("replay step %d is malformed" % index)
		if int(entry["tick_before"]) != int(state["combat_tick"]):
			return _failed("replay step %d begins at the wrong tick" % index)
		# A recorded policy trace is evidence to compare, never input to the policy.
		var result: Dictionary = BattleStep.step(state, entry["commands"])
		if not bool(result.get("ok", false)) or typeof(result.get("state", null)) != TYPE_DICTIONARY:
			return _failed("replay step %d could not be recomputed" % index)
		var next_state: Dictionary = result["state"]
		var events: Array = result.get("events", [])
		var diagnostics: Array = result.get("diagnostics", [])
		var policy_trace: Dictionary = result.get("policy_trace", EMPTY_POLICY_TRACE)
		var state_hash := StateHash.of(next_state)
		var event_hash := StateHash.of(events)
		var diagnostics_hash := StateHash.of(diagnostics)
		if state_hash.is_empty() or event_hash.is_empty() or diagnostics_hash.is_empty() \
				or StateHash.of(policy_trace).is_empty():
			return _failed("replay step %d produced non-canonical data" % index)
		if String(entry["state_hash"]) != state_hash \
				or String(entry["event_hash"]) != event_hash \
				or String(entry["diagnostics_hash"]) != diagnostics_hash \
				or entry["events"] != events \
				or entry["diagnostics"] != diagnostics \
				or entry["policy_trace"] != policy_trace:
			return _failed("replay step %d differs from the RT reducer" % index)
		state = next_state

	var final_hash := StateHash.of(state)
	if String(recording["final_state_hash"]) != final_hash:
		return _failed("replay final state hash differs from the RT reducer")
	_freeze_tree(state)
	return {"ok": true, "state": state, "final_state_hash": final_hash, "diagnostic": ""}


static func _valid_step_shape(entry: Dictionary, index: int) -> bool:
	if typeof(entry.get("step_index", null)) != TYPE_INT \
			or int(entry["step_index"]) != index \
			or typeof(entry.get("tick_before", null)) != TYPE_INT \
			or typeof(entry.get("state_hash", null)) != TYPE_STRING \
			or typeof(entry.get("event_hash", null)) != TYPE_STRING \
			or typeof(entry.get("diagnostics_hash", null)) != TYPE_STRING:
		return false
	var commands: Array = entry["commands"]
	for command in commands:
		if typeof(command) != TYPE_DICTIONARY:
			return false
	var trace: Dictionary = entry["policy_trace"]
	if trace.size() != EMPTY_POLICY_TRACE.size() \
			or typeof(trace.get("evaluation_deltas", null)) != TYPE_ARRAY \
			or typeof(trace.get("policy_commands", null)) != TYPE_ARRAY:
		return false
	for delta in trace["evaluation_deltas"]:
		if typeof(delta) != TYPE_DICTIONARY:
			return false
	for policy_command in trace["policy_commands"]:
		if typeof(policy_command) != TYPE_DICTIONARY:
			return false
	for event in entry["events"]:
		if typeof(event) != TYPE_DICTIONARY:
			return false
	for diagnostic in entry["diagnostics"]:
		if typeof(diagnostic) != TYPE_STRING:
			return false
	return true


static func _failed(reason: String) -> Dictionary:
	return {"ok": false, "state": {}, "final_state_hash": "", "diagnostic": reason}


static func _freeze_tree(value: Variant) -> void:
	if typeof(value) == TYPE_DICTIONARY:
		var dictionary: Dictionary = value
		for key in dictionary:
			_freeze_tree(dictionary[key])
		dictionary.make_read_only()
	elif typeof(value) == TYPE_ARRAY:
		var array: Array = value
		for item in array:
			_freeze_tree(item)
		array.make_read_only()
