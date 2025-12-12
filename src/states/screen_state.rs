use bevy::{prelude::*};

pub struct ScreenStatePlugin;

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum ScreenState {
    #[default]
    Default,
    Fullscreen,
}

impl Plugin for ScreenStatePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, toggle_fullscreen);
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
