use bevy::prelude::*;
use std::time::Duration;
use crate::picker::PickerState;
use crate::plant_component::{Cell, GRID_X, GRID_Y, GRID_Z, Genome, Instructions, InstructionsVec, PlantGrid, PlantManager};

use crate::debug::log;
use crate::states::pause_state::PausedState;

use std::collections::HashSet; // Nutné pro rychlé vyhledávání ID

// 1. Define a Resource to hold the tickrate configuration
#[derive(Resource)]
pub struct GrowthSettings {
    pub timer: Timer,
}

impl Default for GrowthSettings {
    fn default() -> Self {
        Self {
            // Default: Grow every 0.5 seconds, repeating
            timer: Timer::from_seconds(0.5, TimerMode::Repeating),
        }
    }
}

pub struct SeedPlantPlugin;

impl Plugin for SeedPlantPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GrowthSettings>() // Initialize the resource
        .add_systems(Update, (seed_plant, adjust_tickrate))
        .add_systems(Update, grow_plants.run_if(in_state(PausedState::Running)));
    }
}

pub fn create_genome(max_height: u32) -> InstructionsVec {
    let mut genome = Vec::new();
    for _ in 1..max_height {
        genome.push(Instructions {
            up: if rand::random_range(1..10) > 5 { rand::random_range(1..max_height) } else { 0 },
            right: if rand::random_range(1..10) > 7 { rand::random_range(1..max_height) } else { 0 },
            left: if rand::random_range(1..10) > 7 { rand::random_range(1..max_height) } else { 0 },
            forward: if rand::random_range(1..10) > 7 { rand::random_range(1..max_height) } else { 0 },
            back: if rand::random_range(1..10) > 7 { rand::random_range(1..max_height) } else { 0 },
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
    time: Res<Time>,
    mut settings: ResMut<GrowthSettings>,
    mut query: Single<&mut PlantGrid>,
    mut manager: ResMut<PlantManager>,
) {
    // Tick the timer
    settings.timer.tick(time.delta());

    if settings.timer.just_finished() {
        // --- GROWTH LOGIC HAPPENS HERE ---
        manage_seeds(&mut query, &mut manager);
        grow_plant(&mut query, &mut manager);
        scatter_seeds_on_death(&mut manager, &mut query);
    }
}

// 3. System to edit tickrate midrun
// TODO: Make thgis more responsive
fn adjust_tickrate(
    keys: Res<ButtonInput<KeyCode>>,
    mut settings: ResMut<GrowthSettings>,
) {
    let mut changed = false;
    let current_duration = settings.timer.duration().as_secs_f32();
    
    // Key Up: Faster (Lower duration)
    if keys.just_pressed(KeyCode::ArrowUp) {
        let new_duration = (current_duration - 0.1).max(0.05); // Cap at 0.05s
        settings.timer.set_duration(Duration::from_secs_f32(new_duration));
        println!("Tickrate increased: Every {:.2}s", new_duration);
        changed = true;
    }

    // Key Down: Slower (Higher duration)
    if keys.just_pressed(KeyCode::ArrowDown) {
        let new_duration = current_duration + 0.1;
        settings.timer.set_duration(Duration::from_secs_f32(new_duration));
        println!("Tickrate decreased: Every {:.2}s", new_duration);
        changed = true;
    }

    // Reset timer immediately if changed so we don't wait for the old long cycle
    if changed {
        settings.timer.reset();
    }
}

fn grow_plant(grid: &mut PlantGrid, manager: &mut PlantManager) {
    let mut grown = false;
    // Store pending updates here: (source_index, target_index, new_cell_id, plant_id)
    let mut pending_growth: Vec<(usize, usize, u32, u32)> = Vec::new(); 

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

    // --- PASS 2: APPLY (Write Only) ---
    // Now that the loops are done, we can safely update the grid
    for (source_idx, target_idx, new_cell_id, parent_id) in pending_growth {
        
        // Double check target is still empty (in case two plants fought for same spot)
        if grid.cells[target_idx].cell_type == 0 {
            // Create new Bud
            grid.cells[target_idx].cell_type = 3;
            grid.cells[target_idx].plant_id = parent_id;
            grid.cells[target_idx].water = 10.0;
            grid.cells[target_idx].cell_id = new_cell_id;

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

// pub fn wipe_plant(
//     grid: &mut PlantGrid, 
//     target_id: u32
// ) {
//     // 1. Remove the "Soul" (Recycle the ID)
//     // manager.kill_plant(target_id);

//     // 2. Remove the "Body" (Erase Voxels)
//     // We iterate all cells. Since this is a flat array, it's very fast.
//     let mut cells_removed = 0;
    
//     for i in 0..grid.cells.len() {
//         // Safety Check: Only target active PLANT cells (Type 1 or 3)
//         // This prevents us from accidentally clearing "Air" that happens to have ID 0
//         if grid.cells[i].cell_type == 1 && grid.cells[i].plant_id == target_id {
//             // Reset to clean state (Type 0, ID 0, etc.)
//             grid.cells[i] = Cell::default();
//             cells_removed += 1;
//         } else if grid.cells[i].cell_type == 3 && grid.cells[i].plant_id == target_id {
//             grid.cells[i].cell_type = 4;
//         }
//     }

//     // Only force a mesh rebuild if we actually changed something
//     if cells_removed > 0 {
//         grid.is_dirty = true;
//         let text = format!("Killed plant ID {}: Removed {} cells.", target_id, cells_removed);
//         log(&text);
//     }
// }

// 2. Sloučená a optimalizovaná funkce pro stárnutí a mazání
// Řeší problém "Death Lag Spike" pomocí BATCHINGU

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
                    if rand::random() {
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
                    }else{
                        grid.cells[*old_idx] = Cell::default();
                        deleted.push(info.0);
                    }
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