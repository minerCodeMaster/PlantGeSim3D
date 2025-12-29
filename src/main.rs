use std::env;

use bevy::prelude::*;

mod camera; // Tell Rust this file exists
mod setup;
mod states;
mod set_fullscreen;
mod plant_component;
mod seed_plant;
mod update_mesh;
mod picker;
mod sunlight_simulation;
mod debug;

use crate::{camera::CameraControlPlugin, debug::{DebugUIPlugin}, picker::PickerPlugin, seed_plant::SeedPlantPlugin, set_fullscreen::SetWindowModPlugin, setup::SetupFieldPlugin, states::{pause_state::{PauseLogicPlugin, PausedState}, screen_state::{ScreenState, ScreenStatePlugin}}, sunlight_simulation::SunlightSimulationPlugin, update_mesh::UpdateMeshPlugin};

#[derive(Resource, Debug, Default)]
pub struct LaunchArgs {
    pub debug_mode: bool,
    pub fullscreen: bool
}

fn main() {

    let args: Vec<String> = env::args().collect();
    
    // Check if "--debug" is present
    let is_debug = args.contains(&"--debug".to_string());

    // Check if "--fullscreen" is present
    let is_fullscreen = args.contains(&"--fullscreen".to_string());

    println!("Launch Args: {:?}", args);
    
    App::new().add_plugins(DefaultPlugins)
    .insert_resource(LaunchArgs { debug_mode: is_debug, fullscreen: is_fullscreen })
    .add_plugins((DebugUIPlugin, UpdateMeshPlugin, SetupFieldPlugin, ScreenStatePlugin, SetWindowModPlugin, CameraControlPlugin, PauseLogicPlugin, SeedPlantPlugin, PickerPlugin, SunlightSimulationPlugin)) // <--- Logic injected here
    .init_state::<PausedState>()
    .init_state::<ScreenState>()
    .run();
}
