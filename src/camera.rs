use bevy::input::keyboard::{Key};
use bevy::prelude::*;
use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};

use crate::states::pause_state::PausedState;

pub struct CameraControlPlugin;

impl Plugin for CameraControlPlugin {
    fn build(&self, app: &mut App) {
        // * Camera controls are disabled when the game is paused
        app.add_systems(Update, camera_controller.run_if(in_state(PausedState::Running)));
    }
}

fn camera_controller(
    mouse_input: Res<ButtonInput<MouseButton>>,
    mouse_movement: Res<AccumulatedMouseMotion>,
    scroll_movement: Res<AccumulatedMouseScroll>,
    mut camera: Single<&mut Transform, With<Camera3d>>,
    keyboard_input: Res<ButtonInput<Key>>,
) {

    // * Vertical rotation

    if keyboard_input.pressed(Key::Shift) {
        let delta = mouse_movement.delta;
        let center_point = Vec3::ZERO; // Ensure this matches your center
        let orbit_speed = 0.005; // Adjust sensitivity here

        if delta.y != 0.0 {
            let offset = camera.translation - center_point;
            

            // 1. Get the Rotation Axis
            // We must use the camera's *current* Right vector.
            // If we used Vec3::X, the orbit would tilt weirdly when viewed from the side.
            let right_axis = *camera.right(); 

            // 2. Create the Rotation
            // Negative delta usually feels more natural (drag the world down = camera goes up)
            let rotation = Quat::from_axis_angle(right_axis, -delta.y * orbit_speed);

            // 3. Calculate New Position
            let new_offset = rotation * offset;

            if new_offset.normalize().dot(Vec3::Y).abs() < 0.99 {
                camera.translation = center_point + new_offset;
                camera.look_at(center_point, Vec3::Y);
            }
        }
    }

    // * Horizontal rotation

    if mouse_input.pressed(MouseButton::Right) {
        let delta = mouse_movement.delta;
        let center_point = Vec3::ZERO; // Ensure this matches your center
        let orbit_speed = 0.005; // Adjust sensitivity here

        if delta.x != 0.0 {
            let offset = camera.translation - center_point;
            
            // 2. Create the Rotation
            // Negative delta usually feels more natural (drag the world down = camera goes up)
            let rotation = Quat::from_rotation_y(-delta.x * orbit_speed);

            // 3. Calculate New Position
            let new_offset = rotation * offset;

            if new_offset.normalize().dot(Vec3::Y).abs() < 0.99 {
                camera.translation = center_point + new_offset;
                camera.look_at(center_point, Vec3::Y);
            }
        }
    }



    let scroll_y = scroll_movement.delta.y;
    let scroll_x = scroll_movement.delta.x;
    let center_point = Vec3::ZERO;
    let min_dist = 1.0;
    let max_dist = 50.0;
    let zoom_speed = 1.0;
    let scroll_amount_y = if scroll_y > 0.0 { 1.0 } else { -1.0 };
    let rotate_speed = 0.05; 

    // * Zoom

    if scroll_y != 0.0 {
        let offset = camera.translation - center_point;
        
        // 4. Calculate new distance
        // We subtract scroll because "scrolling up" usually means "zoom in" (get closer)
        let current_dist = offset.length();
        let new_dist = (current_dist - scroll_amount_y * zoom_speed).clamp(min_dist, max_dist);

        // 5. Update Translation
        // Keep the same direction, just change the length
        if current_dist > 0.0 {
             camera.translation = center_point + (offset.normalize() * new_dist);
        }
    }

    // * Horizontal rotation on touchpad

    if scroll_x != 0.0 {
        // 1. Get current offset from center
        let offset = camera.translation - center_point;

        // 2. Create a rotation Quaternion around the Y axis (Up)
        // We use negative scroll_amount_x to make the direction feel natural (drag vs spin)
        let rotation = Quat::from_rotation_y(-scroll_x * rotate_speed);

        // 3. Rotate the offset vector
        let new_offset = rotation * offset;

        // 4. Update Position
        camera.translation = center_point + new_offset;

        // 5. IMPORTANT: Make the camera look back at the center
        // If you don't do this, the camera will orbit but keep looking in the old direction!
        camera.look_at(center_point, Vec3::Y);
    }
}