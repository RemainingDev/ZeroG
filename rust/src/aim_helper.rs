use std::f64::INFINITY;

use godot::prelude::*;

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
    
    #[func]
    pub fn get_direction_hillclimb() -> Vector3 {
        Vector3::ZERO
    }

    fn compare_trajectories(trajectory_a: Vec<Vector3>, trajectory_b: Vec<Vector3>, threshold: f64) -> f64 {
        let mut min_dst = INFINITY;
        for i in 0..trajectory_a.len().min(trajectory_b.len()) {
            let dst = trajectory_a.get(i).unwrap().distance_to(*trajectory_b.get(i).unwrap()) as f64;

            if dst <= threshold {
                return dst
            }
            if dst < min_dst {
                min_dst = dst;
            }
        }
        min_dst
    }

}