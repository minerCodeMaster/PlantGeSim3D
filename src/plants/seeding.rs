use bevy::prelude::*;
use rand::Rng;
use crate::picker::PickerState;
use crate::plant_component::{Genome, Instructions, InstructionsVec, PlantGrid, PlantManager};
use crate::debug::log;
use bevy_prng::ChaCha8Rng;
use bevy_rand::prelude::*;

pub fn seed_plant(
    mut query: Query<&mut PlantGrid>,
    mouse: Res<ButtonInput<MouseButton>>,
    picker_state: Res<PickerState>,
    mut manager: ResMut<PlantManager>,
    mut global_rng: Single<&mut ChaCha8Rng, With<GlobalRng>>
) {
    if mouse.just_pressed(MouseButton::Left) {
        if let Some(coords) = picker_state.hovered_coordinate {
            for mut grid in query.iter_mut() {
                let idx = PlantGrid::get_index(coords.x as usize, coords.y as usize, coords.z as usize);
                
                // Ensure we are clicking on dirt (Type 2)
                if idx < grid.cells.len() && grid.cells[idx].cell_type != 2 {
                    return;
                }
                
                log("Seeding Plant Root");

                let root_idx = PlantGrid::get_index(coords.x as usize, coords.y as usize + 1, coords.z as usize);
                let random_color = [
                    (global_rng.random_range(0.0..0.8)),
                    (global_rng.random_range(0.8..1.0)),
                    (global_rng.random_range(0.0..0.8)),
                    255.0,];

                let genome = Genome { 
                    growth_rate: (global_rng.random_range(0.2..1.0)), 
                    max_height: global_rng.random_range(20..30), 
                    color_trait: random_color, 
                    instructions: create_genome(&mut *global_rng) 
                };
                
                let new_plant_id = manager.register_plant(
                    genome, 
                    (coords.x as usize, coords.y as usize, coords.z as usize),
                    &mut *global_rng
                );

                if root_idx < grid.cells.len() {
                    grid.cells[root_idx].cell_type = 3; // Bud
                    grid.cells[root_idx].water = 10.0;
                    grid.cells[root_idx].plant_id = new_plant_id;
                    grid.is_dirty = true;
                }
            }
        }
    }
}

pub fn create_genome(rng: &mut ChaCha8Rng) -> InstructionsVec {
    let mut genome = Vec::new();
    for _ in 1..20 {
        genome.push(Instructions {
            up: if rng.random_range(1..10) > 7 { rng.random_range(1..20) } else { 0 },
            right: if rng.random_range(1..10) > 7 { rng.random_range(1..20) } else { 0 },
            left: if rng.random_range(1..10) > 7 { rng.random_range(1..20) } else { 0 },
            forward: if rng.random_range(1..10) > 7 { rng.random_range(1..20) } else { 0 },
            back: if rng.random_range(1..10) > 7 { rng.random_range(1..20) } else { 0 },
        });
    }
    return InstructionsVec(genome);
}