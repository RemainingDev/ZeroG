use godot::classes::Engine;
use godot::obj::WithBaseField;
use godot::prelude::*;
struct ZeroGExtension;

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

            drop(obj);

            let mut obj_mut = self.physics_objects.get_mut(index).unwrap().bind_mut();

            obj_mut.velocity += gravity;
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

    fn add_physics_object(&mut self, obj: Gd<PhysicsObject>) -> i64 {
        self.id_count += 1;
        self.physics_objects.push(obj);
        self.id_count
    }
    fn remove(&mut self, id_to_remove: i64) {
        self.to_remove.push(id_to_remove);
    }

    fn add_gravity_well(&mut self, gravity_well: Gd<GravityWell>) -> i64{
        self.id_count += 1;
        self.gravity_wells.push(gravity_well);
        self.id_count
    }

    fn add_sphere_collider(&mut self, sphere_coll: Gd<SphereCollider>) -> i64 {
        self.id_count += 1;
        self.collider.push(sphere_coll);
        self.id_count
    }
}

//PhysicsObject
#[derive(GodotClass)]
#[class(base=Node3D)]
struct PhysicsObject {
    base: Base<Node3D>,
    #[var]
    velocity: Vector3,
    #[export]
    mass: f64,
    #[export]
    friction: f64,
    #[export]
    max_velocity: Vector3,
    #[export]
    gravity_affect: f64,
    #[export_group(name="Axis lock")]
    #[export]
    x_axis: bool,
    #[export]
    y_axis: bool,
    #[export]
    z_axis: bool,
    id: i64,
    //Axis lock missing
}

#[godot_api]
impl INode3D for PhysicsObject {

    fn init(base: Base<Node3D>) -> Self {
        Self {base,velocity:Vector3::ZERO,mass:1.0,friction:0.0,max_velocity:Vector3::ZERO,gravity_affect:1.0,id:0, x_axis: false, y_axis: false, z_axis: false }
    }

    fn enter_tree(&mut self) {
        let mut manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        self.id = manager.bind_mut().add_physics_object(self.to_gd());

    }
    fn exit_tree(&mut self) {
        let mut manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        manager.bind_mut().remove(self.id.clone());
    }
}

#[godot_api]
impl PhysicsObject {
    #[func]
    fn apply_force(&mut self, force: Vector3) {
        let mass32 = self.mass as f32;
        self.velocity.x += force.x / mass32;
        self.velocity.y += force.y / mass32;
        self.velocity.z += force.z / mass32;
        if (self.max_velocity != Vector3{x: 0.0, y: 0.0, z: 0.0}) {
            self.velocity = self.velocity.clamp(-self.max_velocity, self.max_velocity)
        }
    }
    #[func]
    fn decrease_velocity(&mut self, amount: f64) {
        if amount == 0.0 {return;}
        self.velocity = self.velocity.move_toward(Vector3{ x: 0.0, y: 0.0, z: 0.0}, amount as f32)
    }
}

//GravityWell
#[derive(GodotClass)]
#[class(tool, base=Node3D)]
struct GravityWell {
    base: Base<Node3D>,
    #[export] #[var(get, set = set_radius)]
    radius: f64,
    #[export]
    gravity: f64,
    #[export] #[var(get, set = set_color)]
    gizmo_color: Color,
    id : i64,
}

#[godot_api]
impl INode3D for GravityWell {
    fn init(base: Base<Node3D>) -> Self {
        Self { base, radius: 1.0, gravity: 1.0, gizmo_color: Color{ r: 0.5, g: 0.0, b: 0.7, a: 0.1 }, id: 0}
    }
    fn enter_tree(&mut self) {
        if Engine::singleton().is_editor_hint() {
            return;
        }
        let mut manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        self.id = manager.bind_mut().add_gravity_well(self.to_gd());
    }
    fn exit_tree(&mut self) {
        if Engine::singleton().is_editor_hint() {
            return;
        }
        let mut manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        manager.bind_mut().remove(self.id);
    }
}

#[godot_api]
impl GravityWell {
    fn get_gravity_at_pos(&self, pos: Vector3) -> Vector3 {
        if pos.distance_to(self.base().get_global_position()) > self.radius as f32{//Out of range
            return Vector3{ x: 0.0, y: 0.0, z: 0.0 };
        }else {
            return (pos - self.base().get_global_position()).normalized_or_zero() * self.gravity as f32;
        }
    }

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

//SphereCollider
#[derive(GodotClass)]
#[class(tool, base=Node3D)]
pub struct SphereCollider {
    base: Base<Node3D>,
    #[export] #[var(get, set = set_radius)]
    radius: f64,
    #[export]
    solid: bool,
    #[export]
    is_static: bool,
    #[export] #[var(get, set = set_color)]
    gizmo_color: Color,
    id: i64,
}

#[godot_api]
impl INode3D for SphereCollider {

    fn init(base: Base<Node3D>) -> Self {
        Self { base, radius: 1.0, solid: false, is_static: false, gizmo_color: Color{ r: 0.0, g: 0.4, b: 0.4, a: 0.1 }, id: 0 }
    }

    fn enter_tree(&mut self) {
        if Engine::singleton().is_editor_hint() {
            return;
        }
        let mut manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        self.id = manager.bind_mut().add_sphere_collider(self.to_gd());
    }
    fn exit_tree(&mut self) {
        if Engine::singleton().is_editor_hint() {
            return;
        }
        let mut manager: Gd<PhysicsManager> = Engine::singleton().get_singleton(&StringName::from("PhysicsManager")).unwrap().cast::<PhysicsManager>();
        manager.bind_mut().remove(self.id);
    }
}

#[godot_api]
impl SphereCollider {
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
