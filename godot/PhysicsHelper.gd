#GLOBAL
extends Node

func _ready() -> void:
	await get_tree().create_timer(1).timeout

func _physics_process(delta: float) -> void:
	PhysicsManager.update_physics(delta)
