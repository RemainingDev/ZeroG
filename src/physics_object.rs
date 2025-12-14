use godot::classes::Engine;
use godot::classes::notify::Node3DNotification;
use godot::obj::WithBaseField;
use godot::prelude::*;

use crate::physics_manager::PhysicsManager;

#[derive(GodotClass)]
#[class(base=Node3D)]
pub struct PhysicsObject {
    base: Base<Node3D>,
    #[export]
    velocity: Vector3,
    #[export] #[var(get, set = set_mass)]
    mass: f64,
    #[var]
    inv_mass: f64,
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
    pub id: u16,
    pub collider_id: Option<u16>
    //Axis lock missing
}

#[godot_api]
impl INode3D for PhysicsObject {

    fn init(base: Base<Node3D>) -> Self {
        Self {base,velocity:Vector3::ZERO,mass:1.0,friction:0.0,max_velocity:Vector3::ZERO,gravity_affect:1.0,id:0,x_axis:false,y_axis:false,z_axis:false,collider_id:None, inv_mass: 1.0 }
    }

    fn on_notification(&mut self, notification: Node3DNotification) {
        let mut manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();

        if manager.bind().get_automatic_registering() && notification == Node3DNotification::ENTER_TREE {
            self.register_to_manager();
        }

        if notification == Node3DNotification::PREDELETE {
            manager.bind_mut().remove(self.id.clone());
        }
    }
}

#[godot_api]
impl PhysicsObject {
    #[func]
    pub fn apply_force(&mut self, force: Vector3, use_mass: bool) {
        if use_mass {
            self.velocity += force / self.mass as f32;
        }
        else {
            self.velocity += force;
        }
        

        if (self.max_velocity != Vector3{x: 0.0, y: 0.0, z: 0.0}) {
            self.velocity = self.velocity.clamp(-self.max_velocity, self.max_velocity)
        }
        
        if self.x_axis {
            self.velocity.x = 0.0;
        }
        if self.y_axis {
            self.velocity.y = 0.0;
        }
        if self.z_axis {
            self.velocity.z = 0.0;
        }
    }
    
    #[func]
    pub fn decrease_velocity(&mut self, amount: f64) {
        if amount == 0.0 {return;}
        self.velocity = self.velocity.move_toward(Vector3{ x: 0.0, y: 0.0, z: 0.0}, amount as f32)
    }

    #[func]
    pub fn set_mass(&mut self, value: f64) {
        self.mass = value;
        self.inv_mass = if self.mass > 0.0 { 1.0 / self.mass } else { 0.0 }
    }
    
    #[func]
    fn register_to_manager(&mut self) {
        let mut manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        self.id = manager.bind_mut().add_physics_object(self.to_gd());
        self.set_mass(self.mass);
    }
}
