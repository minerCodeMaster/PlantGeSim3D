use bevy::prelude::*;

mod camera; // Tell Rust this file exists
mod setup;
mod states;
mod set_fullscreen;
mod plant_component;
mod seed_plant;
mod update_mesh;
mod debug_picker;
mod sunlight_simulation;

use crate::{camera::CameraControlPlugin, debug_picker::DebugPickerPlugin, seed_plant::SeedPlantPlugin, set_fullscreen::SetWindowModPlugin, setup::SetupFieldPlugin, states::{pause_state::{PauseLogicPlugin, PausedState}, screen_state::{ScreenState, ScreenStatePlugin}}, sunlight_simulation::SunlightSimulationPlugin, update_mesh::UpdateMeshPlugin};

fn main() {
    App::new().add_plugins(DefaultPlugins)
    .add_plugins((CameraControlPlugin, PauseLogicPlugin, SetupFieldPlugin, ScreenStatePlugin, SetWindowModPlugin, SeedPlantPlugin, UpdateMeshPlugin, DebugPickerPlugin, SunlightSimulationPlugin)) // <--- Logic injected here
    // .add_systems(Startup, setup_ui)
    // .add_systems(Update, (simulate_sunlight).chain())
    .init_state::<PausedState>()
    .init_state::<ScreenState>()
    .run();
}
