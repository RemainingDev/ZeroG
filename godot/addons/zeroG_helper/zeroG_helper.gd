@tool
extends EditorPlugin
const SphereColliderGizmo = preload("res://addons/zeroG_helper/sphere_collider_gizmo.gd")
var sphere_gizmo = SphereColliderGizmo.new()

const GravityWellGizmo = preload("res://addons/zeroG_helper/gravity_well_gizmo.gd")
var well_gizmo = GravityWellGizmo.new()

func _enter_tree() -> void:
	# Initialization of the plugin goes here.
	add_node_3d_gizmo_plugin(sphere_gizmo)
	add_node_3d_gizmo_plugin(well_gizmo)

func _exit_tree() -> void:
	# Clean-up of the plugin goes here.
	remove_node_3d_gizmo_plugin(sphere_gizmo)
	remove_node_3d_gizmo_plugin(well_gizmo)
