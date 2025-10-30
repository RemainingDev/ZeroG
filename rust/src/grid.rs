use std::collections::HashMap;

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

    fn get_cell_from_pos(&self, position: Vector3) -> (Option<&Cell>, Vector3i) {
        let cell_id_x = position.x / self.cell_size;
        let cell_id_y = position.y / self.cell_size;
        let cell_id_z = position.z / self.cell_size;
        let cell_pos = Vector3i { x: cell_id_x as i32, y: cell_id_y as i32, z: cell_id_z as i32};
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
            //Add all collider IDs of all cells into colliders
            colliders = neighbors.iter()
            //skip None
            .filter_map(|option| *option)
            .flat_map(|cell| cell.colliders.iter().cloned())
            .chain(center_cell.colliders.iter().cloned())
            .collect();
        
        }
        return colliders;
    }

    pub fn clear_grid(&mut self) {

    }
}


impl Default for Grid {
    fn default() -> Self {
        Self { cell_size: 5.0, cells: Default::default() }
    }
}

struct Cell {
    colliders: Vec<u16>
} 
