use std::env;

use bevy::{prelude::*, window::WindowResolution};

mod camera; // Tell Rust this file exists
mod setup;
mod states;
mod set_fullscreen;
mod plant_component;
// mod seed_plant;
mod update_mesh;
mod picker;
mod sunlight_simulation;
mod debug;
mod global_tickrate;
mod plants;

use crate::{camera::CameraControlPlugin, debug::DebugUIPlugin, global_tickrate::GlobalTicker, picker::PickerPlugin, plants::SeedPlantPlugin, set_fullscreen::SetWindowModPlugin, setup::SetupFieldPlugin, states::{pause_state::{PauseLogicPlugin, PausedState}, screen_state::{ScreenState, ScreenStatePlugin}}, sunlight_simulation::SunlightSimulationPlugin, update_mesh::UpdateMeshPlugin};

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

    std::panic::set_hook(Box::new(console_error_panic_hook::hook));
    
    App::new()
    .add_plugins(DefaultPlugins.set(WindowPlugin {
        primary_window: Some(Window {
            fit_canvas_to_parent: true,
            resolution: WindowResolution::new(1280, 720),
            ..Default::default()
        }),
        ..Default::default()
    }))
    .insert_resource(LaunchArgs { debug_mode: is_debug, fullscreen: is_fullscreen })
    .add_plugins((DebugUIPlugin, UpdateMeshPlugin, SetupFieldPlugin, ScreenStatePlugin, SetWindowModPlugin, CameraControlPlugin, PauseLogicPlugin, SeedPlantPlugin, PickerPlugin, SunlightSimulationPlugin, GlobalTicker)) // <--- Logic injected here
    .init_state::<PausedState>()
    .init_state::<ScreenState>()
    .run();
}
