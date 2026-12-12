@tool
class_name SkeletonInteractionAnchor
extends Marker2D
## A placed interaction point. Catalog IDs remain the semantic source of truth.

@export var action_id := ""
@export var action_label := ""
@export var action_kind := ""
@export var actor_name := ""
@export var interaction_radius := 58.0
@export var interaction_enabled := true

@onready var _hint: Label = %Hint

func _ready() -> void:
	set_meta("action_id", action_id)
	set_meta("label", action_label)
	set_meta("kind", action_kind)
	set_meta("actor_name", actor_name)
	if is_instance_valid(_hint):
		_hint.text = action_label
		_hint.visible = false

func set_focused(focused: bool) -> void:
	if is_instance_valid(_hint):
		_hint.visible = focused and not action_label.is_empty()

func _get_configuration_warnings() -> PackedStringArray:
	var warnings := PackedStringArray()
	if action_id.is_empty():
		warnings.append("Assign the existing catalog action_id.")
	if action_label.is_empty():
		warnings.append("Assign an editor preview label.")
	if interaction_radius <= 0.0:
		warnings.append("interaction_radius must be positive.")
	return warnings
