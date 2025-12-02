use godot::classes::Engine;
use godot::prelude::*;

use crate::physics_manager::PhysicsManager;
struct ZeroGExtension;

pub mod physics_manager;
pub mod physics_object;
pub mod gravity_well;
pub mod sphere_collider;
pub mod trajectory_predictor;
pub mod aim_helper;

pub mod grid;

#[gdextension]
unsafe impl ExtensionLibrary for ZeroGExtension {
    fn on_level_init(level: InitLevel) {
        if level == InitLevel::Scene {
            // The `&str` identifies your singleton and can be
            // used later to access it.
            Engine::singleton().register_singleton(
                "PhysicsManager",
                &PhysicsManager::new_alloc(),
            );
        }
    }

    fn on_level_deinit(level: InitLevel) {
        if level == InitLevel::Scene {
            // Let's keep a variable of our Engine singleton instance,
            // and MyEngineSingleton name.
            let mut engine = Engine::singleton();
            let singleton_name = "PhysicsManager";

            // Here, we manually retrieve our singleton(s) that we've registered,
            // so we can unregister them and free them from memory - unregistering
            // singletons isn't handled automatically by the library.
            if let Some(my_singleton) = engine.get_singleton(singleton_name) {
                // Unregistering from Godot, and freeing from memory is required
                // to avoid memory leaks, warnings, and hot reloading problems.
                engine.unregister_singleton(singleton_name);
                my_singleton.free();
            } else {
                // You can either recover, or panic from here.
                godot_error!("Failed to get singleton");
            }
        }
    }
}
