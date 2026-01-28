use bevy::prelude::*;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::window::{CursorGrabMode, PrimaryWindow};

use crate::plant_component::{GRID_X, GRID_Y, GRID_Z, PlantGrid};
use crate::LaunchArgs;

#[derive(Component)]
pub struct Player {
    pub velocity: Vec3,
    pub pitch: f32,
    pub yaw: f32,
}

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum FPMState {
    #[default]
    Disabled,
    Enabled,
}

#[derive(Component)]
pub struct CameraMarker;

pub struct PlayerMovementPlugin;

impl Plugin for PlayerMovementPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (spawn_player, apply_launch_args))
            .add_systems(Update, (
                player_control,
                player_physics,
                // cursor_grab
            ).chain().run_if(in_state(FPMState::Enabled)))
            .init_state::<FPMState>();
    }
}

fn apply_launch_args(
    args: Res<LaunchArgs>,
    mut next_state: ResMut<NextState<FPMState>>,
) {
    if args.debug_mode {
        println!("Applying Debug Mode from Args...");
        next_state.set(FPMState::Enabled);
    }
}

fn spawn_player(mut commands: Commands) {
    let start_pos = Vec3::new(10.0, 15.0, 10.0); // Adjust start pos

    commands.spawn((
        Player { velocity: Vec3::ZERO, pitch: 0.0, yaw: 0.0 },
        Transform::from_translation(start_pos),
        Visibility::default(), // Required in 0.15 for some bundles
    ))
    .with_children(|parent| {
        parent.spawn((
            Camera3d::default(),
            Camera{
                is_active: false,
                ..default()
            },
            CameraMarker,
            Transform::from_xyz(0.0, 1.7, 0.0), // Eyes height
        ));
    });
}

fn player_control(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mut player_q: Query<(&mut Transform, &mut Player)>,
    mut cam_q: Query<&mut Transform, (With<CameraMarker>, Without<Player>)>,
) {
    // Use get_single_mut() to safely handle the Result (Ok/Err)
    if let Ok((mut p_transform, mut player)) = player_q.single_mut() {
        if let Ok(mut c_transform) = cam_q.single_mut() {
            
            // 1. Look
            let delta = mouse_motion.delta;
            if delta != Vec2::ZERO {
                let sensitivity = 0.002;
                player.yaw -= delta.x * sensitivity;
                player.pitch -= delta.y * sensitivity;
                player.pitch = player.pitch.clamp(-1.5, 1.5);

                p_transform.rotation = Quat::from_rotation_y(player.yaw);
                c_transform.rotation = Quat::from_rotation_x(player.pitch);
            }

            // 2. Move
            let mut move_dir = Vec3::ZERO;
            let forward = p_transform.forward();
            let right = p_transform.right();
            
            let flat_fwd = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();
            let flat_right = Vec3::new(right.x, 0.0, right.z).normalize_or_zero();
            let speed = 8.0;

            if keys.pressed(KeyCode::KeyW) { move_dir += flat_fwd; }
            if keys.pressed(KeyCode::KeyS) { move_dir -= flat_fwd; }
            if keys.pressed(KeyCode::KeyD) { move_dir += flat_right; }
            if keys.pressed(KeyCode::KeyA) { move_dir -= flat_right; }

            if move_dir.length_squared() > 0.0 {
                move_dir = move_dir.normalize() * speed;
                player.velocity.x = move_dir.x;
                player.velocity.z = move_dir.z;
            } else {
                player.velocity.x = 0.0;
                player.velocity.z = 0.0;
            }

            // Jump
            if keys.just_pressed(KeyCode::Space) && player.velocity.y.abs() < 0.01 {
                player.velocity.y = 6.0;
            }
        }
    }
}

fn player_physics(
    time: Res<Time>,
    mut query: Query<(&mut Transform, &mut Player)>,
    grid_query: Query<&PlantGrid>, 
) {
    // Safely unwrap both queries
    if let Ok((mut transform, mut player)) = query.single_mut() {
        if let Ok(grid) = grid_query.single() {
            
            let dt = time.delta_secs();
            
            // Gravity
            player.velocity.y -= 18.0 * dt;

            let mut next_pos = transform.translation + player.velocity * dt;

            // 1. Check Floor (Y)
            if check_collision(next_pos, grid) {
                if player.velocity.y < 0.0 {
                    let cell_y = (next_pos.y / 1.0).floor();
                    next_pos.y = (cell_y + 1.0) * 1.0;
                    player.velocity.y = 0.0;
                } else {
                    next_pos.y = transform.translation.y;
                    player.velocity.y = 0.0;
                }
            }

            // 2. Check Walls (X)
            let test_pos_x = Vec3::new(next_pos.x, next_pos.y + 0.5, transform.translation.z);
            if check_collision(test_pos_x, grid) {
                next_pos.x = transform.translation.x;
            }

            // 3. Check Walls (Z)
            let test_pos_z = Vec3::new(next_pos.x, next_pos.y + 0.5, next_pos.z);
            if check_collision(test_pos_z, grid) {
                next_pos.z = transform.translation.z;
            }

            transform.translation = next_pos;
        }
    }
}

// fn cursor_grab(
//     keys: Res<ButtonInput<KeyCode>>,
//     mut window_q: Query<&mut Window, With<PrimaryWindow>>,
// ) {
//     // Use get_single_mut to avoid panic if window is missing (rare but possible)
//     if let Ok(mut window) = window_q.single_mut() {
//         if keys.just_pressed(KeyCode::ButtonLeft) {
//             window.cursor_options.grab_mode = CursorGrabMode::Locked;
//             window.cursor_options.visible = false;
//         }
//         if keys.just_pressed(KeyCode::Escape) {
//             window.cursor_options.grab_mode = CursorGrabMode::None;
//             window.cursor_options.visible = true;
//         }
//     }
// }

fn check_collision(pos: Vec3, grid: &PlantGrid) -> bool {
    let x = (pos.x / 1.0).floor() as i32;
    let y = (pos.y / 1.0).floor() as i32;
    let z = (pos.z / 1.0).floor() as i32;

    if x < 0 || x >= GRID_X.try_into().unwrap() || y < 0 || y >= GRID_Y.try_into().unwrap() || z < 0 || z >= GRID_Z.try_into().unwrap() {
        return false;
    }

    // Using the index logic from your snippet
    let idx = (y * GRID_X as i32 * GRID_Z as i32 + z * GRID_X as i32 + x) as usize; 

    if idx < grid.cells.len() {
        return grid.cells[idx].cell_type == 2;
    }
    false
}
