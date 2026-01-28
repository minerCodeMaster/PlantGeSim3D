use bevy::prelude::*;
use crate::{plant_component::{GRID_X, GRID_Y, GRID_Z, PlantGrid}, states::pause_state::PausedState};

pub struct SunlightSimulationPlugin;

impl Plugin for SunlightSimulationPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, simulate_sunlight.run_if(in_state(PausedState::Running))).init_resource::<SunTimer>();
    }
}

use bevy::tasks::ComputeTaskPool; // Potřeba pro paralelismus

#[derive(Resource)]
struct SunTimer(Timer);

impl Default for SunTimer {
    fn default() -> Self {
        // Spustit jen jednou za 0.2 sekundy (5 FPS pro logiku)
        Self(Timer::from_seconds(0.2, TimerMode::Repeating))
    }
}

fn simulate_sunlight(
    time: Res<Time>, 
    mut timer: ResMut<SunTimer>, 
    mut query: Query<&mut PlantGrid>
) {
    // 1. THROTTLING: Pokud neuběhl čas, nic nedělej.
    if !timer.0.tick(time.delta()).is_finished() {
        return;
    }

    // 2. PARALELISMUS: Použij par_iter_mut() místo iter_mut()
    // Bevy automaticky rozdělí práci mezi všechna jádra procesoru.
    query.par_iter_mut().for_each(|mut grid| {
        
        // Zde je tvá logika, ale běžící na 8+ jádrech najednou
        for x in 0..GRID_X {
            for z in 0..GRID_Z {
                let mut sunlight_intensity = 1.0;
                
                // Optimalizace: Pokud je světlo 0, breakni loop dřív
                for y in (0..GRID_Y).rev() {
                    if sunlight_intensity <= 0.01 { break; } // Early exit!

                    let idx = PlantGrid::get_index(x, y, z);
                    let cell = &mut grid.cells[idx];

                    if cell.cell_type == 1 { 
                        cell.energy += sunlight_intensity;
                        sunlight_intensity *= 0.5;
                    }
                     // Air (0) nechává světlo projít, nemusíme nic dělat
                }
            }
        }
    });
}