use godot::classes::Engine;
use godot::classes::notify::Node3DNotification;
use godot::obj::WithBaseField;
use godot::prelude::*;

use crate::physics_manager::PhysicsManager;

#[derive(GodotClass)]
#[class(tool, base=Node3D)]
pub struct GravityWell {
    base: Base<Node3D>,
    #[export] #[var(get, set = set_radius)]
    radius: f64,
    #[export]
    gravity: f64,
    #[export] #[var(get, set = set_color)]
    gizmo_color: Color,
    id : u16,
}

#[godot_api]
impl INode3D for GravityWell {
    fn init(base: Base<Node3D>) -> Self {
        Self { base, radius: 1.0, gravity: 1.0, gizmo_color: Color{ r: 0.5, g: 0.0, b: 0.7, a: 0.1 }, id: 0}
    }
    fn enter_tree(&mut self) {
        if Engine::singleton().is_editor_hint() {
            return;
        }
        let mut manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        self.id = manager.bind_mut().add_gravity_well(self.to_gd());
    }
    
    fn on_notification(&mut self, notification: Node3DNotification) {
        if Engine::singleton().is_editor_hint() {
            return;
        }
        if notification == Node3DNotification::PREDELETE {
            let mut manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
            manager.bind_mut().remove(self.id.clone());
        }
    }
}

#[godot_api]
impl GravityWell {
    pub fn get_gravity_at_pos(&self, pos: Vector3) -> Vector3 {
        if pos.distance_to(self.base().get_global_position()) > self.radius as f32{//Out of range
            return Vector3{ x: 0.0, y: 0.0, z: 0.0 };
        }else {
            return (pos - self.base().get_global_position()).normalized_or_zero() * self.gravity as f32;
        }
    }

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
