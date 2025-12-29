use bevy::prelude::*;
use std::time::Duration;
use crate::plant_component::{GRID_X, GRID_Y, GRID_Z, PlantGrid};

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
    keys: Res<ButtonInput<KeyCode>>,
) {
    if keys.just_pressed(KeyCode::Space) {
        log("Seeding Plant Root");
        for mut grid in query.iter_mut() {
            
            let center_x = GRID_X / 2;
            let center_y = GRID_Y / 2;
            let center_z = GRID_Z / 2;

            let idx = PlantGrid::get_index(center_x, center_y, center_z);

            let random_color = [
                (rand::random_range(0.0..0.8)),
                (rand::random_range(0.8..1.0)),
                (rand::random_range(0.0..0.8)),
                255.0,];
            
            if idx < grid.cells.len() {
                grid.cells[idx].cell_type = 1; // 1 = Stem/Root
                grid.cells[idx].water = 10.0;
                grid.cells[idx].color = random_color;
                grid.is_dirty = true;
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
    let center_x = GRID_X / 2;
    let center_z = GRID_Z / 2;
    
    // Find highest current block at center
    for y in (0..GRID_Y).rev() {
        let idx = PlantGrid::get_index(center_x, y, center_z);
        if idx < grid.cells.len() && grid.cells[idx].cell_type == 1 {
            let parent_color = grid.cells[idx].color;
            // Found top, grow one above
            let next_idx = PlantGrid::get_index(center_x, y + 1, center_z);
            if next_idx < grid.cells.len() {
                grid.cells[next_idx].cell_type = 1;
                grid.cells[next_idx].water = 10.0;
                grid.cells[next_idx].color = parent_color;
                grid.is_dirty = true;
                let log_text = format!("Grew at Y: {}", (y + 1));
                log(&log_text);
                return;
            }
        }
    }
}