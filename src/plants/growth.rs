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
        if idx < grid.cells.len() && grid.cells[idx].cell_type == 3 {
            let parent_id = grid.cells[idx].plant_id;

            let instructions_vec = match manager.get_plant(parent_id) {
                Some(p) => {
                    if p.age >= p.genome.max_height as f32 { continue; }
                    &p.genome.instructions
                },
                None => continue,
            };

            if let Some(instruction) = instructions_vec.0.get(cell.cell_id as usize) {
                let (x, y, z) = PlantGrid::get_xyz(idx);

                // Helper to queue the growth
                let mut try_queue = |nx: usize, ny: usize, nz: usize, code: u32| {
                    let target_idx = PlantGrid::get_index(nx, ny, nz);
                    // Standard collision check (Air only)
                    if target_idx < grid.cells.len() && grid.cells[target_idx].cell_type == 0 {
                        pending_growth.push((idx, target_idx, code, parent_id));
                    }
                };

                // --- PAC-MAN LOGIC STARTS HERE ---
                
                // UP (Y Axis): Do NOT wrap (Clamp to sky)
                if instruction.up > 0 && y < GRID_Y - 1 { 
                    try_queue(x, y + 1, z, instruction.up); 
                }

                // RIGHT (X Axis): Wrap around 
                if instruction.right > 0 { 
                    let nx = (x + 1) % GRID_X; // 99 -> 0
                    try_queue(nx, y, z, instruction.right); 
                }

                // LEFT (X Axis): Wrap around
                if instruction.left > 0 { 
                    let nx = if x == 0 { GRID_X - 1 } else { x - 1 }; // 0 -> 99
                    try_queue(nx, y, z, instruction.left); 
                }

                // FORWARD (Z Axis): Wrap around
                if instruction.forward > 0 { 
                    let nz = (z + 1) % GRID_Z; 
                    try_queue(x, y, nz, instruction.forward); 
                }

                // BACK (Z Axis): Wrap around
                if instruction.back > 0 { 
                    let nz = if z == 0 { GRID_Z - 1 } else { z - 1 };
                    try_queue(x, y, nz, instruction.back); 
                }
            }
        }
    }

    // --- APPLY STEP ---
    for (source_idx, target_idx, new_cell_id, parent_id) in pending_growth {
        
        if target_idx >= grid.cells.len() || grid.cells[target_idx].cell_type != 0 {
            continue;
        }

        let can_afford = if let Some(plant) = manager.get_plant_mut(parent_id) {
            if plant.total_energy >= GROWTH_COST {
                plant.total_energy -= GROWTH_COST;
                true
            } else {
                false 
            }
        } else {
            false
        };

        if can_afford {
            grid.cells[target_idx].cell_type = 3;
            grid.cells[target_idx].plant_id = parent_id;
            grid.cells[target_idx].water = 10.0;
            grid.cells[target_idx].cell_id = new_cell_id;
            grid.cells[target_idx].age = 0; 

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