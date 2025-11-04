use godot::{classes::Engine, prelude::*};

use crate::physics_manager::PhysicsManager;

#[derive(GodotClass)]
#[class(base=Node)]
pub struct TrajectoryPredictor {
    base: Base<Node>,
    current_pos: Vector3,
    current_vel: Vector3,
    time_passed: f32,
    total_time: f32,
    step: f32,
    path: Vec<Vector3>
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
        }
    }
}

#[godot_api]
impl TrajectoryPredictor {

    #[func]
    pub fn start_prediction(&mut self, start_pos: Vector3, start_vel: Vector3, total_time: f32, step: f32) {
        self.current_pos = start_pos;
        self.current_vel = start_vel;
        self.total_time = total_time;
        self.step = step;
    }

    #[func]
    pub fn advance_prediction(&mut self, max_steps: u32) -> bool {
        let mut steps = 0;

        while self.time_passed < self.total_time && steps < max_steps {
            self.rk4_step(self.current_pos, self.current_vel, self.step);
            self.path.push(self.current_pos);
            self.time_passed += self.step;
            steps += 1;
        }
        self.time_passed >= self.total_time
    }

    pub fn rk4_step(&self, &mut sim_pos: Vector3, &mut sim_vel: Vector3, step: f32) {

        let manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();

        let a1 = manager.bind().calculate_total_gravity(sim_pos);
        let v1 = sim_vel;

        let a2 = manager.bind().calculate_total_gravity(sim_pos + v1 * (step * 0.5));
        let v2 = sim_vel + a1 * (step * 0.5);

        let a3 = manager.bind().calculate_total_gravity(sim_pos + v2 * (step * 0.5));
        let v3 = sim_vel + a2 * (step * 0.5);

        let a4 = manager.bind().calculate_total_gravity(sim_pos + v3 * step);
        let v4 = sim_vel + a3 * step;

        sim_pos += (v1 + 2.0 * v2 + 2.0 * v3 + v4) * (step / 6.0);
        sim_vel += (a1 + 2.0 * a2 + 2.0 * a3 + a4) * (step / 6.0);
    }
}