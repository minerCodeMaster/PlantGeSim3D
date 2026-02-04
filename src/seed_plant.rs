use bevy::prelude::*;
use crate::global_tickrate::Ticker;
use crate::picker::PickerState;
use crate::plant_component::{Cell, GRID_X, GRID_Y, GRID_Z, Genome, Instructions, InstructionsVec, PlantGrid, PlantManager};

use crate::debug::log;
use crate::states::pause_state::PausedState;

use std::collections::HashSet; // Nutné pro rychlé vyhledávání ID

pub struct SeedPlantPlugin;

impl Plugin for SeedPlantPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (seed_plant))
        .add_systems(Update, grow_plants.run_if(in_state(PausedState::Running)));
    }
}

pub fn create_genome(max_height: u32) -> InstructionsVec {
    let mut genome = Vec::new();
    for _ in 1..50 {
        genome.push(Instructions {
            up: if rand::random_range(1..10) > 5 { rand::random_range(1..50) } else { 0 },
            right: if rand::random_range(1..10) > 7 { rand::random_range(1..50) } else { 0 },
            left: if rand::random_range(1..10) > 7 { rand::random_range(1..50) } else { 0 },
            forward: if rand::random_range(1..10) > 7 { rand::random_range(1..50) } else { 0 },
            back: if rand::random_range(1..10) > 7 { rand::random_range(1..50) } else { 0 },
        });
    }
    return InstructionsVec(genome);
}

// Spawns just the initial root
fn seed_plant(
    mut query: Query<&mut PlantGrid>,
    mouse: Res<ButtonInput<MouseButton>>,
    picker_state: Res<PickerState>,
    mut manager: ResMut<PlantManager>,
) {
    if mouse.just_pressed(MouseButton::Left) {
        if let Some(coords) = picker_state.hovered_coordinate {
            for mut grid in query.iter_mut() {

                let cid = grid.cells[PlantGrid::get_index(coords.x as usize, coords.y as usize, coords.z as usize)].cell_type;
                if cid != 2 {
                    return;
                }
                
                log("Seeding Plant Root");

                let idx = PlantGrid::get_index(coords.x as usize, coords.y as usize + 1, coords.z as usize);

                let random_color = [
                    (rand::random_range(0.0..0.8)),
                    (rand::random_range(0.8..1.0)),
                    (rand::random_range(0.0..0.8)),
                    255.0,];

                let max_height = rand::random_range(20..30);

                let genome: Genome = Genome { growth_rate: (rand::random_range(0.2..1.0)), max_height: (max_height), color_trait: (random_color), instructions: create_genome(max_height) };
                
                let new_plant_id = manager.register_plant(
                    genome, 
                    (coords.x as usize, coords.y as usize, coords.z as usize)
                );

                if idx < grid.cells.len() {
                    grid.cells[idx].cell_type = 3; // 3 = Offspring
                    grid.cells[idx].water = 10.0;
                    grid.cells[idx].plant_id = new_plant_id;
                    grid.is_dirty = true;
                }
            }
        }
    }
}

// 2. The Growth System using the Tickrate
fn grow_plants(
    ticker: ResMut<Ticker>,
    mut query: Single<&mut PlantGrid>,
    mut manager: ResMut<PlantManager>,
) {

    if ticker.0.just_finished() {
        // --- GROWTH LOGIC HAPPENS HERE ---
        manage_seeds(&mut query, &mut manager);
        grow_plant(&mut query, &mut manager);
        scatter_seeds_on_death(&mut manager, &mut query);
    }
}

