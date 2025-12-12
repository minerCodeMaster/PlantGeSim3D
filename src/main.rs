
use bevy::{color::palettes::css::GREEN, input::keyboard::Key, prelude::*,};

mod camera; // Tell Rust this file exists
mod setup;
mod states;
mod set_fullscreen;
use camera::CameraControlPlugin; // Import the plugin struct
use states::pause_state::PauseLogicPlugin;
use setup::SetupFieldPlugin;
use states::screen_state::ScreenStatePlugin;
// use rand::Rng;

use crate::{set_fullscreen::SetWindowModPlugin, states::{pause_state::PausedState, screen_state::ScreenState}};

fn main() {
    
    App::new().add_plugins(DefaultPlugins)
    .add_plugins((CameraControlPlugin, PauseLogicPlugin, SetupFieldPlugin, ScreenStatePlugin, SetWindowModPlugin)) // <--- Logic injected here
    // .add_systems(Startup, setup_3d_field)
    // .add_systems(Update, set_fullscreen)
    .init_state::<PausedState>()
    .init_state::<ScreenState>()
    .run();
}

// fn test_random_spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, keyboard_input: Res<ButtonInput<Key>>) {

//     if keyboard_input.just_pressed(Key::Space) {
//         let mut rng = rand::rng();
//         let random_x = rng.random_range(-10.0..10.0);
//         let random_z = rng.random_range(-10.0..10.0);

//         commands.spawn((Mesh3d(meshes.add(Cuboid::new(0.1, 0.1, 0.1))),
//         Transform::from_xyz(random_x, 0.1, random_z),
//         MeshMaterial3d(materials.add(Color::from(GREEN))),
//         ));
//     }
// }