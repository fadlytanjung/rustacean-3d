//! Browser entry point: runs the ownership scene in the page's `<canvas id="scene">`.

use bevy::prelude::*;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::OwnershipMovePlugin;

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
        .run();
}
