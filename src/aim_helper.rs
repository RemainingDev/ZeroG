
use godot::{classes::Engine, prelude::*};

use crate::physics_manager::PhysicsManager;

#[derive(GodotClass)]
#[class(base=Node)]
pub struct AimHelper {
    base: Base<Node>,
    bullet_speed: f32,
    bullet_life: f32,
    use_collision: bool
}

#[godot_api]
impl INode for AimHelper {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            bullet_speed: 0.0,
            bullet_life: 0.0,
            use_collision: false,
        }
    }
}
#[godot_api]
impl AimHelper {
    #[func]
    pub fn get_direction_hill_climb(&self, target_path: Vec<Vector3>, shoot_pos: Vector3, iterations: i64, return_threshold: f32, try_threshold: f32) -> Vector3 {
        if target_path.is_empty() {
            return Vector3::ZERO;
        }
        
        if target_path.len() <= 2 {
            return shoot_pos.direction_to(*target_path.get(0).unwrap());
        }
        
        let manager = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        let mut best_direction = (*target_path.get(target_path.len() / 2).unwrap() - shoot_pos).normalized();
        let mut best_error = self.compare_trajectories(&manager.bind().simulate_trajectory_path_rk4(shoot_pos, best_direction * self.bullet_speed, self.bullet_life, 0.1, 0.1, self.use_collision, 0.1), &target_path, 0.2);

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

                let error = self.compare_trajectories(&manager.bind().simulate_trajectory_path_rk4(shoot_pos, test_dir * self.bullet_speed, self.bullet_life, 0.1, 0.1, self.use_collision, 0.1), &target_path, 0.2);
                
                if error <= return_threshold {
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

    #[func]
    pub fn configure_helper(&mut self, bullet_speed: f32, bullet_life: f32, use_collision: bool) {
        self.bullet_speed = bullet_speed;
        self.bullet_life = bullet_life;
        self.use_collision = use_collision;
    }

    fn compare_trajectories(&self, a: &[Vector3], b: &[Vector3], threshold: f32) -> f32 {
        let threshold2 = threshold * threshold;
        let mut min_d2 = f32::INFINITY;

        for (pa, pb) in a.iter().zip(b.iter()) {
            let d2 = pa.distance_squared_to(*pb);

            if d2 <= threshold2 {
                return 0.0;
            }

            if d2 < min_d2 {
                min_d2 = d2;
            }
        }

        min_d2.sqrt()
    }
}
