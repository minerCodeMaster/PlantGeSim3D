// src/plants/mod.rs
use bevy::prelude::*;
use crate::states::pause_state::PausedState;
use crate::global_tickrate::Ticker;

pub mod seeding;
pub mod metabolism;
pub mod growth;
pub mod lifecycle;

// Constants visible to all sub-systems
pub const METABOLIC_COST: f32 = 0.5;
pub const GROWTH_COST: f32 = 1.5;

pub struct SeedPlantPlugin;

// Define a SystemSet to enforce order
#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub enum PlantSystemSet {
    Physics,    // Step 1: Seeds fall / settle
    Metabolism, // Step 2: Harvest energy & Pay taxes
    Growth,     // Step 3: Expand
    Lifecycle,  // Step 4: Age, Die, Scatter seeds
}

impl Plugin for SeedPlantPlugin {
    fn build(&self, app: &mut App) {
        // 1. Configure the Set Order
        app.configure_sets(Update, (
            PlantSystemSet::Physics,
            PlantSystemSet::Metabolism,
            PlantSystemSet::Growth,
            PlantSystemSet::Lifecycle,
        ).chain()); // .chain() forces them to run 1 -> 2 -> 3 -> 4

        // 2. Register Systems
        app.add_systems(Update, seeding::seed_plant);
        
        // 3. Register the Simulation Pipeline (Only runs when Ticker fires & Not Paused)
        app.add_systems(Update, (
            lifecycle::manage_seeds.in_set(PlantSystemSet::Physics),
            metabolism::apply_metabolism.in_set(PlantSystemSet::Metabolism),
            growth::grow_plant_system.in_set(PlantSystemSet::Growth),
            (
                growth::age_cells, 
                lifecycle::scatter_seeds_on_death
            ).chain().in_set(PlantSystemSet::Lifecycle),
        ).run_if(in_state(PausedState::Running)).run_if(should_tick));
    }
}

// Helper condition to check your custom Ticker
fn should_tick(ticker: Res<Ticker>) -> bool {
    ticker.timer.just_finished() && ticker.step % 2 != 1
}