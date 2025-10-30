extends Node3D

@export var spawn_delay: float = 0.5
@export var use_spatial: bool = false

@export var use_amount: bool = true
@export_category("Amount")
@export var ball_amount: int = 50

@export_category("FPS")
@export var min_fps: float = 5.0
@export var trigger_duration: float = 2.0

@onready var fps: Label = $FPS
@onready var amount: Label = $Amount
const BALL = preload("uid://6oorrwong1q4")

var obj_amount: int = 0
var run_time: float = 0.0

func _ready() -> void:
	if use_amount:
		amount_mode()
	else:
		fps_mode()

func update_info():
	fps.text = "FPS: " + str(Engine.get_frames_per_second()).pad_decimals(1)
	amount.text = "Amount: " + str(obj_amount)


func amount_mode():
	while obj_amount < ball_amount:
		spawn_ball()
		update_info()
		await get_tree().create_timer(spawn_delay).timeout

var fps_too_low = false
var break_fps = false
func fps_mode():
	while not break_fps:
		spawn_ball()
		update_info()
		await get_tree().create_timer(spawn_delay).timeout


var timer: float = 0.0
func _process(delta: float) -> void:
	run_time += delta
	if use_amount: return
	if fps_too_low:
		timer += delta
		if timer >= trigger_duration:
			break_fps = true
	else:
		timer = 0.0

func spawn_ball():
	var instance: Node3D = BALL.instantiate()
	add_child(instance)
	instance.global_position = Vector3(0, 5 + ((obj_amount % 2) * 2), 0)
	obj_amount += 1

func end():
	print("ran for: " + str(run_time))
	print("FPS: " + str(Engine.get_frames_per_second()))
	print("Object amount: " + str(obj_amount))
	get_tree().quit()
