use bevy::prelude::*;
use crate::plant_component::{GRID_X, GRID_Y, GRID_Z, PlantGrid};

pub struct SeedPlantPlugin;

impl Plugin for SeedPlantPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, seed_plant);
    }
}

fn seed_plant(
    mut query: Query<&mut PlantGrid>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if keys.just_pressed(KeyCode::Space) {
        for mut grid in query.iter_mut() {
            println!("Spawning Plant at World Center...");

            // 1. Calculate Center Indices
            // We want the plant to start at World(0,0,0).
            // Since Grid(0,0,0) is World(-16, -32, -16), we must add half the grid size.
            let center_x = GRID_X / 2; // 16
            let center_y = GRID_Y / 2; // 32 (This puts the "root" at World Y=0)
            let center_z = GRID_Z / 2; // 16

            // 2. Create Stem (Growing UP from the center)
            for y in 0..15 {
                // Note: We add 'y' to center_y
                let idx = PlantGrid::get_index(center_x, center_y + y, center_z);
                
                // Safety check to prevent crashing if we go too high
                if idx < grid.cells.len() {
                    grid.cells[idx].cell_type = 1; // 1 = Stem
                    grid.cells[idx].water = 10.0;
                }
            }

            grid.is_dirty = true;
        }
    }
}