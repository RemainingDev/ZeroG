use std::collections::{HashMap, HashSet};

use godot::obj::WithBaseField;
use godot::prelude::*;

use crate::gravity_well::GravityWell;
use crate::grid::Grid;
use crate::physics_object::PhysicsObject;
use crate::sphere_collider::SphereCollider;

#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct PhysicsManager {
    base: Base<Node>,
    #[var]
    global_gravity: Vector3,
    physics_objects: HashMap<u16, Gd<PhysicsObject>>,
    gravity_wells: HashMap<u16, Gd<GravityWell>>,
    collider: HashMap<u16, Gd<SphereCollider>>,
    to_remove: Vec<u16>,
    id_count: u16,
    grid: Grid,
    use_spatial_partitioning: bool,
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

        let keys: Vec<u16> = self.physics_objects.keys().cloned().collect();
        //Update Position
        for index in keys {
            let obj = self.physics_objects.get(&index).unwrap().bind();
            let object_position = obj.base().get_global_position();

            let gravity = self.calculate_total_gravity(object_position) * delta as f32 * obj.get_gravity_affect() as f32;
            let friction = obj.get_friction();

            drop(obj);

            let mut obj_mut = self.physics_objects.get_mut(&index).unwrap().bind_mut();

            obj_mut.apply_force(gravity, false);
            obj_mut.decrease_velocity(friction * delta);

            let new_pos = object_position + obj_mut.get_velocity() * delta as f32;
            obj_mut.base_mut().set_global_position(new_pos);
            //TODO: Update grid 
            if self.use_spatial_partitioning {
                if let Some(coll_id) = obj_mut.collider_id {
                    self.grid.move_collider(object_position, new_pos, coll_id);
                }
            }

            drop(obj_mut);
        }
        self.handle_collisions();
    }

    #[func]
    fn simulate_trajectory_path(
        &self,
        start_position: Vector3,
        start_velocity: Vector3,
        prediction_time: f32,
        step: f32,
    ) -> Vec<Vector3> {
        let mut positions: Vec<Vector3> = Vec::new();
        let mut sim_pos: Vector3 = start_position;
        let mut sim_vel: Vector3 = start_velocity;

        let mut time_passed: f32 = 0.0;

        while time_passed < prediction_time {
            for g in self.gravity_wells.values() {
                sim_vel += g.bind().get_gravity_at_pos(sim_pos) * step;
            }

            sim_pos += sim_vel * step;

            positions.push(sim_pos);
            time_passed += step;
        }

        return positions;
    }

        #[func]
    fn simulate_trajectory_path_rk4(
        &self,
        start_position: Vector3,
        start_velocity: Vector3,
        prediction_time: f32,
        step: f32,
    ) -> Vec<Vector3> {
        let mut positions: Vec<Vector3> = Vec::new();
        let mut sim_pos: Vector3 = start_position;
        let mut sim_vel: Vector3 = start_velocity;
        let mut time_passed: f32 = 0.0;

        while time_passed < prediction_time {

            let a1 = self.calculate_total_gravity(sim_pos);
            let v1 = sim_vel;

            let a2 = self.calculate_total_gravity(sim_pos + v1 * (step * 0.5));
            let v2 = sim_vel + a1 * (step * 0.5);

            let a3 = self.calculate_total_gravity(sim_pos + v2 * (step * 0.5));
            let v3 = sim_vel + a2 * (step * 0.5);

            let a4 = self.calculate_total_gravity(sim_pos + v3 * step);
            let v4 = sim_vel + a3 * step;

            sim_pos += (v1 + 2.0 * v2 + 2.0 * v3 + v4) * (step / 6.0);
            sim_vel += (a1 + 2.0 * a2 + 2.0 * a3 + a4) * (step / 6.0);

            positions.push(sim_pos);
            time_passed += step;
        }

        return positions;
    }

    #[func]
    fn start_spatial_partitioning(&mut self, cell_size: f32) {
        self.grid = Grid::new(cell_size);
        for collider in &self.collider {
            self.grid.add_collider(collider.1.get_global_position(), *collider.0);
        }
        self.use_spatial_partitioning = true
    }

    fn remove_objects(&mut self) {
        for id in &self.to_remove {
            self.physics_objects.remove(id);
            self.gravity_wells.remove(id);
            if let Some(collider) = self.collider.remove(id) {
                if self.use_spatial_partitioning {
                    self.grid.remove_collider(collider.get_global_position(), *id);
                }
            }
        }
        self.to_remove.clear();
    }

    fn calculate_total_gravity(&self, object_position: Vector3) -> Vector3 {
        let mut total_gravity = self.get_global_gravity();
        for gravity_well in self.gravity_wells.values() {
            total_gravity += gravity_well.bind().get_gravity_at_pos(object_position);
        }
        return -total_gravity;
    }

    fn handle_collisions(&mut self) {
        for c1 in self.collider.keys().cloned().collect::<Vec<u16>>() {

            let collider_to_check: Vec<u16>;

            if self.use_spatial_partitioning {
                collider_to_check = self.grid.get_colliders_from_position(self.collider.get(&c1).unwrap().get_global_position());
            }
            else {
                collider_to_check = self.collider.keys().cloned().collect();
            }

            for c2 in collider_to_check {
                self.handle_single_collision(&c1, &c2);
            }
        }
    }

    fn handle_single_collision(&mut self, c1: &u16, c2: &u16) {
        if c1 == c2 {
            return;
        }

        let c2_static = self.collider.get(c2).unwrap().bind().get_is_static();
        let c1_static = self.collider.get(c1).unwrap().bind().get_is_static();

        if c1_static && c2_static {
            return;
        }

        let c2_bind = self.collider.get(c2).unwrap().bind();
        let c1_bind = self.collider.get(c1).unwrap().bind();

        let distance = c1_bind
            .base()
            .get_global_position()
            .distance_to(c2_bind.base().get_global_position());

        let overlap: f32 = ((c1_bind.get_radius() + c2_bind.get_radius()) - distance as f64) as f32;

        if overlap > 0.0 {
            //Emit collision signals
            self.collider
                .get(c1)
                .unwrap()
                .signals()
                .on_collision()
                .emit(self.collider.get(c2).unwrap());
            self.collider
                .get(c2)
                .unwrap()
                .signals()
                .on_collision()
                .emit(self.collider.get(c1).unwrap());

            if c1_bind.get_solid() && c2_bind.get_solid() {//Only if both are solid there will be any effect
                let c1_bounce = c1_bind.get_bounciness() as f32;
                let c2_bounce = c2_bind.get_bounciness() as f32;
                drop(c1_bind);
                drop(c2_bind);
                let axis = self
                    .collider
                    .get(c1)
                    .unwrap()
                    .get_global_position()
                    .try_direction_to(self.collider.get(c2).unwrap().get_global_position()).unwrap_or(Vector3::ZERO);

                if c1_static {
                    //self.collider.get_mut(c2).unwrap().bind_mut().base_mut().set_global_position(c2_pos - axis * overlap);
                    if let Some(mut po) = self
                        .collider
                        .get_mut(c2)
                        .unwrap()
                        .bind_mut()
                        .get_physics_object()
                    {
                        let position = po.get_global_position();
                        po.set_global_position(position - axis * overlap);
                        po.bind_mut().apply_force(axis * c1_bounce * 1.01, false);
                    }
                } else if c2_static {
                    if let Some(mut po) = self
                        .collider
                        .get_mut(c1)
                        .unwrap()
                        .bind_mut()
                        .get_physics_object()
                    {
                        let position = po.get_global_position();
                        po.set_global_position(position - axis * overlap);
                        po.bind_mut().apply_force(-axis * c2_bounce * 1.01, false);
                    }
                } else {
                    if let Some(mut po) = self
                        .collider
                        .get_mut(c1)
                        .unwrap()
                        .bind_mut()
                        .get_physics_object()
                    {
                        let position = po.get_global_position();
                        po.set_global_position(position - axis * overlap / 2.0);
                        po.bind_mut().apply_force(-axis * c1_bounce * 1.01, false);
                    }
                    if let Some(mut po) = self
                        .collider
                        .get_mut(c2)
                        .unwrap()
                        .bind_mut()
                        .get_physics_object()
                    {
                        let position = po.get_global_position();
                        po.set_global_position(position + axis * overlap / 2.0);
                        po.bind_mut().apply_force(axis * c2_bounce * 1.01, false);
                    }
                }
            }
        }
    }


    pub fn add_physics_object(&mut self, obj: Gd<PhysicsObject>) -> u16 {
        self.id_count += 1;
        self.physics_objects.insert(self.id_count, obj);
        self.id_count
    }
    pub fn remove(&mut self, id_to_remove: u16) {
        self.to_remove.push(id_to_remove);
    }

    pub fn add_gravity_well(&mut self, gravity_well: Gd<GravityWell>) -> u16 {
        self.id_count += 1;
        self.gravity_wells.insert(self.id_count, gravity_well);
        self.id_count
    }

    pub fn add_sphere_collider(&mut self, sphere_coll: Gd<SphereCollider>) -> u16 {
        self.id_count += 1;
        if self.use_spatial_partitioning {
            self.grid.add_collider(sphere_coll.get_global_position().clone(), self.id_count);
        }
        self.collider.insert(self.id_count, sphere_coll);
        self.id_count
    }
}
