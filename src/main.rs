use std::env;

use bevy::{prelude::*, window::WindowResolution};
use bevy_prng::ChaCha8Rng;
use bevy_rand::prelude::*;
use rand::TryRngCore;
use rand_core::SeedableRng;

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

#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct WorldSeed {
    pub value: [u8; 32],
    pub just_updated: bool, // Flag to trigger logic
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
    .insert_resource(WorldSeed { value: [0; 32], just_updated: false })
    .add_plugins((DebugUIPlugin, UpdateMeshPlugin, SetupFieldPlugin, ScreenStatePlugin, SetWindowModPlugin, CameraControlPlugin, PauseLogicPlugin, SeedPlantPlugin, PickerPlugin, SunlightSimulationPlugin, GlobalTicker)) // <--- Logic injected here
    .add_plugins(EntropyPlugin::<ChaCha8Rng>::with_seed([0; 32]))
    .add_systems(Update, apply_manual_seed)
    .add_systems(Startup, random_seed)
    .init_state::<PausedState>()
    .init_state::<ScreenState>()
    .run();
}

pub fn apply_manual_seed(
    mut seed_res: ResMut<WorldSeed>,
    // We mutably access the Global Entropy resource provided by the plugin
    mut global_rng: Single<&mut ChaCha8Rng, With<GlobalRng>>,
) {
    if seed_res.just_updated {
        println!("♻️ Reseeding RNG with: {:?}", seed_res.value);
        
        // OVERWRITE the global RNG state
        // This resets the stream. The next fork_rng() will be deterministic based on this new seed.
        **global_rng = ChaCha8Rng::from_seed(seed_res.value);      
        
        seed_res.just_updated = false;
    }
}

fn random_seed(mut seed_res: ResMut<WorldSeed>) {
    let mut rng = rand::rng();
    let mut seed = [0u8; 32];

    // Check if the operation succeeded, then use the 'seed' variable directly
    if rng.try_fill_bytes(&mut seed).is_ok() {
        seed_res.value = seed; 
    }
    
    seed_res.just_updated = true;
    println!("🌱 Random Seed: {:?} 🌱", seed);
}