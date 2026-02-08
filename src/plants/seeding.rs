use bevy::prelude::*;
use crate::picker::PickerState;
use crate::plant_component::{Genome, Instructions, InstructionsVec, PlantGrid, PlantManager};
use crate::debug::log;

pub fn seed_plant(
    mut query: Query<&mut PlantGrid>,
    mouse: Res<ButtonInput<MouseButton>>,
    picker_state: Res<PickerState>,
    mut manager: ResMut<PlantManager>,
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
                    (rand::random_range(0.0..0.8)),
                    (rand::random_range(0.8..1.0)),
                    (rand::random_range(0.0..0.8)),
                    255.0,];

                let genome = Genome { 
                    growth_rate: (rand::random_range(0.2..1.0)), 
                    max_height: rand::random_range(20..30), 
                    color_trait: random_color, 
                    instructions: create_genome() 
                };
                
                let new_plant_id = manager.register_plant(
                    genome, 
                    (coords.x as usize, coords.y as usize, coords.z as usize)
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

pub fn create_genome() -> InstructionsVec {
    let mut genome = Vec::new();
    for _ in 1..20 {
        genome.push(Instructions {
            up: if rand::random_range(1..10) > 7 { rand::random_range(1..20) } else { 0 },
            right: if rand::random_range(1..10) > 7 { rand::random_range(1..20) } else { 0 },
            left: if rand::random_range(1..10) > 7 { rand::random_range(1..20) } else { 0 },
            forward: if rand::random_range(1..10) > 7 { rand::random_range(1..20) } else { 0 },
            back: if rand::random_range(1..10) > 7 { rand::random_range(1..20) } else { 0 },
        });
    }
    return InstructionsVec(genome);
}