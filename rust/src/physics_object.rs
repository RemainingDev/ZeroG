use godot::classes::Engine;
use godot::obj::WithBaseField;
use godot::prelude::*;

use crate::physics_manager::PhysicsManager;

#[derive(GodotClass)]
#[class(base=Node3D)]
pub struct PhysicsObject {
    base: Base<Node3D>,
    #[var]
    velocity: Vector3,
    #[export]
    mass: f64,
    #[export]
    friction: f64,
    #[export]
    max_velocity: Vector3,
    #[export]
    gravity_affect: f64,
    #[export_group(name="Axis lock")]
    #[export]
    x_axis: bool,
    #[export]
    y_axis: bool,
    #[export]
    z_axis: bool,
    pub id: i64,
    //Axis lock missing
}

#[godot_api]
impl INode3D for PhysicsObject {

    fn init(base: Base<Node3D>) -> Self {
        Self {base,velocity:Vector3::ZERO,mass:1.0,friction:0.0,max_velocity:Vector3::ZERO,gravity_affect:1.0,id:0, x_axis: false, y_axis: false, z_axis: false }
    }

    fn enter_tree(&mut self) {
        let mut manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        self.id = manager.bind_mut().add_physics_object(self.to_gd());

    }
    fn exit_tree(&mut self) {
        let mut manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        manager.bind_mut().remove(self.id.clone());
    }
}

#[godot_api]
impl PhysicsObject {
    #[func]
    pub fn apply_force(&mut self, force: Vector3) {
        let mass32 = self.mass as f32;
        self.velocity.x += force.x / mass32;
        self.velocity.y += force.y / mass32;
        self.velocity.z += force.z / mass32;
        if (self.max_velocity != Vector3{x: 0.0, y: 0.0, z: 0.0}) {
            self.velocity = self.velocity.clamp(-self.max_velocity, self.max_velocity)
        }
    }
    #[func]
    pub fn decrease_velocity(&mut self, amount: f64) {
        if amount == 0.0 {return;}
        self.velocity = self.velocity.move_toward(Vector3{ x: 0.0, y: 0.0, z: 0.0}, amount as f32)
    }
}
