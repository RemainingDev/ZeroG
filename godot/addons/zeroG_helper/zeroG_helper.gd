@tool
extends EditorPlugin
const SphereGizmo = preload("res://addons/zeroG_helper/sphere_gizmo.gd")
var sphere_gizmo = SphereGizmo.new()

func _enter_tree() -> void:
    # Initialization of the plugin goes here.
    add_node_3d_gizmo_plugin(sphere_gizmo)

func _exit_tree() -> void:
    # Clean-up of the plugin goes here.
    remove_node_3d_gizmo_plugin(sphere_gizmo)
