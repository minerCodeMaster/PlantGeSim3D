use std::{env, fs::{File, OpenOptions}, sync::{Mutex, OnceLock}, time::Duration};
use std::io::Write;

use bevy::{prelude::*, time::common_conditions::on_timer, window::WindowResolution};
use bevy_prng::ChaCha8Rng;
use bevy_rand::prelude::*;
use rand::TryRngCore;
use rand_core::SeedableRng;
use sha2::{Sha256, Digest};
use vidi_charts::prelude::*;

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

use crate::{camera::CameraControlPlugin, debug::DebugUIPlugin, global_tickrate::GlobalTicker, picker::PickerPlugin, plant_component::{Cell, Genome, INS_X, INS_Y, INS_Z, InspectorGrid, InspectorManager, PlantGrid}, plants::SeedPlantPlugin, set_fullscreen::SetWindowModPlugin, setup::SetupFieldPlugin, states::{pause_state::{PauseLogicPlugin, PausedState}, screen_state::{ScreenState, ScreenStatePlugin}}, sunlight_simulation::SunlightSimulationPlugin, update_mesh::UpdateMeshPlugin};

#[derive(Resource, Debug, Default)]
pub struct LaunchArgs {
    pub debug_mode: bool,
    pub fullscreen: bool,
}

#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct WorldSeed {
    pub value: [u8; 32],
    pub just_updated: bool, // Flag to trigger logic
}

#[derive(States, Default, Debug, Clone, Eq, PartialEq, Hash)]
pub enum SimState {
    #[default]
    MainSim,
    InspectMode,
}

// Holds the genome of the plant you clicked on
#[derive(Resource)]
pub struct InspectedGenome(pub Genome);

// Tag for your main grid entity
#[derive(Component)]
pub struct MainWorldTag;

// Tag for your isolated inspector grid entity
#[derive(Component)]
pub struct InspectorWorldTag;

#[derive(Resource)]
pub struct VidiChart {
    pub dash: WebDashboard,
    pub total_age: f32,
    pub death_count: u32,
}

