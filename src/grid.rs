use std::collections::{HashMap, HashSet};

use godot::classes::class_macros::private::virtuals::Os::{Vector3, Vector3i};

pub struct Grid {
    cell_size: f32,
    cells: HashMap<Vector3i, Cell>,
}

impl Grid {
    pub fn new(cell_size: f32) -> Self {
        Self { 
            cell_size,
            cells: HashMap::new(),
        }
    }

    pub fn get_cell_size(&self) -> f32 {
        self.cell_size
    }

    fn get_cell_from_pos(&self, position: Vector3) -> (Option<&Cell>, Vector3i) {
        let cell_pos = (position / self.cell_size).cast_int();
        (self.cells.get(&cell_pos), cell_pos )
    }

    fn get_neighbors(&self, cell_pos: Vector3i) -> Vec<Option<&Cell>>{
        let mut neighbors: Vec<Option<&Cell>> = Vec::with_capacity(26);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if dx == cell_pos.x && dy == cell_pos.y && dz == cell_pos.z {
                        continue;
                    }
                    neighbors.push(self.cells.get(&Vector3i { x: dx + cell_pos.x, y: dy + cell_pos.y, z: dz + cell_pos.z }));
                }
            }
        }
        return neighbors;
    }

    pub fn get_colliders_from_position(&self, position: Vector3) -> Vec<u16> {
        let cell_option = self.get_cell_from_pos(position);
        let mut colliders: Vec<u16> = Vec::new();
        if let Some(center_cell) = cell_option.0 {
            let neighbors = self.get_neighbors(cell_option.1);

            for neighbor in neighbors {
                if let Some(neighbor) = neighbor {
                    colliders.append(&mut neighbor.get_colliders());
                }
            }
            colliders.append(&mut center_cell.get_colliders());
        
        }
        return colliders;
    }

    pub fn add_collider(&mut self, position: Vector3, id: u16) {
        let cell_id = (position / self.cell_size).cast_int();
        if !self.cells.contains_key(&cell_id) {
            self.create_cell(cell_id);
        }
        //SAFETY: safe because created above if doesn't exist
        let cell = self.cells.get_mut(&cell_id).unwrap();
        cell.add_collider(id);
    }

    pub fn remove_collider_with_position(&mut self, position: Vector3, id: u16) {
        let cell_id = (position / self.cell_size).cast_int();
        if let Some(cell) = self.cells.get_mut(&cell_id) {
            
            cell.remove_collider(&id);

            if cell.is_empty() {
                self.remove_cell(cell_id);
            }
        }
    }

    pub fn remove_collider(&mut self, id: u16) {

        if let Some(cell_id) = self.find_cell_of_collider(id) {
            
            let cell = self.cells.get_mut(&cell_id).unwrap();
            cell.remove_collider(&id);
            if cell.is_empty() {
                self.remove_cell(cell_id);
            }
        }
    }

    pub fn is_collider_in_grid(&self, id: u16) -> bool {
        for cell in &self.cells {
            if cell.1.colliders.contains(&id) {
                return true;
            }
        }
        return false;
    }

    pub fn find_cell_of_collider(&self, id: u16) -> Option<Vector3i> {
        for cell in &self.cells {
            if cell.1.colliders.contains(&id) {
                return Some(*cell.0);
            }
        }
        None
    }

    pub fn move_collider(&mut self, old_pos: Vector3, new_pos: Vector3, id: u16) {
        let old_cell_id = old_pos.cast_int();
        let new_cell_id = new_pos.cast_int();

        if old_cell_id == new_cell_id {
            return;
        }

        self.remove_collider_with_position(old_pos, id);
        self.add_collider(new_pos, id);
    }

    fn create_cell(&mut self, cell_id: Vector3i) {
        let cell = Cell::new();
        self.cells.insert(cell_id, cell);
    }

    fn remove_cell(&mut self, cell_id: Vector3i) {
        self.cells.remove(&cell_id);
    }

    pub fn clear_grid(&mut self) {
        self.cells.clear();
    }
}


impl Default for Grid {
    fn default() -> Self {
        Self { cell_size: 5.0, cells: Default::default() }
    }
}

struct Cell {
    colliders: HashSet<u16>
} 

impl Cell {
    pub fn new() -> Self {
        Cell { colliders: HashSet::new() }
    }

    pub fn add_collider(&mut self, id: u16) {
        self.colliders.insert(id);
    }

    pub fn remove_collider(&mut self, id: &u16) {
        self.colliders.remove(id);
    }

    pub fn get_colliders(&self) -> Vec<u16> {
        self.colliders.iter().cloned().collect()
    }

    pub fn is_empty(&self) -> bool {
        self.colliders.is_empty()
    }
}