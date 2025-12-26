use bevy::{input::keyboard::Key, prelude::*};

pub struct PauseLogicPlugin;

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum PausedState {
    #[default]
    Running,
    Paused,
}

#[derive(Component)]
struct PauseIndicator;

impl Plugin for PauseLogicPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, pause_game)
        .add_systems(Startup, setup_pause_ui)
        .add_systems(OnEnter(PausedState::Paused), show_indicator)
        .add_systems(OnExit(PausedState::Paused), hide_indicator);
    }
}

fn setup_pause_ui(mut commands: Commands) {
    // Spawn the "PAUSED" text, but start it as Hidden
    commands.spawn((
        Text::new("PAUSED"), // Bevy 0.15
        TextFont {
            font_size: 40.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.0, 0.0)), // Red
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),   // Top Right corner
            right: Val::Px(10.0), 
            ..default()
        },
        PauseIndicator, // Tag component
        Visibility::Hidden, // Start hidden
    ));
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

fn show_indicator(mut query: Query<&mut Visibility, With<PauseIndicator>>) {
    if let Ok(mut vis) = query.single_mut() {
        *vis = Visibility::Visible;
    }
}

fn hide_indicator(mut query: Query<&mut Visibility, With<PauseIndicator>>) {
    if let Ok(mut vis) = query.single_mut() {
        *vis = Visibility::Hidden;
    }
}