use bevy::prelude::*;
use crate::{plant_component::{GRID_X, GRID_Y, GRID_Z, PlantGrid}, states::pause_state::PausedState};

pub struct SunlightSimulationPlugin;

impl Plugin for SunlightSimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, simulate_sunlight.run_if(in_state(PausedState::Running)));
    }
}

fn simulate_sunlight(mut query: Query<&mut PlantGrid>) {
    for mut grid in query.iter_mut() {
        // Iterate over every vertical column (X, Z)
        for x in 0..GRID_X {
            for z in 0..GRID_Z {
                let mut sunlight_intensity = 1.0;

                // Top-down propagation (Y-axis)
                for y in (0..GRID_Y).rev() {
                    let idx = PlantGrid::get_index(x, y, z);
                    let cell = &mut grid.cells[idx];

                    // Logic: Air lets light pass, Leaves absorb it
                    if cell.cell_type == 0 { 
                        // Air: light passes through
                        continue; 
                    } else if cell.cell_type == 1 { // Example: 2 is Leaf
                        cell.energy += sunlight_intensity;
                        sunlight_intensity *= 0.5; // Occlusion
                    }
                }
            }
        }
    }
}
