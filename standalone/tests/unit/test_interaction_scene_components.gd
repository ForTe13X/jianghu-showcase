extends GutTest

const ANCHOR_SCENE := preload("res://labs/skeleton_lab/screens/encounter/components/interaction_anchor.tscn")
const ACTOR_SCENE := preload("res://labs/skeleton_lab/screens/encounter/components/patrol_actor.tscn")
const MAP_SCENE := preload("res://labs/skeleton_lab/screens/encounter/maps/bamboo_pass.tscn")

func test_keyboard_and_pointer_share_exact_58px_catalog_anchor_resolution() -> void:
	var root := Node2D.new()
	add_child_autofree(root)
	var origin := Marker2D.new()
	origin.position = Vector2.ZERO
	root.add_child(origin)
	var near_anchor := ANCHOR_SCENE.instantiate() as SkeletonInteractionAnchor
	near_anchor.action_id = "near_existing"
	near_anchor.action_label = "near"
	near_anchor.position = Vector2(40, 0)
	root.add_child(near_anchor)
	var far_anchor := ANCHOR_SCENE.instantiate() as SkeletonInteractionAnchor
	far_anchor.action_id = "far_existing"
	far_anchor.action_label = "far"
	far_anchor.position = Vector2(59, 0)
	root.add_child(far_anchor)
	var controller := SkeletonInteractionController.new()
	root.add_child(controller)
	var anchors: Array[SkeletonInteractionAnchor] = [near_anchor, far_anchor]
	controller.configure(origin, anchors)
	await get_tree().process_frame
	assert_eq(controller.nearest_target(), near_anchor)
	var emitted: Array[String] = []
	controller.interaction_requested.connect(func(anchor: SkeletonInteractionAnchor) -> void:
		emitted.append(anchor.action_id))
	assert_true(controller.request_interaction())
	assert_true(controller.request_pointer_target(near_anchor))
	assert_false(controller.request_pointer_target(far_anchor))
	assert_eq(emitted, ["near_existing", "near_existing"],
		"E and pointer both request the nearest existing anchor through the same checked path")
	origin.position = Vector2(0, 0)
	near_anchor.position = Vector2(58, 0)
	far_anchor.position = Vector2(88, 0)
	assert_true(controller.request_interaction(), "the exact 58px boundary is inclusive")
	origin.position = Vector2(-0.1, 0)
	assert_false(controller.request_interaction(), "outside the exact radius is rejected")

func test_patrol_actor_scene_moves_only_its_presentation_root() -> void:
	var actor := ACTOR_SCENE.instantiate() as SkeletonPatrolActor
	actor.actor_name = "test actor"
	actor.patrol_points = PackedVector2Array([Vector2.ZERO, Vector2(10, 0)])
	actor.patrol_speed = 10.0
	actor.process_mode = Node.PROCESS_MODE_DISABLED
	var parent := Node2D.new()
	add_child_autofree(parent)
	parent.add_child(actor)
	await get_tree().process_frame
	var before := actor.position
	actor._process(0.5)
	assert_eq(actor.position, Vector2(5, 0))
	assert_ne(actor.position, before)
	assert_eq(actor.linked_action_id, "",
		"this visual component does not assign actions or change canonical rewards")

func test_actor_bound_anchor_follows_the_instanced_patrol_visual() -> void:
	var map := MAP_SCENE.instantiate() as Node2D
	map.process_mode = Node.PROCESS_MODE_DISABLED
	add_child_autofree(map)
	await get_tree().process_frame
	var actor := map.get_node("Props/Actor_采药人") as SkeletonPatrolActor
	actor.process_mode = Node.PROCESS_MODE_DISABLED
	var anchor := map.get_node("ActionAnchors/talk") as SkeletonInteractionAnchor
	var offset := anchor.global_position - actor.global_position
	var distant_origin := Node2D.new()
	distant_origin.position = Vector2.ZERO
	map.add_child(distant_origin)
	var controller := SkeletonInteractionController.new()
	map.add_child(controller)
	var anchors: Array[SkeletonInteractionAnchor] = [anchor]
	var actors: Array[SkeletonPatrolActor] = [actor]
	controller.configure(distant_origin, anchors, actors)
	actor._process(0.5)
	controller._process(0.0)
	assert_eq(anchor.global_position, actor.global_position + offset)
	assert_ne(actor.global_position, Vector2(930, 615))