fn main() {

    let args: Vec<String> = env::args().collect();
    
    // Check if "--debug" is present
    let is_debug = args.contains(&"--debug".to_string());

    // Check if "--fullscreen" is present
    let is_fullscreen = args.contains(&"--fullscreen".to_string());

    // let mut file = OpenOptions::new()
    //     .create(true)
    //     .append(true) // Keeps existing data
    //     .open("data_log.csv")
    //     .expect("Could not open data_log.csv");

    // let _ = writeln!(file, "Tick,Age");

    // let _ = CSV_LOG_FILE.set(Mutex::new(file));

    // 🌐 WEB VERSION: Grabs the seed string from the URL
    #[cfg(target_arch = "wasm32")]
    fn get_manual_seed() -> Option<String> {
        let window = web_sys::window()?;
        let search = window.location().search().ok()?;
        
        let query = search.trim_start_matches('?');
        for pair in query.split('&') {
            let mut parts = pair.split('=');
            if let (Some(key), Some(value)) = (parts.next(), parts.next()) {
                if key == "seed" {
                    web_sys::console::log_1(&format!("Seed String: {}", value).into());
                    return Some(value.to_string()); // Return as String!
                }
            }
        }
        None
    }

    // 💻 DESKTOP VERSION: Grabs the seed string from the CLI
    #[cfg(not(target_arch = "wasm32"))]
    fn get_manual_seed() -> Option<String> {
        let args: Vec<String> = std::env::args().collect();
        args.iter()
            .find(|arg| arg.starts_with("--seed="))
            .and_then(|arg| arg.split('=').nth(1))
            .map(|s| s.to_string()) // Return as String!
    }

    let manual_seed_opt = get_manual_seed();

    std::panic::set_hook(Box::new(console_error_panic_hook::hook));
    
    let mut app = App::new();

    app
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
    .init_resource::<InspectorManager>()
    .add_plugins((DebugUIPlugin, UpdateMeshPlugin, SetupFieldPlugin, ScreenStatePlugin, SetWindowModPlugin, CameraControlPlugin, PauseLogicPlugin, SeedPlantPlugin, PickerPlugin, SunlightSimulationPlugin, GlobalTicker)) // <--- Logic injected here
    // .add_plugins(EntropyPlugin::<ChaCha8Rng>::with_seed([0; 32]))
    .add_systems(Update, apply_manual_seed)
    .add_systems(Update, inspector_simulation_step.run_if(in_state(SimState::InspectMode)).run_if(on_timer(Duration::from_secs_f32(0.2))))
    // .add_systems(Startup, random_seed)
    .add_systems(Startup, setup_inspector_grid)
    .add_systems(Startup, setup_vidi_charts)
    .add_systems(OnEnter(SimState::InspectMode), enter_inspect_mode)
    .add_systems(OnExit(SimState::InspectMode), exit_inspect_mode)
    .add_systems(Update, handle_inspector_input.run_if(in_state(SimState::InspectMode)))
    .init_state::<PausedState>()
    .init_state::<ScreenState>()
    .init_state::<SimState>();

    if let Some(seed_string) = manual_seed_opt {
        // 1. Create a new SHA-256 hasher
        let mut hasher = Sha256::new();
        
        // 2. Feed the string bytes into the hasher
        hasher.update(seed_string.as_bytes());
        
        // 3. Extract the 32-byte result!
        let result = hasher.finalize();
        
        let mut initial_seed = [0u8; 32];
        initial_seed.copy_from_slice(&result); // Exactly 32 bytes
        
        println!("🌱 Main: Using Alphanumeric Seed -> \"{}\" 🌱", seed_string);
        // println!("Hash output: {:?}", initial_seed); // Uncomment to see the raw bytes
        
        app.insert_resource(WorldSeed { value: initial_seed, just_updated: true })
            .add_plugins(EntropyPlugin::<ChaCha8Rng>::with_seed(initial_seed));
    } else {
        println!("🌱 Main: No manual seed provided, falling back to random_seed system 🌱");
        
        // Add dummy values, and append your original random_seed system to overwrite them
        app.insert_resource(WorldSeed { value: [0; 32], just_updated: false })
            .add_plugins(EntropyPlugin::<ChaCha8Rng>::with_seed([0; 32]))
            .add_systems(Startup, random_seed); 
    }

    app.run();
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

pub fn inspector_simulation_step(
    genome_to_test: Option<Res<InspectedGenome>>,
    mut grid_query: Query<&mut InspectorGrid>,
    mut manager: ResMut<InspectorManager>,
    mut global_rng: Query<&mut ChaCha8Rng, With<GlobalRng>>
) {
    let Some(genome_res) = genome_to_test else { return };
    let Ok(mut grid) = grid_query.single_mut() else { return };
    let Ok(mut rng) = global_rng.single_mut() else { return };

    let mut needs_reset = false;

    if let Some(plant) = &mut manager.active_plant {
        if !plant.alive {
            needs_reset = true;
        } else {
            let mut changed = false;

            // --- 1. AGE CELLS (From age_cells) ---
            for cell in grid.cells.iter_mut() {
                if cell.cell_type == 3 {
                    cell.age += 1;
                    if cell.age > 2 {
                        cell.cell_type = 1; 
                        changed = true;
                    }
                }
            }

            // --- 2. SCAN & QUEUE GROWTH (From grow_plant_system) ---
            let mut pending_growth = Vec::new();
            let parent_id = plant.id;
            let instructions = &plant.genome.instructions;

            // Only grow if the plant hasn't reached its height limit
            if plant.age < plant.genome.max_height as f32 {
                for (idx, cell) in grid.cells.iter().enumerate() {
                    if cell.cell_type == 3 && cell.plant_id == parent_id {
                        if let Some(instruction) = instructions.0.get(cell.cell_id as usize) {
                            let (x, y, z) = InspectorGrid::get_xyz(idx);

                            let mut try_queue = |nx: usize, ny: usize, nz: usize, code: u32| {
                                let target_idx = InspectorGrid::get_index(nx, ny, nz);
                                if target_idx < grid.cells.len() && grid.cells[target_idx].cell_type == 0 {
                                    pending_growth.push((idx, target_idx, code));
                                }
                            };

                            // UP (Y Axis)
                            if instruction.up > 0 && y < INS_Y - 1 { try_queue(x, y + 1, z, instruction.up); }
                            // RIGHT (X Axis Wrap)
                            if instruction.right > 0 { try_queue((x + 1) % INS_X, y, z, instruction.right); }
                            // LEFT (X Axis Wrap)
                            if instruction.left > 0 { 
                                let nx = if x == 0 { INS_X - 1 } else { x - 1 };
                                try_queue(nx, y, z, instruction.left); 
                            }
                            // FORWARD (Z Axis Wrap)
                            if instruction.forward > 0 { try_queue(x, y, (z + 1) % INS_Z, instruction.forward); }
                            // BACK (Z Axis Wrap)
                            if instruction.back > 0 { 
                                let nz = if z == 0 { INS_Z - 1 } else { z - 1 };
                                try_queue(x, y, nz, instruction.back); 
                            }
                        }
                    }
                }
            }

            // --- 3. APPLY GROWTH (Infinite Energy Mode) ---
            for (source_idx, target_idx, new_cell_id) in pending_growth {
                if grid.cells[target_idx].cell_type == 0 { // Ensure still air
                    grid.cells[target_idx].cell_type = 3;
                    grid.cells[target_idx].plant_id = parent_id;
                    grid.cells[target_idx].cell_id = new_cell_id;
                    grid.cells[target_idx].age = 0;

                    grid.cells[source_idx].cell_type = 1;
                    changed = true;
                }
            }

            // --- 4. LIFECYCLE TICK ---
            plant.age += 1.0;
            if plant.age > plant.genome.max_height as f32 {
                plant.alive = false; // Triggers reset next frame
            }

            if changed {
                grid.is_dirty = true;
            }
        }
    } else {
        needs_reset = true;
    }

    // --- RESET GRID IF DEAD ---
    if needs_reset {
        grid.cells.fill(Cell::default()); 
        
        // Dirt floor
        for x in 0..INS_X {
            for z in 0..INS_Z {
                let idx = InspectorGrid::get_index(x, 0, z);
                grid.cells[idx].cell_type = 2; 
            }
        }
        
        manager.spawn_test_plant(genome_res.0.clone(), &mut rng);
        
        // Plant the seed
        let center_idx = InspectorGrid::get_index(INS_X / 2, 1, INS_Z / 2);
        grid.cells[center_idx].cell_type = 3; 
        grid.cells[center_idx].plant_id = 1;
        grid.cells[center_idx].energy = 10.0;
        
        grid.is_dirty = true;
    }
}

pub fn setup_inspector_grid(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        InspectorGrid::default(),
        InspectorWorldTag,
        // Center it perfectly so the camera doesn't have to move
        Transform::from_xyz(0.0, -5.0, 0.0),
        Visibility::Hidden, 
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: false, // Ensure your sunlight hits it
            ..default()
        })),
    ));
}