fn grow_plant(grid: &mut PlantGrid, manager: &mut PlantManager) {
    let mut grown = false;
    // Store pending updates here: (source_index, target_index, new_cell_id, plant_id)
    let mut pending_growth: Vec<(usize, usize, u32, u32)> = Vec::new(); 

    let mut energy_harvest = vec![0.0; manager.plants.len()];

    for cell in grid.cells.iter_mut() {
        if cell.energy > 0.0 {
            // Safety check for ID bounds
            if (cell.plant_id as usize) < energy_harvest.len() {
                energy_harvest[cell.plant_id as usize] += cell.energy;
            }
            cell.energy = 0.0; // Reset energy (Write allowed here)
        }
    }

    for (idx, cell) in grid.cells.iter().enumerate() {

        // Check if it's a Bud (3)
        if idx < grid.cells.len() && grid.cells[idx].cell_type == 3 {
            let parent_id = grid.cells[idx].plant_id;

            let (max_height, instructions_vec) = match manager.get_plant(parent_id) {
                Some(p) => {
                    // Pokud je rostlina stará, ignorujeme ji (bude smazána v age_systems)
                    if p.age >= p.genome.max_height as f32 { continue; }
                    (p.genome.max_height, &p.genome.instructions)
                },
                None => continue,
            };

            // Get Instruction
            // Using 'cell_id' as index for instructions (Genetic Reader)
            if let Some(instruction) = instructions_vec.0.get(cell.cell_id as usize) {
                
                let (x, y, z) = PlantGrid::get_xyz(idx);
                // Define a helper to check bounds and queue growth
                let mut try_queue = |nx: usize, ny: usize, nz: usize, code: u32| {
                    let target_idx = PlantGrid::get_index(nx, ny, nz);
                    // Kontrola bounds a vzduchu (typ 0)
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

    // Update the global PlantManager with the energy we just harvested
    for (id, energy) in energy_harvest.iter().enumerate() {
        if *energy > 0.0 {
            if let Some(plant) = manager.get_plant_mut(id as u32) {
                plant.total_energy += *energy;
            }
        }
    }

    // --- PASS 2: APPLY (Write Only) ---
    // Now that the loops are done, we can safely update the grid
    for (source_idx, target_idx, new_cell_id, parent_id) in pending_growth {
        
        // 1. Collision Check
        if target_idx >= grid.cells.len() || grid.cells[target_idx].cell_type != 0 {
            continue;
        }

        // 2. Energy Check (The new logic)
        let can_afford = if let Some(plant) = manager.get_plant_mut(parent_id) {
            if plant.total_energy >= 1.5 {
                plant.total_energy -= 1.5;
                true
            } else {
                false
            }
        } else {
            false
        };

        if can_afford {
            // Create new Bud
            grid.cells[target_idx].cell_type = 3;
            grid.cells[target_idx].plant_id = parent_id;
            grid.cells[target_idx].water = 10.0;
            grid.cells[target_idx].cell_id = new_cell_id;
            grid.cells[target_idx].age = 0; // Reset age for new cell

            // Turn old Bud into Stem
            grid.cells[source_idx].cell_type = 1;
            
            grown = true;
        }
    }
    
    if grown {
        age_cells(grid);
        grid.is_dirty = true;
    }
}

// 3. Optimalizace age_cells (Linear Scan + Early Exit)
pub fn age_cells(grid: &mut PlantGrid) {
    let mut changed = false;

    // Zase lineární iterace - mnohem rychlejší cache access
    for cell in grid.cells.iter_mut() {
        // Zajímá nás jen typ 3 (Bud), ostatní ignorujeme hned
        if cell.cell_type == 3 {
            cell.age += 1;
            if cell.age > 2 {
                cell.cell_type = 1; // Change to Stem
                changed = true;
            }
        }
    }

    if changed {
        grid.is_dirty = true;
    }
}

pub fn scatter_seeds_on_death(manager: &mut PlantManager, grid: &mut PlantGrid) {
    
    // 1. KROK: Identifikace rostlin, které mají zemřít v tomto snímku
    let mut dying_plant_ids: HashSet<u32> = HashSet::new();

    for plant_opt in manager.plants.iter_mut() {
        if let Some(plant) = plant_opt {
            if plant.alive {
                plant.age += 1.0;
                
                // Pokud překročila maximální výšku (nebo jiný limit věku)
                if plant.age > plant.genome.max_height as f32 {
                    plant.alive = false; // Označíme jako mrtvou
                    dying_plant_ids.insert(plant.id);
                }
            }
        }
    }

    // Pokud nikdo neumírá, končíme (žádný průchod gridem = 0 ms CPU time)
    if dying_plant_ids.is_empty() {
        return;
    }

    // 2. KROK: Jediný bleskový průchod mřížkou
    let mut grid_changed = false;

    for cell in grid.cells.iter_mut() {
        // Rychlý filtr: Zajímá nás jen Stonek (1) nebo Pupen (3)
        // A jen pokud patří rostlině, která právě umírá
        if (cell.cell_type == 1 || cell.cell_type == 3) && dying_plant_ids.contains(&cell.plant_id) {
            
            if cell.cell_type == 1 {
                // SCÉNÁŘ A: Stonek -> Smazat (Vzduch)
                *cell = Cell::default();
            } else {
                // SCÉNÁŘ B: Pupen -> Semínko
                cell.cell_type = 4; 
                // Resetujeme parametry, aby semínko začalo "čerstvé"
                cell.age = 0;
                cell.water = 10.0; // Dáme mu trochu vody do začátku
                // DŮLEŽITÉ: Necháváme 'cell.plant_id' stejné! 
                // Semínko si nese ID rodiče, aby si pak mohlo přečíst jeho genom.
            }
            
            grid_changed = true;
        }
    }

    if grid_changed {
        grid.is_dirty = true;
    }
}

pub fn manage_seeds(
    grid: &mut PlantGrid,
    manager: &mut PlantManager
) {
    let mut seeds = Vec::new();
    for (i, cell) in grid.cells.iter().enumerate() {
        if cell.cell_type == 4 {
            let xyz = PlantGrid::get_xyz(i);
            let next_idx = PlantGrid::get_index(xyz.0, xyz.1 - 1, xyz.2);
            let info = (cell.plant_id, cell.energy);
            seeds.push((next_idx, info, i));
        }
    }

    if !seeds.is_empty() {
        let mut deleted = Vec::new();
        for (idx, info, old_idx) in &seeds {
            match grid.cells[*idx].cell_type {
                0 => {
                    grid.cells[*idx].cell_type = 4;
                    grid.cells[*idx].plant_id = info.0;
                    grid.cells[*idx].energy = info.1;

                    grid.cells[*old_idx] = Cell::default();
                }
                1 => {
                    grid.cells[*old_idx] = Cell::default();
                    deleted.push(info.0);
                }
                2 => {
                    // if rand::random() {
                        let coords = PlantGrid::get_xyz(*old_idx);

                        let original_genome = &manager.get_plant(info.0).unwrap().genome;

                        let mut genome = original_genome.clone();
                        genome.mutate();

                        let new_plant_id = manager.register_plant(
                            genome.clone(), 
                            (coords.0 as usize, coords.1 as usize, coords.2 as usize)
                        );

                        grid.cells[*old_idx].cell_type = 3;
                        grid.cells[*old_idx].cell_id = 1;
                        grid.cells[*old_idx].plant_id = new_plant_id;
                        deleted.push(info.0);
                    // }else{
                    //     grid.cells[*old_idx] = Cell::default();
                    //     deleted.push(info.0);
                    // }
                }
                _ => {
                    grid.cells[*old_idx] = Cell::default();
                    deleted.push(info.0);
                }
            }
        }

        for id in deleted {
            let mut count = 0;
            for (_, (i, _), _) in &seeds {
                if *i == id {
                    count += 1;
                }
            }
            if count == 1 {
                manager.kill_plant(id);
                log("Killed plant");
            }
        }
        grid.is_dirty = true;
    }
}