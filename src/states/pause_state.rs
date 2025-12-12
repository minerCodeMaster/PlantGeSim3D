use bevy::{input::keyboard::Key, prelude::*};

pub struct PauseLogicPlugin;

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum PausedState {
    #[default]
    Running,
    Paused,
}

impl Plugin for PauseLogicPlugin {
    fn build(&self, app: &mut App) {
        // * Camera controls are disabled when the game is paused
        app.add_systems(Update, pause_game);
    }
}

fn pause_game(
    state: Res<State<PausedState>>,
    mut next_state: ResMut<NextState<PausedState>>,
    keyboard_input: Res<ButtonInput<Key>>,
) {
    if keyboard_input.just_pressed(Key::Escape) {
        match state.get() {
        PausedState::Paused => next_state.set(PausedState::Running),
        PausedState::Running => next_state.set(PausedState::Paused),
    }
    }
}
