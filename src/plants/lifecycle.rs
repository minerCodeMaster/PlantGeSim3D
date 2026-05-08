use bevy::prelude::*;
use crate::{global_tickrate::Ticker, plant_component::{Cell, PlantGrid, PlantManager}, VidiChart};
use std::collections::HashSet;
use bevy_prng::ChaCha8Rng;
use bevy_rand::prelude::*;

pub fn scatter_seeds_on_death(
    mut manager: ResMut<PlantManager>, 
    mut grid: Single<&mut PlantGrid>,
    ticker: Res<Ticker>,
    mut chart: Option<ResMut<VidiChart>>,
) {
    // 1. Identify dying plants
    let mut dying_plant_ids: HashSet<u32> = HashSet::new();

    for plant_opt in manager.plants.iter_mut() {
        if let Some(plant) = plant_opt {
            if plant.alive {
                plant.age += 1.0;
                if plant.age > plant.genome.max_height as f32 {
                    plant.alive = false;
                    dying_plant_ids.insert(plant.id);
                    
                    if let Some(chart) = chart.as_mut() {
                        chart.death_count += 1;
                        chart.total_age += plant.genome.max_height as f32;
                        let avg = chart.total_age / chart.death_count as f32;
                        let tick = ticker.step as f32;
                        let _ = chart.dash.append_points_2d(0, 0, &[(tick, plant.genome.max_height as f32)]);
                        let _ = chart.dash.append_points_2d(0, 1, &[(tick, avg)]);
                    }
                }
            }
        }
    }

    if dying_plant_ids.is_empty() { return; }

    // 2. Clear stems, turn buds to seeds
    let mut grid_changed = false;
    for cell in grid.cells.iter_mut() {
        if (cell.cell_type == 1 || cell.cell_type == 3) && dying_plant_ids.contains(&cell.plant_id) {
            if cell.cell_type == 1 {
                *cell = Cell::default(); // Remove Stem
            } else {
                cell.cell_type = 4; // Turn Bud to Seed
                cell.age = 0;
                cell.water = 10.0;
            }
            grid_changed = true;
        }
    }

    if grid_changed { grid.is_dirty = true; }
}

pub fn manage_seeds(
    mut grid: Single<&mut PlantGrid>,
    mut manager: ResMut<PlantManager>,
    mut global_rng: Single<&mut ChaCha8Rng, With<GlobalRng>>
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
        let mut deleted_plants = Vec::new();
        
        for (target_idx, info, source_idx) in &seeds {
            if *target_idx >= grid.cells.len() { continue; }

            match grid.cells[*target_idx].cell_type {
                0 => { // Air -> Fall down
                    grid.cells[*target_idx].cell_type = 4;
                    grid.cells[*target_idx].plant_id = info.0;
                    grid.cells[*target_idx].energy = info.1;
                    grid.cells[*source_idx] = Cell::default();
                }
                1 => { // Restored your Stem collision logic
                    grid.cells[*source_idx] = Cell::default();
                    deleted_plants.push(info.0);
                }
                2 => { // Dirt -> Plant Logic (Sprout)
                    let coords = PlantGrid::get_xyz(*source_idx); 
                    if let Some(parent) = manager.get_plant(info.0) {
                        let mut genome = parent.genome.clone();
                        genome.mutate(&mut global_rng); 

                        let new_plant_id = manager.register_plant(
                            genome, 
                            (coords.0 as usize, coords.1 as usize, coords.2 as usize),
                            &mut global_rng
                        );

                        grid.cells[*source_idx].cell_type = 3; 
                        grid.cells[*source_idx].cell_id = 1;
                        grid.cells[*source_idx].plant_id = new_plant_id;
                    }
                    deleted_plants.push(info.0); 
                }
                _ => { // Hit something else -> Die
                    grid.cells[*source_idx] = Cell::default();
                    deleted_plants.push(info.0);
                }
            }
        }

        // --- RESTORED EXACT DELETION LOGIC ---
        // This ensures the parent plant is ONLY killed if this is 
        // the absolute last seed belonging to that parent currently falling.
        for id in deleted_plants {
            let mut count = 0;
            for (_, (info_id, _), _) in &seeds {
                if *info_id == id {
                    count += 1;
                }
            }
            if count == 1 {
                manager.kill_plant(id);
                crate::debug::log("Killed plant");
            }
        }
        grid.is_dirty = true;
    }
}