extends EditorNode3DGizmoPlugin

func _has_gizmo(for_node_3d: Node3D) -> bool:
    if for_node_3d is SphereCollider:
        create_material("main", Color(1,1,0, 0.3))
        return true
    
    return false


func _get_gizmo_name():
    return "SphereGizmo"

func _redraw(gizmo):
    gizmo.clear()
    var collision_sphere = gizmo.get_node_3d() as SphereCollider
    
    if collision_sphere.gizmo_color != get_material("main").albedo_color:
        create_material("main", collision_sphere.gizmo_color)
    
    # Create a primitive sphere mesh
    var sphere_mesh = SphereMesh.new()
    sphere_mesh.radius = collision_sphere.radius
    sphere_mesh.height = collision_sphere.radius * 2.0 # sphere is just a squashed capsule otherwise
    sphere_mesh.radial_segments = 16
    sphere_mesh.rings = 8
    
    # Add it to the gizmo
    gizmo.add_mesh(sphere_mesh, get_material("main", gizmo))
