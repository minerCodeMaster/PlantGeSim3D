use bevy::{prelude::*, window::WindowMode};

use crate::states::screen_state::ScreenState;

pub struct SetWindowModPlugin;

impl Plugin for SetWindowModPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, set_window_mode);
    }
}

fn set_window_mode(state: Res<State<ScreenState>>, mut window: Single<&mut Window>) {
    match state.get() {
        ScreenState::Default => window.mode = WindowMode::Windowed,
        ScreenState::Fullscreen => window.mode = WindowMode::Fullscreen(MonitorSelection::Current, VideoModeSelection::Current),
    }
}