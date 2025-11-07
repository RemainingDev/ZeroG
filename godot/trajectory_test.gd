extends Node3D

@export var player: Player
@export var vel: Vector3
@export var mat: Material
@onready var line_drawer: LineDrawer = $line_drawer
var predictor: TrajectoryPredictor
var positions: Array[Vector3]
var startpos: Vector3

func _ready() -> void:
	predictor = TrajectoryPredictor.new()
	if player:
		player.velocity = vel
		startpos = player.global_position
	predictor.start_prediction(player.global_position, player.velocity, 55, 1.0 / 60, 0.05)
	positions.append_array(predictor.advance_prediction(1))

func _physics_process(delta: float) -> void:
	draw_line()
	if predictor.done:
		#return
		PhysicsManager.update_physics(delta)
		return
	positions.append_array(predictor.advance_prediction(4))
	if predictor.done:
		print(positions.size())

func draw_line():
	line_drawer.draw_path(startpos, positions, mat)
