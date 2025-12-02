extends PhysicsObject
class_name Player

@export var thrust = 0.5
@export var boost = 1
@export var rotation_speed = 2

@onready var line_drawer_rk_4: LineDrawer = $LineDrawerRK4

@export var prediction_line_mat_rk4: Material
var rotation_direction = 0.0

func get_input(delta: float):
	rotation_direction = Input.get_axis("right", "left")
	var axis: float = Input.get_axis("up", "down")

	if Input.is_action_pressed("secondary"):
		apply_force((basis.z * axis * boost) * delta, true)
	else:
		apply_force((basis.z * axis * thrust) * delta, true)
		if Input.is_action_pressed("special"):
			decrease_velocity((thrust * 2) * delta)


func _process(delta: float) -> void:
	get_input(delta)
	rotate_z(rotation_direction * rotation_speed * delta)
	move_prediction()

func move_prediction():
	if velocity == Vector3.ZERO: return
	PhysicsHelper.player_path = PhysicsManager.simulate_trajectory_path_rk4(global_position, velocity, 20, 0.1)
	line_drawer_rk_4.draw_path(global_position, PhysicsHelper.player_path, prediction_line_mat_rk4)
