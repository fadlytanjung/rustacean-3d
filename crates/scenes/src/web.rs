//! Browser entry point: runs the ownership scene in the page's `<canvas id="scene">`, and lets the
//! page's Play button drive it through `play()`.

use std::sync::atomic::{AtomicBool, Ordering};

use bevy::prelude::*;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::OwnershipMovePlugin;
use crate::ownership::MoveState;

/// Set by `play()` from JavaScript, read once per frame by `apply_play_request`.
static PLAY_REQUESTED: AtomicBool = AtomicBool::new(false);

/// Called by the wasm-bindgen glue as soon as the module is loaded.
#[wasm_bindgen(start)]
pub fn start() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    canvas: Some("#scene".into()),
                    fit_canvas_to_parent: true,
                    ..default()
                }),
                ..default()
            }),
            OwnershipMovePlugin,
        ))
        .add_systems(Update, apply_play_request)
        .run();
}

/// The page's Play button: plays the move, or resets it once done (same as Space).
#[wasm_bindgen]
pub fn play() {
    PLAY_REQUESTED.store(true, Ordering::Relaxed);
}

fn apply_play_request(mut state: ResMut<MoveState>) {
    if PLAY_REQUESTED.swap(false, Ordering::Relaxed) {
        state.toggle();
    }
}
