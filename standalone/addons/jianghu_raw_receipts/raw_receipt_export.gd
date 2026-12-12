@tool
extends EditorExportPlugin

## These optional runtime visual admissions check exact PNG and provenance bytes
## with FileAccess. Godot otherwise exports only their imported texture data.
const RECEIPT_ROOTS := [
	"res://labs/skeleton_lab/assets/qinghe_battle_runtime_v1/",
	"res://labs/skeleton_lab/assets/qinghe_teahouse_room_runtime_v1/",
]
const SOURCE_IMPORT_ROOT := "res://runtime_receipts/source_imports/"


func _get_name() -> String:
	return "JianghuRawRuntimeReceipts"


func _export_begin(_features: PackedStringArray, _is_debug: bool,
		_path: String, _flags: int) -> void:
	for receipt_root in RECEIPT_ROOTS:
		_add_receipt_directory(receipt_root)


func _add_receipt_directory(path: String) -> void:
	var directory := DirAccess.open(path)
	if directory == null:
		push_error("Missing runtime receipt directory: " + path)
		return
	var files := directory.get_files()
	files.sort()
	for file_name in files:
		if not file_name.ends_with(".png") and not file_name.ends_with(".png.import") \
				and file_name != "PROVENANCE.md":
			continue
		var source_path := path + file_name
		var bytes := FileAccess.get_file_as_bytes(source_path)
		if bytes.is_empty():
			push_error("Empty runtime receipt file: " + source_path)
			continue
		# Godot generates a shortened .import entry for imported textures. Keep
		# the original pinned sidecar at a separate virtual path for validation.
		var export_path := source_path
		if file_name.ends_with(".png.import"):
			export_path = SOURCE_IMPORT_ROOT + source_path.trim_prefix("res://")
		add_file(export_path, bytes, false)
	var subdirectories := directory.get_directories()
	subdirectories.sort()
	for name in subdirectories:
		_add_receipt_directory(path + name + "/")
