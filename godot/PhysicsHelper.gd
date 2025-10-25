#GLOBAL
extends Node

func _ready() -> void:
	#PhysicsManager.global_gravity = Vector3(0, 0, 0)
	await get_tree().create_timer(1).timeout

func _physics_process(delta: float) -> void:
	PhysicsManager.update_physics(delta)
