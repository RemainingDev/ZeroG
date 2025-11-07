use std::{f32::INFINITY};

use godot::{classes::Engine, prelude::*};

use crate::physics_manager::PhysicsManager;

#[derive(GodotClass)]
#[class(base=Node)]
pub struct AimHelper {
    base: Base<Node>,
}

#[godot_api]
impl INode for AimHelper {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
        }
    }
}
#[godot_api]
impl AimHelper {
    
    ///The Binary search version of get_direction is highly unreliable. The Hill climb version should be used
    #[func]
    pub fn get_direction_binary_search(&self, target_path: Vec<Vector3>, shoot_pos: Vector3, bullet_speed: f32, bullet_life: f32, iterations: i64, try_threshold: f32) -> Vector3 {
        if target_path.len() <= 2 {
            return shoot_pos.direction_to(*target_path.get(0).unwrap());
        }
        
        let manager = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        let mut low = shoot_pos.direction_to(*target_path.get(0).unwrap());
        let mut high = shoot_pos.direction_to(*target_path.get(target_path.len() - 1).unwrap());

        let mut cached_miss = -1.0;
        let mut cache = Cache::None;

        for i in 0..iterations {
            let mid = low.slerp(high, 0.5).normalized();

            let miss_low;
            if cache == Cache::Low {
                miss_low = cached_miss;
            }else {
                let low_path = manager.bind().simulate_trajectory_path_rk4(shoot_pos,low * bullet_speed, bullet_life, 0.1);
                miss_low = self.compare_trajectories(&target_path,&low_path, 0.2);
            }
            
            let miss_high;
            if cache == Cache::High {
                miss_high = cached_miss;
            }else {
                let high_path = manager.bind().simulate_trajectory_path_rk4(shoot_pos,high * bullet_speed, bullet_life, 0.1);
                miss_high = self.compare_trajectories(&target_path,&high_path, 0.2);
            }


            if miss_low <= try_threshold {
                godot_print!("Found low good enough at i={}", i);
                return low;
            }
            if miss_high <= try_threshold {
                godot_print!("Found high good enough at i={}", i);
                return high;
            }

            //if low error was smaller keep it and move the high boundary
            if miss_low < miss_high {
                high = mid;
                cached_miss = miss_low;
                cache = Cache::Low
            }else {
                low = mid;
                cached_miss = miss_high;
                cache = Cache::High
            }
        }

        let best_direction = low.slerp(high, 0.5).normalized();
        let best_path = manager.bind().simulate_trajectory_path_rk4(shoot_pos,best_direction * bullet_speed, bullet_life, 0.1);
        let best_error = self.compare_trajectories(&target_path,&best_path, 0.2);

        godot_print!("Best error: {}", best_error);

        if best_error >= try_threshold {
            return Vector3::ZERO;
        }

        best_direction
    }

    #[func]
    pub fn get_direction_hill_climb(&self, target_path: Vec<Vector3>, shoot_pos: Vector3, bullet_speed: f32, bullet_life: f32, iterations: i64, try_threshold: f32) -> Vector3 {
        if target_path.len() <= 2 {
            return shoot_pos.direction_to(*target_path.get(0).unwrap());
        }
        
        let manager = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        let mut best_direction = (*target_path.get(target_path.len() / 2).unwrap() - shoot_pos).normalized();
        let mut best_error = self.compare_trajectories(&manager.bind().simulate_trajectory_path_rk4(shoot_pos, best_direction * bullet_speed, bullet_life, 0.1), &target_path, 0.2);

        let directions = [
            Vector3::new(1.0, 0.0, 0.0), 
            Vector3::new(0.0, 1.0, 0.0), 
            Vector3::new(-1.0, 0.0, 0.0), 
            Vector3::new(1.0, 1.0, 0.0).normalized(),
            Vector3::new(1.0, -1.0, 0.0).normalized(),
            Vector3::new(-1.0, 1.0, 0.0).normalized(),
            Vector3::new(-1.0, -1.0, 0.0).normalized(),
            ];
        
        let mut step_size = 20.0;

        for _ in 0..iterations {
            let mut improved = false;

            for dir in  directions {
                let test_dir = (best_direction + dir * step_size).normalized();
                let error = self.compare_trajectories(&manager.bind().simulate_trajectory_path_rk4(shoot_pos, test_dir * bullet_speed, bullet_life, 0.1), &target_path, 0.2);
                if error <= try_threshold {
                    return test_dir;
                }
                if error < best_error {
                    best_error = error;
                    best_direction = test_dir;
                    improved = true;
                }
                if !improved {
                    step_size *= 0.5;
                }
            }
        }
        if best_error >= try_threshold {
            return Vector3::ZERO;
        }
        return best_direction;
    }

    fn compare_trajectories(&self, trajectory_a: &Vec<Vector3>, trajectory_b: &Vec<Vector3>, threshold: f32) -> f32 {
        let mut min_dst = INFINITY;
        for i in 0..trajectory_a.len().min(trajectory_b.len()) {
            let dst = trajectory_a.get(i).unwrap().distance_to(*trajectory_b.get(i).unwrap());

            if dst <= threshold {
                return 0.0
            }
            if dst < min_dst {
                min_dst = dst;
            }
        }
        min_dst
    }
}

#[derive(PartialEq)]
enum Cache {
    None,
    Low,
    High
}
