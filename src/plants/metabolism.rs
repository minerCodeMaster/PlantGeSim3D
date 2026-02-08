use bevy::prelude::*;
use crate::plant_component::{PlantGrid, PlantManager};
use crate::plants::METABOLIC_COST; // Import constant from mod.rs

pub fn apply_metabolism(
    mut grid: Single<&mut PlantGrid>,
    mut manager: ResMut<PlantManager>,
) {
    let mut energy_harvest = vec![0.0; manager.plants.len()];
    let mut cell_counts = vec![0; manager.plants.len()];

    // --- PHASE 1: HARVEST & CENSUS ---
    for cell in grid.cells.iter_mut() {
        if (cell.plant_id as usize) < manager.plants.len() {
            // Count living cells (assuming 0 is Air)
            if cell.cell_type != 0 {
                cell_counts[cell.plant_id as usize] += 1;
            }

            // Harvest
            if cell.energy > 0.0 {
                energy_harvest[cell.plant_id as usize] += cell.energy;
                cell.energy = 0.0; // Reset
            }
        }
    }

    // --- PHASE 2: UPDATE PLANT MANAGER ---
    for (id, energy_gain) in energy_harvest.iter().enumerate() {
        if let Some(plant) = manager.get_plant_mut(id as u32) {
            plant.total_energy += *energy_gain;

            // Apply Metabolic Tax
            let maintenance_cost = (cell_counts[id] as f32) * METABOLIC_COST;
            plant.total_energy -= maintenance_cost;

            // Cap at 0 to prevent debt
            if plant.total_energy < 0.0 {
                plant.total_energy = 0.0;
            }
        }
    }
}