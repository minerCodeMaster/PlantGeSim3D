use bevy::prelude::*;
use crate::{InspectedGenome, SimState, plant_component::{GRID_X, GRID_Y, GRID_Z, PlantGrid, PlantManager}};

pub struct PickerPlugin;

impl Plugin for PickerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (debug_picker, handle_isolate_click).run_if(in_state(SimState::MainSim))).add_systems(Startup, setup_ui).init_resource::<PickerState>();
    }
}

#[derive(Resource, Default, Debug)]
pub struct PickerState {
    pub hovered_coordinate: Option<IVec3>,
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
    grid_query: Query<(&PlantGrid, &Transform)>,
    mut text_query: Query<&mut Text, With<CellInfoText>>,
    mut gizmos: Gizmos,
    mut picker_state: ResMut<PickerState>,
    manager: Res<PlantManager>,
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

    picker_state.hovered_coordinate = None; 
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
            if let Some(plant) = manager.get_plant(cell.plant_id) {
                if cell.cell_type != 0 {
                // FOUND HIT!
                picker_state.hovered_coordinate = Some(IVec3::new(gx, gy, gz));
                // 1. Update Text
                text.0 = format!(
                    "Loc: [{}, {}, {}]\nType: {}\nWater: {:.2}\nEnergy: {:.2}\nAge: {}\nPlant info:\n    ID: {}\n    Color: {}, {}, {}\n    Age: {}/{}\n    Total energy: {}\n    Cell genome id: {}", 
                    gx, gy, gz, cell.cell_type, cell.water, cell.energy, cell.age, plant.id, (plant.genome.color_trait[0] * 255.0).round(), (plant.genome.color_trait[1] * 255.0).round(), (plant.genome.color_trait[2] * 255.0).round(), plant.age, plant.genome.max_height, plant.total_energy, cell.cell_id
                );

                // 2. DRAW DEBUG GIZMO (The Red Box)
                // Convert Grid Index back to World Position for drawing
                let world_pos = grid_transform.transform_point(Vec3::new(
                    gx as f32 - offset_x + 0.5, // +0.5 to center the box in the voxel
                    gy as f32 - offset_y + 0.5,
                    gz as f32 - offset_z + 0.5,
                ));
                
                gizmos.cube(
                    Transform::from_translation(world_pos).with_scale(Vec3::ONE * 1.05), // slightly larger
                    Color::srgb(1.0, 0.0, 0.0), // RED
                );

                hit_found = true;
                break;
            }
            }else{
                if cell.cell_type != 0 {
                // FOUND HIT!
                picker_state.hovered_coordinate = Some(IVec3::new(gx, gy, gz));
                // 1. Update Text
                text.0 = format!(
                    "Loc: [{}, {}, {}]\nType: {}\nWater: {:.2}\nEnergy: {:.2}\nAge: {}", 
                    gx, gy, gz, cell.cell_type, cell.water, cell.energy, cell.age
                );

                // 2. DRAW DEBUG GIZMO (The Red Box)
                // Convert Grid Index back to World Position for drawing
                let world_pos = grid_transform.transform_point(Vec3::new(
                    gx as f32 - offset_x + 0.5, // +0.5 to center the box in the voxel
                    gy as f32 - offset_y + 0.5,
                    gz as f32 - offset_z + 0.5,
                ));
                
                gizmos.cube(
                    Transform::from_translation(world_pos).with_scale(Vec3::ONE * 1.05), // slightly larger
                    Color::srgb(1.0, 0.0, 0.0), // RED
                );

                hit_found = true;
                break;
            }
            }

        }
    }

    if !hit_found {
        text.0 = "Hover over a cell...".to_string();
    }
}

use bevy::input::ButtonInput;

pub fn handle_isolate_click(
    mouse_input: Res<ButtonInput<MouseButton>>,
    picker_state: Res<PickerState>,
    grid_query: Query<&PlantGrid>,
    manager: Res<PlantManager>,
    mut next_state: ResMut<NextState<SimState>>,
    state: Res<State<SimState>>,
    mut commands: Commands,
) {
    // Only run in the main simulation
    if *state.get() != SimState::MainSim { return; }

    // Check for click
    if mouse_input.just_pressed(MouseButton::Right) {
        if let Some(coord) = picker_state.hovered_coordinate {
            info!("Hovered at: [{}, {}, {}]", coord.x, coord.y, coord.z);
            let Ok(grid) = grid_query.single() else { return };
            
            // Get the exact cell the picker is hovering over
            let idx = PlantGrid::get_index(coord.x as usize, coord.y as usize, coord.z as usize);
            let cell = &grid.cells[idx];

            // If it belongs to a plant, isolate it
            if cell.cell_type == 1 || cell.cell_type == 3 {
                if let Some(plant) = manager.get_plant(cell.plant_id) {
                    info!("Isolating plant: {}", plant.id);
                    commands.insert_resource(InspectedGenome(plant.genome.clone()));
                    next_state.set(SimState::InspectMode);
                }
            }
        }
    }
}