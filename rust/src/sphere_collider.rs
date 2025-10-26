use godot::classes::Engine;
use godot::obj::WithBaseField;
use godot::prelude::*;

use crate::physics_manager::PhysicsManager;

#[derive(GodotClass)]
#[class(tool, base=Node3D)]
pub struct SphereCollider {
    base: Base<Node3D>,
    #[export] #[var(get, set = set_radius)]
    radius: f64,
    #[export]
    solid: bool,
    #[export]
    is_static: bool,
    #[export] #[var(get, set = set_color)]
    gizmo_color: Color,
    id: i64,
}

#[godot_api]
impl INode3D for SphereCollider {

    fn init(base: Base<Node3D>) -> Self {
        Self { base, radius: 1.0, solid: false, is_static: false, gizmo_color: Color{ r: 0.0, g: 0.4, b: 0.4, a: 0.1 }, id: 0 }
    }

    fn enter_tree(&mut self) {
        if Engine::singleton().is_editor_hint() {
            return;
        }
        let mut manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        self.id = manager.bind_mut().add_sphere_collider(self.to_gd());
    }
    fn exit_tree(&mut self) {
        if Engine::singleton().is_editor_hint() {
            return;
        }
        let mut manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        manager.bind_mut().remove(self.id);
    }
}

#[godot_api]
impl SphereCollider {
    #[func]
    pub fn set_radius(&mut self, value: f64) {
        self.radius = value;
        self.base_mut().update_gizmos();
    }

    #[func]
    pub fn set_color(&mut self, value: Color)
    {
        self.gizmo_color = value;
        self.base_mut().update_gizmos();
    }
}
