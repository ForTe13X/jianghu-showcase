@tool
extends EditorPlugin

const RAW_RECEIPT_EXPORT := preload("res://addons/jianghu_raw_receipts/raw_receipt_export.gd")

var _export_plugin: EditorExportPlugin


func _enter_tree() -> void:
	_export_plugin = RAW_RECEIPT_EXPORT.new()
	add_export_plugin(_export_plugin)


func _exit_tree() -> void:
	if _export_plugin != null:
		remove_export_plugin(_export_plugin)
		_export_plugin = null
