#GLOBAL
extends Node

var r = false

var player_path: Array[Vector3]

func _ready() -> void:
	PhysicsManager.start_spatial_partitioning(5.0)
	await get_tree().create_timer(1).timeout

func _physics_process(delta: float) -> void:
	PhysicsManager.update_physics(delta)
