use godot::obj::WithBaseField;
use godot::prelude::*;

use crate::gravity_well::GravityWell;
use crate::physics_object::PhysicsObject;
use crate::sphere_collider::SphereCollider;

#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct PhysicsManager {
    base: Base<Node>,
    #[var]
    global_gravity: Vector3,
    physics_objects: Vec<Gd<PhysicsObject>>,
    gravity_wells: Vec<Gd<GravityWell>>,
    collider: Vec<Gd<SphereCollider>>,
    to_remove: Vec<i64>,
    id_count: i64,
}

#[godot_api]
impl PhysicsManager {

    #[func]
    fn scene_reload(&mut self) {
        self.physics_objects.clear();
        self.collider.clear();
        self.gravity_wells.clear();
    }
    #[func]
    fn update_physics(&mut self, delta: f64) {

        self.remove_objects();
        
        //Update Position
        for index in 0..self.physics_objects.len() {
            let obj = self.physics_objects.get(index).unwrap().bind();
            let object_position = obj.base().get_global_position();

            let gravity = self.calculate_total_gravity(object_position) * obj.get_gravity_affect() as f32;
            let friction = obj.get_friction();
            let mass = obj.get_mass() as f32;

            drop(obj);

            let mut obj_mut = self.physics_objects.get_mut(index).unwrap().bind_mut();

            obj_mut.apply_force(gravity * mass);//gravity is mass independent, apply_force uses mass -> multiply with mass first to negate this
            obj_mut.decrease_velocity(friction * delta);

            let new_pos = object_position + obj_mut.get_velocity() * delta as f32;
            obj_mut.base_mut().set_global_position(new_pos);
        }
    }

    fn remove_objects(&mut self) {
        for id in &mut self.to_remove {
            if let Some(index) = self.physics_objects.iter().position(|value| value.bind().id == *id) {
                self.physics_objects.swap_remove(index);
            }
        }
    }

    fn calculate_total_gravity(&self, object_position: Vector3) -> Vector3 {
        let mut total_gravity = self.get_global_gravity();
        for gravity_well in &self.gravity_wells {
            total_gravity += gravity_well.bind().get_gravity_at_pos(object_position);
        }
        return -total_gravity;
    }

    pub fn add_physics_object(&mut self, obj: Gd<PhysicsObject>) -> i64 {
        self.id_count += 1;
        self.physics_objects.push(obj);
        self.id_count
    }
    pub fn remove(&mut self, id_to_remove: i64) {
        self.to_remove.push(id_to_remove);
    }

    pub fn add_gravity_well(&mut self, gravity_well: Gd<GravityWell>) -> i64{
        self.id_count += 1;
        self.gravity_wells.push(gravity_well);
        self.id_count
    }

    pub fn add_sphere_collider(&mut self, sphere_coll: Gd<SphereCollider>) -> i64 {
        self.id_count += 1;
        self.collider.push(sphere_coll);
        self.id_count
    }
}
