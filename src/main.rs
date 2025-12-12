use bevy::prelude::*;

mod camera; // Tell Rust this file exists
mod setup;
mod states;
mod set_fullscreen;
mod plant_component;
mod seed_plant;
mod update_mesh;
use camera::CameraControlPlugin;
// Import the plugin struct
use states::pause_state::PauseLogicPlugin;
use setup::SetupFieldPlugin;
use states::screen_state::ScreenStatePlugin;
// use rand::Rng;

use crate::{plant_component::{GRID_X, GRID_Y, GRID_Z, PlantGrid}, seed_plant::SeedPlantPlugin, set_fullscreen::SetWindowModPlugin, states::{pause_state::PausedState, screen_state::ScreenState}};

fn main() {
    App::new().add_plugins(DefaultPlugins)
    .add_plugins((CameraControlPlugin, PauseLogicPlugin, SetupFieldPlugin, ScreenStatePlugin, SetWindowModPlugin, SeedPlantPlugin, update_mesh::UpdateMeshPlugin)) // <--- Logic injected here
    .add_systems(Startup, setup_ui)
    .add_systems(Update, (simulate_sunlight, debug_picker).chain())
    .init_state::<PausedState>()
    .init_state::<ScreenState>()
    .run();
}

fn simulate_sunlight(mut query: Query<&mut PlantGrid>) {
    for mut grid in query.iter_mut() {
        // Iterate over every vertical column (X, Z)
        for x in 0..GRID_X {
            for z in 0..GRID_Z {
                let mut sunlight_intensity = 1.0;

                // Top-down propagation (Y-axis)
                for y in (0..GRID_Y).rev() {
                    let idx = PlantGrid::get_index(x, y, z);
                    let cell = &mut grid.cells[idx];

                    // Logic: Air lets light pass, Leaves absorb it
                    if cell.cell_type == 0 { 
                        // Air: light passes through
                        continue; 
                    } else if cell.cell_type == 2 { // Example: 2 is Leaf
                        cell.energy += sunlight_intensity;
                        sunlight_intensity *= 0.5; // Occlusion
                    }
                }
            }
        }
    }
}

#[derive(Component)]
struct CellInfoText;

fn setup_ui(mut commands: Commands) {
    commands.spawn((
        Text::new("Hover over a cell..."), // Bevy 0.15 Text constructor
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            left: Val::Px(10.0),
            ..default()
        },
        CellInfoText,
    ));
}

fn debug_picker(
    camera_query: Query<(&Camera, &GlobalTransform)>,
    window_query: Query<&Window>,
    grid_query: Query<(&PlantGrid, &Transform)>, // Get Transform to handle entity rotation/pos
    mut text_query: Query<&mut Text, With<CellInfoText>>,
    mut gizmos: Gizmos, // <--- NEW
) {
    let Ok((camera, camera_transform)) = camera_query.single() else { return; };
    let Ok(window) = window_query.single() else { return; };
    let Ok((grid, grid_transform)) = grid_query.single() else { return; }; // Get transform
    let Ok(mut text) = text_query.single_mut() else { return; };

    let Some(cursor_position) = window.cursor_position() else { return; };
    let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_position) else { return; };

    // Transform the ray into the Grid's Local Space
    // This fixes issues if you moved/rotated the PlantGrid entity!
    let local_origin = grid_transform.compute_affine().inverse().transform_point3(ray.origin);
    let local_direction = grid_transform.compute_affine().inverse().transform_vector3(*ray.direction);

    let offset_x = GRID_X as f32 / 2.0;
    let offset_y = GRID_Y as f32 / 2.0;
    let offset_z = GRID_Z as f32 / 2.0;

    let mut hit_found = false;

    // Ray March
    for step in 0..1000 {
        let t = step as f32 * 0.1;
        let point = local_origin + local_direction * t;

        let gx = (point.x + offset_x).floor() as i32;
        let gy = (point.y + offset_y).floor() as i32;
        let gz = (point.z + offset_z).floor() as i32;

        if gx >= 0 && gx < GRID_X as i32 &&
            gy >= 0 && gy < GRID_Y as i32 &&
            gz >= 0 && gz < GRID_Z as i32 
        {
            let idx = PlantGrid::get_index(gx as usize, gy as usize, gz as usize);
            let cell = &grid.cells[idx];

            if cell.cell_type != 0 {
                // FOUND HIT!

                // 1. Update Text
                text.0 = format!(
                    "Loc: [{}, {}, {}]\nType: {}\nWater: {:.2}", 
                    gx, gy, gz, cell.cell_type, cell.water
                );

                // 2. DRAW DEBUG GIZMO (The Red Box)
                // Convert Grid Index back to World Position for drawing
                let world_pos = grid_transform.transform_point(Vec3::new(
                    gx as f32 - offset_x + 0.5, // +0.5 to center the box in the voxel
                    gy as f32 - offset_y + 0.5,
                    gz as f32 - offset_z + 0.5,
                ));
                
                gizmos.cuboid(
                    Transform::from_translation(world_pos).with_scale(Vec3::ONE * 1.05), // slightly larger
                    Color::srgb(1.0, 0.0, 0.0), // RED
                );

                hit_found = true;
                break;
            }
        }
    }

    if !hit_found {
        text.0 = "Hover over a cell...".to_string();
    }
}