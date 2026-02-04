use std::time::Duration;
use bevy::prelude::*;
use crate::states::pause_state::PausedState;

pub struct GlobalTicker;

impl Plugin for GlobalTicker {
    fn build(&self, app: &mut App) {
        app
            .add_systems(OnEnter(PausedState::Paused), stop_tick)
            .add_systems(OnExit(PausedState::Paused), start_tick)
            .add_systems(Update, (
                adjust_tickrate,
                global_timer_tick // 1. Centralized ticking system
            )) 
            .init_resource::<Ticker>();
    }
}

// 2. Make struct and inner Timer public so other files can see it
#[derive(Resource)]
pub struct Ticker(pub Timer); 

impl Default for Ticker {
    fn default() -> Self {
        Self(Timer::from_seconds(0.2, TimerMode::Repeating))
    }
}

// 3. Advances the timer every frame
fn global_timer_tick(time: Res<Time>, mut ticker: ResMut<Ticker>) {
    ticker.0.tick(time.delta());
}

fn stop_tick(mut ticker: ResMut<Ticker>) {
    ticker.0.pause();
}

fn start_tick(mut ticker: ResMut<Ticker>) {
    ticker.0.unpause();
}

fn adjust_tickrate(
    keys: Res<ButtonInput<KeyCode>>,
    mut ticker: ResMut<Ticker>,
) {
    let mut changed = false;
    let current_duration = ticker.0.duration().as_secs_f32();
    
    if keys.just_pressed(KeyCode::ArrowUp) {
        let new_duration = (current_duration - 0.1).max(0.05);
        ticker.0.set_duration(Duration::from_secs_f32(new_duration));
        println!("Tickrate increased: Every {:.2}s", new_duration);
        changed = true;
    }

    if keys.just_pressed(KeyCode::ArrowDown) {
        let new_duration = current_duration + 0.1;
        ticker.0.set_duration(Duration::from_secs_f32(new_duration));
        println!("Tickrate decreased: Every {:.2}s", new_duration);
        changed = true;
    }

    if changed {
        ticker.0.reset();
    }
}