// Hide Main World, Show Inspector
pub fn enter_inspect_mode(
    // We explicitly tell Bevy: "Find PlantGrids that are definitely NOT InspectorGrids"
    mut main_world: Query<&mut Visibility, (With<PlantGrid>, Without<InspectorGrid>)>,
    // And "Find InspectorGrids that are definitely NOT PlantGrids"
    mut inspect_world: Query<&mut Visibility, (With<InspectorGrid>, Without<PlantGrid>)>,
    mut next_state: ResMut<NextState<PausedState>>,
) {
    if let Ok(mut vis) = main_world.single_mut() { *vis = Visibility::Hidden; next_state.set(PausedState::Paused); }
    if let Ok(mut vis) = inspect_world.single_mut() { *vis = Visibility::Visible; }
}

// Hide Inspector, Show Main World
pub fn exit_inspect_mode(
    mut main_world: Query<&mut Visibility, (With<PlantGrid>, Without<InspectorGrid>)>,
    mut inspect_world: Query<&mut Visibility, (With<InspectorGrid>, Without<PlantGrid>)>,
    mut next_state: ResMut<NextState<PausedState>>
) {
    if let Ok(mut vis) = main_world.single_mut() { *vis = Visibility::Visible; next_state.set(PausedState::Running); }
    if let Ok(mut vis) = inspect_world.single_mut() { *vis = Visibility::Hidden; }
}

// 4. Press Escape to go back to the main simulation
pub fn handle_inspector_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_state: ResMut<NextState<SimState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        info!("Exiting InspectMode...");
        next_state.set(SimState::MainSim);
    }
}

pub fn setup_vidi_charts(mut commands: Commands) {
    let result = dash()
        .add_2d(|p| {
            p.scatter(vec![], None)
                .line(vec![], None)
                .x_label("Game Ticks")
                .y_label("Age")
        })
        .run_local();
        
    // match result {
    //     Ok(local_dashboard) => {
    //         commands.insert_resource(VidiChart {
    //             dash: local_dashboard,
    //             total_age: 0.0,
    //             death_count: 0,
    //         });
    //         println!("✅ Successfully started vidi-charts locally.");
    //     }
    //     Err(e) => {
    //         eprintln!("⚠️ Failed to start vidi-charts locally: {}", e);
    //     }
    // }
}