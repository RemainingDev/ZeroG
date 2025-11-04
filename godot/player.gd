extends PhysicsObject
class_name Player

@export var thrust = 0.5
@export var boost = 1
@export var rotation_speed = 2

@onready var line_drawer_rk_4: LineDrawer = $LineDrawerRK4
@onready var line_drawer_euler: LineDrawer = $LineDrawerEuler

@export var prediction_line_mat_rk4: Material
@export var prediction_line_mat_euler: Material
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

	var predictor = TrajectoryPredictor.new()
	predictor.start_prediction(global_position, Vector3.ZERO,25,0.1)
	predictor.advance_prediction(10)
	var positions_rk4 := PhysicsManager.simulate_trajectory_path_rk4(global_position, velocity, 25, 0.1)
	var positions_euler := PhysicsManager.simulate_trajectory_path_euler(global_position, velocity, 25, 0.1)
	for i in range(positions_euler.size()):
		if (i == 0):
			line_drawer_euler.draw_line(global_position, positions_euler[i], prediction_line_mat_euler)
		else:
			line_drawer_euler.draw_line(positions_euler[i - 1], positions_euler[i], prediction_line_mat_euler)
	for i in range(positions_rk4.size()):
		if (i == 0):
			line_drawer_rk_4.draw_line(global_position, positions_rk4[i], prediction_line_mat_rk4)
		else:
			line_drawer_rk_4.draw_line(positions_rk4[i - 1], positions_rk4[i], prediction_line_mat_rk4)
