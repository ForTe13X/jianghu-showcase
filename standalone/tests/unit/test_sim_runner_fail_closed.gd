extends GutTest
## sim_runner 的确定性 fail-closed 边界与真实 authored batch 合约。

const RUNNER := preload("res://labs/combat_lab/sim/sim_runner.gd")
const HASH_A := "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
const HASH_B := "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"

var _libs: Dictionary
var _case_manifest: Dictionary
var _archetype_roles: Dictionary


func before_all() -> void:
	_libs = BattleAssembler.load_libs()
	_case_manifest = SimAnalysis.load_case_manifest()
	_archetype_roles = SimAnalysis.load_archetype_roles()
	assert_false(_libs.is_empty(), "authored combat libs must load")
	assert_false(_case_manifest.is_empty(), "authored case manifest must load")
	assert_false(_archetype_roles.is_empty(), "authored archetype roles must load")


func _assert_pair_error(result: Dictionary, scenario: String, seed: int) -> void:
	assert_eq(result.keys(), ["error"])
	var message := String(result["error"])
	assert_false(message.is_empty())
	assert_true(message.contains(scenario))
	assert_true(message.contains(str(seed)))


func test_equal_pair_returns_exact_empty_success() -> void:
	var result := RUNNER.validate_determinism_pair("duel_standoff", 101, {"final_state_hash": HASH_A}, {"final_state_hash": HASH_A})
	assert_eq(result, {})


func test_different_pair_fails_closed_with_context() -> void:
	var result := RUNNER.validate_determinism_pair("ctx_demo", 7007, {"final_state_hash": HASH_A}, {"final_state_hash": HASH_B})
	_assert_pair_error(result, "ctx_demo", 7007)


func test_missing_hash_on_either_report_fails_closed() -> void:
	_assert_pair_error(RUNNER.validate_determinism_pair("missing_first", 11, {}, {"final_state_hash": HASH_A}), "missing_first", 11)
	_assert_pair_error(RUNNER.validate_determinism_pair("missing_repeat", 12, {"final_state_hash": HASH_A}, {}), "missing_repeat", 12)


func test_wrong_hash_type_fails_closed() -> void:
	_assert_pair_error(RUNNER.validate_determinism_pair("wrong_type_first", 13, {"final_state_hash": 7}, {"final_state_hash": HASH_A}), "wrong_type_first", 13)
	_assert_pair_error(RUNNER.validate_determinism_pair("wrong_type_repeat", 15, {"final_state_hash": HASH_A}, {"final_state_hash": 7}), "wrong_type_repeat", 15)


func test_empty_hash_fails_closed() -> void:
	_assert_pair_error(RUNNER.validate_determinism_pair("empty_first", 14, {"final_state_hash": ""}, {"final_state_hash": HASH_A}), "empty_first", 14)
	_assert_pair_error(RUNNER.validate_determinism_pair("empty_repeat", 16, {"final_state_hash": HASH_A}, {"final_state_hash": ""}), "empty_repeat", 16)


func test_authored_batch_has_success_shape_and_determinism_cap() -> void:
	var batch: Dictionary = RUNNER._run_batch("duel_standoff", _libs, 1, 33, false, false, _case_manifest, _archetype_roles)
	assert_false(batch.has("error"), String(batch.get("error", "authored batch failed")))
	assert_eq(batch.keys().size(), 4)
	for key in ["setup", "meta", "agg", "per_run"]:
		assert_true(batch.has(key), "batch shape missing %s" % key)
	var meta: Dictionary = batch["meta"]
	assert_eq(int(meta["determinism"]["checked"]), 32)
	assert_eq(int(meta["determinism"]["identical"]), 32)
	assert_eq((batch["per_run"] as Array).size(), 33)


func test_balance_assertion_status_does_not_gate_authored_batch() -> void:
	var batch: Dictionary = RUNNER._run_batch("encircle_breakout_baseline", _libs, 1, 1, false, false, _case_manifest, _archetype_roles)
	assert_false(batch.has("error"), "reporting a failed balance assertion must not abort the batch")
	var aggregate: Dictionary = batch["agg"]
	var failed_assertion := false
	for item in aggregate.get("assertions", []):
		if String((item as Dictionary).get("verdict", "")) == SimAnalysis.V_FAIL:
			failed_assertion = true
	assert_true(failed_assertion, "one-run normal-breakout balance assertion should remain observable as V_FAIL")
