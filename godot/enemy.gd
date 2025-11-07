extends Node3D

@export var bullet: PackedScene
@export var cooldown: float = 3
@export var bullet_speed: float = 2
@export var player: Player
var aim: AimHelper

func _ready() -> void:
	aim = AimHelper.new()
	shoot_loop()

func shoot_loop():
	while true:
		await get_tree().create_timer(cooldown).timeout
		shoot()


func shoot():
	var angle = aim.get_direction_hill_climb(PhysicsHelper.player_path, global_position, bullet_speed, 5, 15, 1.0)

	if angle == Vector3.ZERO:
		print("CANNOT FIND SHOT")
	else:
		var instance = bullet.instantiate() as PhysicsObject
		get_tree().root.add_child(instance)
		instance.global_position = global_position
		instance.apply_force(angle * bullet_speed, false)
