//! Opens the ownership move scene in a native window: `cargo run -p scenes`. Space plays the move.

use bevy::prelude::*;
use scenes::OwnershipMovePlugin;

fn main() -> AppExit {
    App::new()
        .add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "let s2 = s1;   (Space: play / reset)".into(),
                    ..default()
                }),
                ..default()
            }),
            OwnershipMovePlugin,
        ))
        .run()
}
