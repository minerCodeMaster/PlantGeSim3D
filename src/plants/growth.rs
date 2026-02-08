use bevy::prelude::*;
use crate::plant_component::{PlantGrid, PlantManager, GRID_X, GRID_Y, GRID_Z};
use crate::plants::GROWTH_COST;

pub fn grow_plant_system(
    mut grid: Single<&mut PlantGrid>,
    mut manager: ResMut<PlantManager>,
) {
    let mut grown = false;
    let mut pending_growth: Vec<(usize, usize, u32, u32)> = Vec::new(); 

    // --- SCAN STEP ---
    for (idx, cell) in grid.cells.iter().enumerate() {
        // Only Buds (3)
        if idx < grid.cells.len() && grid.cells[idx].cell_type == 3 {
            let parent_id = grid.cells[idx].plant_id;

            // Quick check: Does plant exist? Is it too old?
            // (We DO NOT check energy here anymore, we check it at the moment of spending)
            let instructions_vec = match manager.get_plant(parent_id) {
                Some(p) => {
                     if p.age >= p.genome.max_height as f32 { continue; }
                     &p.genome.instructions
                },
                None => continue,
            };

            // Read Genetics
            if let Some(instruction) = instructions_vec.0.get(cell.cell_id as usize) {
                let (x, y, z) = PlantGrid::get_xyz(idx);

                let mut try_queue = |nx: usize, ny: usize, nz: usize, code: u32| {
                    let target_idx = PlantGrid::get_index(nx, ny, nz);
                    // Check Bounds & Air
                    if target_idx < grid.cells.len() && grid.cells[target_idx].cell_type == 0 {
                        pending_growth.push((idx, target_idx, code, parent_id));
                    }
                };

                if instruction.up > 0 && y < GRID_Y - 1 { try_queue(x, y + 1, z, instruction.up); }
                if instruction.right > 0 && x < GRID_X - 1 { try_queue(x + 1, y, z, instruction.right); }
                if instruction.left > 0 && x > 0 { try_queue(x - 1, y, z, instruction.left); }
                if instruction.forward > 0 && z < GRID_Z - 1 { try_queue(x, y, z + 1, instruction.forward); }
                if instruction.back > 0 && z > 0 { try_queue(x, y, z - 1, instruction.back); }
            }
        }
    }

    // --- APPLY STEP (With Greedy Energy Check) ---
    for (source_idx, target_idx, new_cell_id, parent_id) in pending_growth {
        
        // 1. Collision Check (re-check in case another bud took the spot in this frame)
        if target_idx >= grid.cells.len() || grid.cells[target_idx].cell_type != 0 {
            continue;
        }

        // 2. Individual Affordability Check
        let can_afford = if let Some(plant) = manager.get_plant_mut(parent_id) {
            if plant.total_energy >= GROWTH_COST {
                plant.total_energy -= GROWTH_COST;
                true
            } else {
                false // Loop "Breaks" here for this specific bud
            }
        } else {
            false
        };

        if can_afford {
            // Spawn Bud
            grid.cells[target_idx].cell_type = 3;
            grid.cells[target_idx].plant_id = parent_id;
            grid.cells[target_idx].water = 10.0;
            grid.cells[target_idx].cell_id = new_cell_id;
            grid.cells[target_idx].age = 0; 

            // Turn old Bud into Stem
            grid.cells[source_idx].cell_type = 1;
            
            grown = true;
        }
    }
    
    if grown {
        grid.is_dirty = true;
    }
}

pub fn age_cells(mut grid: Single<&mut PlantGrid>) {
    let mut changed = false;
    for cell in grid.cells.iter_mut() {
        if cell.cell_type == 3 { // Bud
            cell.age += 1;
            if cell.age > 2 {
                cell.cell_type = 1; // Harden into Stem
                changed = true;
            }
        }
    }
    if changed {
        grid.is_dirty = true;
    }
}