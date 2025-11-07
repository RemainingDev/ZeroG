use godot::{classes::Engine, prelude::*};

use crate::physics_manager::PhysicsManager;

#[derive(GodotClass)]
#[class(base=Node)]
pub struct TrajectoryPredictor {
    base: Base<Node>,
    #[var]
    current_pos: Vector3,
    current_vel: Vector3,
    time_passed: f32,
    total_time: f32,
    step: f32,
    path: Vec<Vector3>,
    #[var]
    done: bool,
    sample_fraction: f32,
}

#[godot_api]
impl INode for TrajectoryPredictor {
    fn init(base: Base<Node>) -> Self {
        Self {
            base,
            current_pos: Vector3::ZERO,
            current_vel: Vector3::ZERO,
            time_passed: 0.0,
            total_time: 0.0,
            step: 0.0,
            path: vec![],
            done: false,
            sample_fraction: 1.0,
        }
    }
}

#[godot_api]
impl TrajectoryPredictor {

    #[func]
    pub fn start_prediction(&mut self, start_pos: Vector3, start_vel: Vector3, total_time: f32, step: f32, percentage: f32) {
        self.current_pos = start_pos;
        self.current_vel = start_vel;
        self.total_time = total_time;
        self.step = step;
        self.sample_fraction = percentage.clamp(0.0, 1.0);
        self.path.clear();
    }

    #[func]
    pub fn advance_prediction(&mut self, max_steps: u32) -> Vec<Vector3> {
        let mut new_positions = Vec::new();

        let sample_step = (1.0 / self.sample_fraction.max(0.0001)) as u32; // e.g. 0.25 => every 4th step
        let mut steps = 0;
        let mut step_count = (self.time_passed / self.step).round() as u32;

        while self.total_time > self.time_passed && steps < max_steps {
            self.euler_step(self.current_pos, self.current_vel, self.step);
            self.time_passed += self.step;

            if step_count % sample_step == 0 {
                self.path.push(self.current_pos);
                new_positions.push(self.current_pos);
            }

            step_count += 1;
            steps += 1;
        }
        
        self.done = self.time_passed >= self.total_time;
        new_positions        
    }

    pub fn euler_step(&mut self, &sim_pos: Vector3, &sim_vel: Vector3, step: f32) {
        let manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();

        self.current_vel = sim_vel + manager.bind().calculate_total_gravity(sim_pos) * step;
        self.current_pos += self.current_vel * step;
    }

    #[func]
    pub fn get_full_predicted_path(&self) -> Vec<Vector3> {
        self.path.clone()
    }
}