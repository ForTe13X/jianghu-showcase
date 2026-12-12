class_name QingheTownSite
extends Node2D
## Reusable enterable site shell. The site/floor descriptor is a read-only
## projection from TownLayout; this scene owns no transition or collision rule.

@onready var _floor_layer := $Floor as Node2D
@onready var _architecture_layer := $Architecture as Node2D

var site_id := ""
var floor_id := ""

func configure(entry: Dictionary, requested_floor_id: String) -> void:
	var checked := QingheTownLayout.validated_site_floor(String(entry.get("id", "")),
		requested_floor_id)
	if not bool(checked["valid"]):
		site_id = ""
		floor_id = ""
		visible = false
		return
	site_id = String(checked["site_id"])
	floor_id = String(checked["floor_id"])
	var authored_entry := QingheTownLayout.building(site_id)
	visible = not authored_entry.is_empty()
	_floor_layer.call("configure", authored_entry, floor_id)
	_architecture_layer.call("configure", authored_entry, floor_id)

