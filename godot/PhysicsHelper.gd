#GLOBAL
extends Node

func _ready() -> void:
    #PhysicsManager.global_gravity = Vector3(0, -1, 0)
    await get_tree().create_timer(1).timeout
    PhysicsManager.log_all()

func _process(delta: float) -> void:
    PhysicsManager.update_node_positions(delta)
