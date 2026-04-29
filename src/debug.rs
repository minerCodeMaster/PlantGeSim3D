use std::sync::atomic::{AtomicBool, Ordering};

use bevy::diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin};
use bevy::{prelude::*};
use color_print::cprintln;

use crate::global_tickrate::{Ticker};
use crate::{LaunchArgs, SimState, WorldSeed};

pub struct DebugUIPlugin;

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum DebugState {
    #[default]
    Disabled,
    Enabled,
}

#[derive(Resource)]
pub struct FpsExtremes {
    pub min: f32,
    pub max: f32,
    timer: Timer
}

impl Default for FpsExtremes {
    fn default() -> Self {
        Self {
            min: 0.0,
            max: 0.0,
            // Set it to repeat every 2 seconds
            timer: Timer::from_seconds(2.0, TimerMode::Repeating),
        }
    }
}

impl Plugin for DebugUIPlugin {
    fn build(&self, app: &mut App) {
        app
        .init_state::<DebugState>()
        .init_resource::<FpsExtremes>()
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_systems(Startup, (spawn_fps_text, apply_launch_args))
        .add_systems(OnEnter(DebugState::Enabled), show_debug_ui)
        .add_systems(OnExit(DebugState::Enabled), hide_debug_ui)
        .add_systems(Update, (detect_fps_extremes, update_fps_text, update_seed_text, update_states_text, update_tick_text).run_if(in_state(DebugState::Enabled)))
        .add_systems(Update, toggle_overlay_system);
    }
}

pub static IS_DEBUG_MODE: AtomicBool = AtomicBool::new(false);

fn apply_launch_args(
    args: Res<LaunchArgs>,
    mut next_state: ResMut<NextState<DebugState>>,
) {
    if args.debug_mode {
        println!("Applying Debug Mode from Args...");
        next_state.set(DebugState::Enabled);
    }
}

// Marker for our custom text
#[derive(Component)]
struct FpsText;

#[derive(Component)]
struct SeedText;

#[derive(Component)]
struct StatesText;

#[derive(Component)]
struct TickText;

fn spawn_fps_text(mut commands: Commands) {
    commands.spawn((
        Text::new("FPS: 0\nMin: 0\nMax: 0"),
        TextFont {
            font_size: 12.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 1.0, 1.0)),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(10.0), // Your custom position here
            top: Val::Px(60.0),
            ..default()
        },
        // Ensure it sits on top of everything
        FpsText,
        Visibility::Hidden
    ));
    commands.spawn(
        (
            Text::new("Seed: 0"),
            TextFont {
                font_size: 16.0,
                ..default()
            },
            TextColor(Color::srgb(1.0, 1.0, 1.0)),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(10.0), // Your custom position here
                bottom: Val::Px(10.0),
                ..default()
            },
            // Ensure it sits on top of everything
            SeedText,
            Visibility::Hidden
        )
    );
    commands.spawn(
        (
            Text::new("States: 0"),
            TextFont {
                font_size: 16.0,
                ..default()
            },
            TextColor(Color::srgb(1.0, 1.0, 1.0)),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(10.0), // Your custom position here
                top: Val::Px(200.0),
                ..default()
            },
            // Ensure it sits on top of everything
            StatesText,
            Visibility::Hidden
        )
    );
    commands.spawn(
        (
            Text::new("Tick: 0"),
            TextFont {
                font_size: 16.0,
                ..default()
            },
            TextColor(Color::srgb(1.0, 1.0, 1.0)),
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(10.0), // Your custom position here
                bottom: Val::Px(40.0),
                ..default()
            },
            // Ensure it sits on top of everything
            TickText,
            Visibility::Hidden
        )
    );
}

fn detect_fps_extremes(
    time: Res<Time>, // Add Time to tick the timer
    diagnostics: Res<DiagnosticsStore>, 
    mut fps_extremes: ResMut<FpsExtremes>
) {
    // 1. Tick the timer
    fps_extremes.timer.tick(time.delta());
    let should_reset = fps_extremes.timer.just_finished();

    if let Some(fps) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS) {
        if let Some(value) = fps.smoothed() {
            let val = value as f32;

            if should_reset {
                // 2. Start a new window: Set min/max to CURRENT value
                fps_extremes.min = val;
                fps_extremes.max = val;
            } else {
                // 3. Normal frame: Expand the range if we find new extremes
                if val < fps_extremes.min {
                    fps_extremes.min = val;
                }
                if val > fps_extremes.max {
                    fps_extremes.max = val;
                }
            }
        }
    }
}

fn update_fps_text(
    diagnostics: Res<DiagnosticsStore>,
    mut query: Query<&mut Text, With<FpsText>>,
    fps_extremes: Res<FpsExtremes>,
) {
    for mut text in &mut query {
        if let Some(fps) = diagnostics.get(&FrameTimeDiagnosticsPlugin::FPS) {
            if let Some(value) = fps.smoothed() {
                text.0 = format!("FPS: {value:.0}\nLow: {0:.0}\nHigh: {1:.0}", fps_extremes.min, fps_extremes.max);
            }
        }
    }
}

fn update_seed_text(
    seed: Res<WorldSeed>,
    mut query: Query<&mut Text, With<SeedText>>,
) {
    if seed.is_changed() {
        for mut text in &mut query {
            text.0 = format!("Seed: {:?}", seed.value);
        }
    }
}

fn toggle_overlay_system(
    input: Res<ButtonInput<KeyCode>>,
    state: Res<State<DebugState>>,
    mut next_state: ResMut<NextState<DebugState>>,
) {
    if input.just_pressed(KeyCode::F3) {
        let new_state = match state.get() {
            DebugState::Enabled => DebugState::Disabled,
            DebugState::Disabled => DebugState::Enabled,
        };

        next_state.set(new_state.clone());
    }
}

fn update_states_text(
    sim_state: Res<State<SimState>>,
    paused_state: Res<State<DebugState>>,
    mut query: Query<&mut Text, With<StatesText>>,
) {
    for mut text in &mut query {
        text.0 = format!("Sim state: {sim_state:?}\nPaused state: {paused_state:?}");
    }
}

fn update_tick_text(
    tick: Res<Ticker>,
    mut query: Query<&mut Text, With<TickText>>,
) {
    for mut text in &mut query {
        text.0 = format!("Tick: {}", tick.step);
    }
}

fn show_debug_ui(mut query: Query<&mut Visibility, Or<(With<FpsText>, With<SeedText>, With<StatesText>, With<TickText>)>>) {
    for mut vis in &mut query {
        *vis = Visibility::Visible;
    }
    IS_DEBUG_MODE.store(true, Ordering::Relaxed);
}

fn hide_debug_ui(mut query: Query<&mut Visibility, Or<(With<FpsText>, With<SeedText>, With<StatesText>, With<TickText>)>>) {
    for mut vis in &mut query {
        *vis = Visibility::Hidden;
    }
    IS_DEBUG_MODE.store(false, Ordering::Relaxed);
}

pub fn log(text: &str) {
    if IS_DEBUG_MODE.load(Ordering::Relaxed) {
        cprintln!("<red>[DEBUG]:</red> {}", text);
    }
}