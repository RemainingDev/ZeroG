extends Node
class_name LineDrawer

func draw_line(pos1: Vector3, pos2: Vector3,mat: Material, persist_s = 1):
	var mesh_instance := MeshInstance3D.new()
	var immediate_mesh := ImmediateMesh.new()

	mesh_instance.mesh = immediate_mesh
	mesh_instance.cast_shadow = GeometryInstance3D.SHADOW_CASTING_SETTING_OFF

	immediate_mesh.surface_begin(Mesh.PRIMITIVE_LINES, mat)
	immediate_mesh.surface_add_vertex(pos1)
	immediate_mesh.surface_add_vertex(pos2)
	immediate_mesh.surface_end()

	return await final_cleanup(mesh_instance, persist_s)

func final_cleanup(mesh_instance: MeshInstance3D, persist_s: float):
	add_child(mesh_instance)
	if persist_s == 1:
		await get_tree().physics_frame
		mesh_instance.queue_free()
	elif persist_s > 0:
		await get_tree().create_timer(persist_s).timeout
		mesh_instance.queue_free()
	else:
		return mesh_instance

func draw_path(start_pos: Vector3, path: Array[Vector3], mat: Material = null, persitst_s = 1):
	if path.size() <= 1: return
	draw_line(start_pos, path[0], mat, persitst_s)
	for i in range(1, path.size()):
		draw_line(path[i - 1], path[i], mat, persitst_s)
