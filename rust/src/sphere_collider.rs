use godot::classes::Engine;
use godot::classes::notify::Node3DNotification;
use godot::obj::WithBaseField;
use godot::prelude::*;

use crate::physics_manager::PhysicsManager;
use crate::physics_object::{PhysicsObject};

#[derive(GodotClass)]
#[class(tool, base=Node3D)]
pub struct SphereCollider {
    base: Base<Node3D>,
    #[export] #[var(get, set = set_radius)]
    radius: f64,
    #[export]
    bounciness: f64,
    #[export]
    solid: bool,
    #[export] #[var(get, set = set_color)]
    gizmo_color: Color,
    #[var]
    physics_object: Option<Gd<PhysicsObject>>,
    #[var]
    id: u16,
}

#[godot_api]
impl INode3D for SphereCollider {

    fn init(base: Base<Node3D>) -> Self {
        Self {
            base,
            radius: 1.0,
            solid: true,
            gizmo_color: Color{r:0.0,g:0.4,b:0.4,a:0.1},
            id: 0,
            physics_object: None,
            bounciness: 0.0 
        }
    }

    fn enter_tree(&mut self) {
        if Engine::singleton().is_editor_hint() {
            return;
        }
        let mut manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        self.id = manager.bind_mut().add_sphere_collider(self.to_gd());
        //find possible Physicsobject parent
        if let Some(parent) = self.base().get_parent() {
            if let Ok(mut physics_obj) = parent.try_cast::<PhysicsObject>() {
                physics_obj.bind_mut().collider_id = Some(self.id);
                self.physics_object = Some(physics_obj);
            }else {
                self.physics_object = None;
            }
        }else {
            self.physics_object = None;
        }
        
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
impl SphereCollider {

    #[signal]
    pub fn on_collision(other: Gd<SphereCollider>);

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
