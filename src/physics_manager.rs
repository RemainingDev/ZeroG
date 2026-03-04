use std::collections::{HashMap, HashSet};

use godot::obj::WithBaseField;
use godot::prelude::*;

use crate::gravity_well::GravityWell;
use crate::grid::Grid;
use crate::physics_object::PhysicsObject;
use crate::sphere_collider::SphereCollider;

type CollisionPair = (u16,u16);

#[derive(GodotClass)]
#[class(init, base=Node)]
pub struct PhysicsManager {
    base: Base<Node>,
    #[var]
    global_gravity: Vector3,
    physics_objects: HashMap<u16, Gd<PhysicsObject>>,
    gravity_wells: HashMap<u16, Gd<GravityWell>>,
    collider: HashMap<u16, Gd<SphereCollider>>,
    active_collisions: HashSet<CollisionPair>,
    to_remove: Vec<u16>,
    big_colliders: Vec<u16>,
    id_count: u16,
    grid: Grid,
    #[var]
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
    fn simulate_trajectory_path_euler(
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
                sim_vel -= g.bind().get_gravity_at_pos(sim_pos) * step;
            }

            sim_pos += sim_vel * step;

            positions.push(sim_pos);
            time_passed += step;
        }

        return positions;
    }

    #[func]
    pub fn simulate_trajectory_path_rk4(
        &self,
        start_position: Vector3,
        start_velocity: Vector3,
        prediction_time: f32,
        step: f32,
        min_dst: f32,
        use_collision: bool,
        collision_radius: f32,
    ) -> Vec<Vector3> {
        let mut positions: Vec<Vector3> = Vec::new();
        positions.push(start_position);
        let mut sim_pos: Vector3 = start_position;
        let mut sim_vel: Vector3 = start_velocity;
        let mut time_passed: f32 = 0.0;
        let mut unrecorded_movement: f32 = 0.0;

        while time_passed < prediction_time {

            let a1 = self.calculate_total_gravity(sim_pos);
            let v1 = sim_vel;

            let a2 = self.calculate_total_gravity(sim_pos + v1 * (step * 0.5));
            let v2 = sim_vel + a1 * (step * 0.5);

            let a3 = self.calculate_total_gravity(sim_pos + v2 * (step * 0.5));
            let v3 = sim_vel + a2 * (step * 0.5);

            let a4 = self.calculate_total_gravity(sim_pos + v3 * step);
            let v4 = sim_vel + a3 * step;

            let pos_delta = (v1 + 2.0 * v2 + 2.0 * v3 + v4) * (step / 6.0);
            
            let old_pos = sim_pos;
            
            sim_pos += pos_delta;
            sim_vel += (a1 + 2.0 * a2 + 2.0 * a3 + a4) * (step / 6.0);

            unrecorded_movement += pos_delta.length_squared();
            if unrecorded_movement >= min_dst*min_dst {
                positions.push(sim_pos);
                unrecorded_movement = 0.0;
            }

            if use_collision && self.use_spatial_partitioning {

                let colliders = self.grid.get_colliders_from_position(sim_pos);
                for c in colliders {

                    if let Some(collider) = self.collider.get(&c) {

                        if !collider.is_instance_valid(){
                            continue;
                        }

                        let collider = collider.bind();
                        if collider.get_physics_object().is_some() {
                        //not static
                        continue;
                        }

                        let collider_pos = collider.base().get_global_position();
                        let r = collider.get_radius() as f32 + collision_radius;

                        let segment = sim_pos - old_pos;
                        let seg_lenght2 = segment.length_squared();

                        let t = ((collider_pos - old_pos).dot(segment) / seg_lenght2).clamp( 0.0,1.0);
                        let closest = old_pos + segment * t;
                        let dist2 = (closest - collider_pos).length_squared();
                        if dist2 <= r*r {

                            let hit_pos = old_pos + segment * t;
                            positions.push(hit_pos);
                            positions.push(hit_pos);
                            return positions;
                        }
                    }
                }
            }

            time_passed += step;
        }

        return positions;
    }

    #[func]
    fn start_spatial_partitioning(&mut self, cell_size: f32) {
        self.grid = Grid::new(cell_size);
        for collider in &self.collider {
            let s = collider.1.get_scale();
            let max_scale = s.x.max(s.y).max(s.z);
            if max_scale <= self.grid.get_cell_size() {
                self.grid.add_collider(collider.1.get_global_position(), *collider.0);
            }else {
                self.big_colliders.push(*collider.0);
            }
        }
        self.use_spatial_partitioning = true
    }

    fn remove_objects(&mut self) {
        for id in &self.to_remove {
            self.physics_objects.remove(id);
            self.gravity_wells.remove(id);
            self.collider.remove(id);
        }
        self.to_remove.clear();
    }

    pub fn calculate_total_gravity(&self, object_position: Vector3) -> Vector3 {
        let mut total_gravity = self.get_global_gravity();
        for gravity_well in self.gravity_wells.values() {
            total_gravity += gravity_well.bind().get_gravity_at_pos(object_position);
        }
        return -total_gravity;
    }

    fn handle_collisions(&mut self) {
        let mut new_collisions: HashSet<CollisionPair> = HashSet::new();
        for c1 in self.collider.keys().cloned().collect::<Vec<u16>>() {

            let mut collider_to_check: Vec<u16>;

            if self.use_spatial_partitioning {
                collider_to_check = self.grid.get_colliders_from_position(self.collider.get(&c1).unwrap().get_global_position());
                collider_to_check.append(&mut self.big_colliders.clone());
            }
            else {
                collider_to_check = self.collider.keys().cloned().collect();
            }

            for c2 in collider_to_check {
                self.handle_single_collision(&c1, &c2, &mut new_collisions);
            }
        }
        self.handle_signals(&new_collisions);
        self.active_collisions = new_collisions;
    }

    fn handle_single_collision(&mut self, c1: &u16, c2: &u16, new_collisions: &mut HashSet<CollisionPair>) {
        
        if c1 == c2 { return; }

        if !self.collider.get(c1).is_some_and(|c| c.is_instance_valid() || c.is_queued_for_deletion()) {
            return;
        }
        if !self.collider.get(c2).is_some_and(|c| c.is_instance_valid() || c.is_queued_for_deletion()) {
            return;
        }

        let c1_bind = self.collider.get(c1).unwrap().bind();
        let c2_bind = self.collider.get(c2).unwrap().bind();

        if !PhysicsManager::can_collide_with(
            c1_bind.get_collision_layer(),
            c1_bind.get_collision_mask(), 
            c2_bind.get_collision_layer(), 
            c2_bind.get_collision_mask()
        ) {
            return;
        }

        let c1_pos = c1_bind.base().get_global_position(); 
        let c2_pos = c2_bind.base().get_global_position();

        let distance = c1_pos.distance_to(c2_pos);

        let overlap = (c1_bind.get_radius() + c2_bind.get_radius()) as f32 - distance;

        //no overlap, no collision
        if overlap <= 0.0 { return; }

        new_collisions.insert(PhysicsManager::ordered_pair(*c1, *c2));

        if !c1_bind.get_solid() || !c2_bind.get_solid() { return; }

        let axis = c1_pos.try_direction_to(c2_pos).unwrap_or(Vector3::ZERO).normalized_or_zero();

        let mut inv_mass_c1 = 0.0;
        let mut inv_mass_c2 = 0.0;

        let mut vel_c1 = Vector3::ZERO;
        let mut vel_c2 = Vector3::ZERO;

        if let Some(po) = c1_bind.get_physics_object() {
            inv_mass_c1 = po.bind().get_inv_mass();
            vel_c1 = po.bind().get_velocity();
        }
        if let Some(po) = c2_bind.get_physics_object() {
            inv_mass_c2 = po.bind().get_inv_mass();
            vel_c2 = po.bind().get_velocity();
        }

        let total_inv_mass = inv_mass_c1 + inv_mass_c2;
        if total_inv_mass <= 0.0 { return; }

        let bounciness = c1_bind.get_bounciness().min(c2_bind.get_bounciness());

        // Compute relative velocity along the collision axis
        let relative_vel = vel_c2 - vel_c1;
        let vel_along_normal = relative_vel.dot(axis);
        
        let j = -(1.0 + bounciness as f32) * vel_along_normal / total_inv_mass as f32;
        let impulse = axis * j;

        let mut c1_impulse = Vector3::ZERO;
        let mut c2_impulse = Vector3::ZERO;

        //not moving apart
        if vel_along_normal < 0.0 {
            c1_impulse = -impulse * inv_mass_c1 as f32;
            c2_impulse =  impulse * inv_mass_c2 as f32;
        }

        drop(c1_bind);
        drop(c2_bind);
        
        if let Some(mut po_mut) = self.collider.get_mut(c1).unwrap().bind_mut().get_physics_object() {
            let pos = po_mut.get_global_position();
            po_mut.bind_mut().base_mut().set_position(pos - axis * overlap);
            po_mut.bind_mut().apply_force(c1_impulse, false);
        }
        if let Some(mut po_mut) = self.collider.get_mut(c2).unwrap().bind_mut().get_physics_object() {
            let pos = po_mut.get_global_position();
            po_mut.bind_mut().base_mut().set_position(pos + axis * overlap);
            po_mut.bind_mut().apply_force(c2_impulse, false);
        }

    }

    fn handle_signals(&self, new_collisions: &HashSet<CollisionPair>) {

        for pair in new_collisions.difference(&self.active_collisions) {
            if let Some(pair_0) = self.collider.get(&pair.0) && let Some(pair_1) = self.collider.get(&pair.1) {
                pair_0.signals().on_collision_enter().emit(pair_1);
                pair_1.signals().on_collision_enter().emit(pair_0);
            }
        }

        for pair in self.active_collisions.difference(new_collisions) {
            if let Some(pair_0) = self.collider.get(&pair.0) && let Some(pair_1) = self.collider.get(&pair.1) {
                pair_0.signals().on_collision_exit().emit(pair_1);
                pair_1.signals().on_collision_exit().emit(pair_0);
            }
        }
    }

    #[inline]
    pub fn ordered_pair(a: u16, b: u16) -> CollisionPair {
        if a < b {(a,b)} else {(b,a)}
    }

    #[inline]
    pub fn can_collide_with(a_layer: u32, a_mask: u32, b_layer: u32, b_mask: u32) -> bool {
        (a_layer & b_mask) != 0 &&
        (b_layer & a_mask) != 0
    }

    pub fn add_physics_object(&mut self, obj: Gd<PhysicsObject>) -> u16 {
        self.id_count += 1;
        self.physics_objects.insert(self.id_count, obj);
        self.id_count
    }
    pub fn remove(&mut self, id_to_remove: u16) {

        if self.collider.contains_key(&id_to_remove) {
            self.grid.remove_collider(id_to_remove);
        }
        self.to_remove.push(id_to_remove);
    }

    pub fn add_gravity_well(&mut self, gravity_well: Gd<GravityWell>) -> u16 {
        self.id_count += 1;
        self.gravity_wells.insert(self.id_count, gravity_well);
        self.id_count
    }

    pub fn add_sphere_collider(&mut self, sphere_coll: Gd<SphereCollider>) -> u16 {
        self.id_count += 1;
        if self.use_spatial_partitioning{
            let s = sphere_coll.get_scale();
            let max_scale = s.x.max(s.y).max(s.z);
            if max_scale <= self.grid.get_cell_size() {
                self.grid.add_collider(sphere_coll.get_global_position().clone(), self.id_count);
            }else {
                self.big_colliders.push(self.id_count);
            }
        }
        self.collider.insert(self.id_count, sphere_coll);
        self.id_count
    }
}