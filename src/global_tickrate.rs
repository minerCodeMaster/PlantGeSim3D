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
pub struct Ticker {
    pub timer: Timer,
    pub step: u64,
}

impl Default for Ticker {
    fn default() -> Self {
        Self {
            // We set it to 0.1s (twice as fast as your original 0.2s)
            // so that each system still effectively updates every ~0.2s.
            timer: Timer::from_seconds(0.1, TimerMode::Repeating),
            step: 0,
        }
    }
}

// 3. Advances the timer every frame
fn global_timer_tick(mut ticker: ResMut<Ticker>) {    
    if ticker.timer.just_finished() {
        ticker.step += 1;
    }
}

fn stop_tick(mut ticker: ResMut<Ticker>) {
    ticker.timer.pause();
}

fn start_tick(mut ticker: ResMut<Ticker>) {
    ticker.timer.unpause();
}

fn adjust_tickrate(
    keys: Res<ButtonInput<KeyCode>>,
    mut ticker: ResMut<Ticker>,
) {
    let mut changed = false;
    let current_duration = ticker.timer.duration().as_secs_f32();
    
    if keys.just_pressed(KeyCode::ArrowUp) {
        let new_duration = (current_duration - 0.1).max(0.05);
        ticker.timer.set_duration(Duration::from_secs_f32(new_duration));
        println!("Tickrate increased: Every {:.2}s", new_duration);
        changed = true;
    }

    if keys.just_pressed(KeyCode::ArrowDown) {
        let new_duration = current_duration + 0.1;
        ticker.timer.set_duration(Duration::from_secs_f32(new_duration));
        println!("Tickrate decreased: Every {:.2}s", new_duration);
        changed = true;
    }

    if changed {
        ticker.timer.reset();
    }
}