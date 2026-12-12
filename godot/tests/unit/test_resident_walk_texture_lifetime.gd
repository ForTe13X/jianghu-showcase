extends GutTest
## Resource ownership across deferred rendering, not a native pixel/art claim.
## Reference-count deltas prevent other ResourceLoader users masking a lost owner.

const Town := preload("res://labs/skeleton_lab/screens/qinghe_town/qinghe_town.gd")
const Board := preload("res://game/battle/local_civilian_board.gd")
const WALK_PATHS := [
	"res://labs/skeleton_lab/assets/qinghe_town_v3/actor_a_he_walk6.png",
	"res://labs/skeleton_lab/assets/qinghe_town_v3/actor_lin_wan_walk6.png",
]


func test_town_retains_walk_textures_across_frames_and_releases_its_ownership() -> void:
	for path: String in WALK_PATHS:
		await _assert_retained_walk_texture(Town.new(), path)


func test_board_retains_walk_textures_across_frames_and_releases_its_ownership() -> void:
	for path: String in WALK_PATHS:
		await _assert_retained_walk_texture(Board.new(), path)


func _assert_retained_walk_texture(owner: Node, path: String) -> void:
	# Keep a baseline strong reference only while measuring the added owner.
	# Existing preloads or another live renderer may own this same cached resource.
	var baseline: Texture2D = load(path)
	assert_true(baseline != null, "genuine admitted walk atlas must load: " + path)
	if baseline == null:
		owner.free()
		return
	var identity := baseline.get_instance_id()
	var baseline_count := baseline.get_reference_count()
	var observer: WeakRef = weakref(baseline)
	var selected := owner.call("_resident_walk_texture", path) as Texture2D
	assert_true(selected != null, "renderer must return the admitted walk texture")
	if selected == null:
		owner.free()
		return
	assert_eq(selected.get_instance_id(), identity, "renderer reuses the genuine loaded resource")
	selected = null
	assert_eq(baseline.get_reference_count(), baseline_count + 1,
		"renderer must retain one strong reference after the getter returns")

	var repeated := owner.call("_resident_walk_texture", path) as Texture2D
	assert_true(repeated != null, "repeated selection must keep the walk texture")
	if repeated != null:
		assert_eq(repeated.get_instance_id(), identity, "repeat selection reuses the same atlas")
	repeated = null
	assert_eq(baseline.get_reference_count(), baseline_count + 1,
		"repeat selection must not accumulate another retained reference")

	# No test-local strong reference crosses this frame. WeakRef cannot keep the
	# Resource alive; the count checks also catch ownership hidden by other users.
	baseline = null
	await get_tree().process_frame
	var retained := observer.get_ref() as Texture2D
	assert_true(retained != null, "walk texture remains alive while its renderer exists")
	if retained == null:
		owner.free()
		return
	assert_eq(retained.get_instance_id(), identity, "the original resource survives the frame")
	assert_eq(retained.get_reference_count(), baseline_count + 1,
		"the renderer still owns exactly one reference after the frame")

	var before_free := retained.get_reference_count()
	owner.free()
	assert_eq(retained.get_reference_count(), before_free - 1,
		"renderer teardown releases its walk-texture reference")
	assert_eq(retained.get_reference_count(), baseline_count,
		"unrelated cache owners remain exactly at the original baseline")
