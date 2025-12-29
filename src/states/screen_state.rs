use bevy::{prelude::*};

use crate::LaunchArgs;

pub struct ScreenStatePlugin;

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum ScreenState {
    #[default]
    Default,
    Fullscreen,
}

impl Plugin for ScreenStatePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, toggle_fullscreen).add_systems(Startup, apply_launch_args);
    }
}

fn apply_launch_args(
    args: Res<LaunchArgs>,
    mut next_state: ResMut<NextState<ScreenState>>,
) {
    if args.fullscreen {
        println!("Applying Debug Mode from Args...");
        next_state.set(ScreenState::Fullscreen);
    }
}

fn toggle_fullscreen(
    state: Res<State<ScreenState>>,
    mut next_state: ResMut<NextState<ScreenState>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    if keyboard_input.just_pressed(KeyCode::KeyF) {
        match state.get() {
        ScreenState::Default => next_state.set(ScreenState::Fullscreen),
        ScreenState::Fullscreen => next_state.set(ScreenState::Default),
    }
    }
}
