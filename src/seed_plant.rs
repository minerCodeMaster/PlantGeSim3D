use bevy::input::mouse::MouseButtonInput;
use bevy::prelude::*;
use std::time::Duration;
use crate::picker::PickerState;
use crate::plant_component::{GRID_X, GRID_Y, GRID_Z, Genome, PlantGrid, PlantManager};

use crate::debug::log;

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
        .add_systems(Update, (seed_plant, grow_plants, adjust_tickrate));
    }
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
            log("Seeding Plant Root");
            for mut grid in query.iter_mut() {
                
                let idx = PlantGrid::get_index(coords.x as usize, coords.y as usize + 1, coords.z as usize);

                let random_color = [
                    (rand::random_range(0.0..0.8)),
                    (rand::random_range(0.8..1.0)),
                    (rand::random_range(0.0..0.8)),
                    255.0,];

                let genome: Genome = Genome { growth_rate: (rand::random_range(0.2..1.0)), max_height: (rand::random_range(20..30)), color_trait: (random_color) };
                
                let new_plant_id = manager.register_plant(
                    genome, 
                    (coords.x as usize, coords.y as usize, coords.z as usize)
                );

                if idx < grid.cells.len() {
                    grid.cells[idx].cell_type = 1; // 1 = Stem/Root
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
    mut query: Query<&mut PlantGrid>,
) {
    // Tick the timer
    settings.timer.tick(time.delta());

    if settings.timer.just_finished() {
        // --- GROWTH LOGIC HAPPENS HERE ---
        for mut grid in query.iter_mut() {
            // Example Logic: Find the highest stem and add 1 block on top
            // (Replace this with your actual L-System or neighbor logic)
            grow_step_example(&mut grid); 
        }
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

// Helper: Simple logic to extend the plant upward by 1 block
fn grow_step_example(grid: &mut PlantGrid) {
    let mut grown = false;
    
    for x in 0..GRID_X {
        for z in 0..GRID_Z {
            // Use Option to track if we actually found a plant
            let mut highest_y_found: Option<usize> = None;

            // Find highest current block at this location
            for y in (0..GRID_Y).rev() {
                let idx = PlantGrid::get_index(x, y, z);
                
                // Check bounds and if it's a valid stem (cell_type == 1)
                if idx < grid.cells.len() && grid.cells[idx].cell_type == 1 {
                    highest_y_found = Some(y);
                    break;
                }
            }

            // Only grow if we explicitly found a plant in this column
            // ... inside the loop ...
            if let Some(y) = highest_y_found {
                let next_idx = PlantGrid::get_index(x, y + 1, z);
                
                if next_idx < grid.cells.len() {
                    let prev_idx = PlantGrid::get_index(x, y, z);
                    let parent_id = grid.cells[prev_idx].plant_id; // Get ID from below
                    
                    grid.cells[next_idx].cell_type = 1;
                    grid.cells[next_idx].plant_id = parent_id; // Just copy the ID
                    grid.cells[next_idx].water = 10.0;
                    
                    grid.is_dirty = true;
                    grown = true;
                }
            }
        }
    }
    
    if grown {
        println!("Grew all top cells");
    }
}
