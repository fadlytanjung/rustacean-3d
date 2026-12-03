//! Saves the ownership scene's storyboard frames as PNG files for review (docs/12 §7, AC-001-10):
//! `cargo run -p scenes --example storyboard -- <out-dir>`. Opens a window for a few seconds.
//! The clock is fixed at 60 frames a second, so each file shows the same moment on every run.

use std::path::PathBuf;
use std::time::Duration;

use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::time::TimeUpdateStrategy;
use scenes::OwnershipMovePlugin;
use scenes::ownership::MoveState;

const FPS: f32 = 60.0;
/// Frames before the poster: shaders compile on first use.
const WARM_UP: u32 = 120;
/// Frames after the last screenshot, so it is written before the app exits.
const WIND_DOWN: u32 = 30;
/// File name and seconds after Play; the poster is taken just before Play.
const BEATS: [(&str, f32); 5] = [
    ("2-crouch", 0.75),
    ("3-flight", 1.15),
    ("4-landing", 1.6),
    ("5-take", 2.2),
    ("6-end", 3.4),
];

#[derive(Resource)]
struct Storyboard {
    out: PathBuf,
    frame: u32,
    next_beat: usize,
}

fn main() -> AppExit {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "storyboard".into()),
    );
    if let Err(error) = std::fs::create_dir_all(&out) {
        eprintln!("cannot create {}: {error}", out.display());
        return AppExit::error();
    }
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "storyboard: let s2 = s1;".into(),
                    resolution: (1280, 720).into(),
                    ..default()
                }),
                ..default()
            }),
            OwnershipMovePlugin,
        ))
        .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
            1.0 / FPS,
        )))
        .insert_resource(Storyboard {
            out,
            frame: 0,
            next_beat: 0,
        })
        .add_systems(Last, capture)
        .run()
}

fn capture(
    mut commands: Commands,
    mut board: ResMut<Storyboard>,
    mut state: ResMut<MoveState>,
    mut exit: MessageWriter<AppExit>,
) {
    board.frame += 1;
    let shot = |commands: &mut Commands, out: &PathBuf, name: &str| {
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(out.join(format!("{name}.png"))));
    };
    if board.frame == WARM_UP {
        shot(&mut commands, &board.out, "1-poster");
        state.toggle();
        return;
    }
    if board.frame < WARM_UP {
        return;
    }
    let since_play = (board.frame - WARM_UP) as f32 / FPS;
    if let Some((name, at)) = BEATS.get(board.next_beat) {
        if since_play >= *at {
            shot(&mut commands, &board.out, name);
            board.next_beat += 1;
        }
    } else if since_play >= BEATS[BEATS.len() - 1].1 + WIND_DOWN as f32 / FPS {
        exit.write(AppExit::Success);
    }
}
