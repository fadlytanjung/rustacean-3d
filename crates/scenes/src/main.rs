//! Opens the spike scene in a native window: `cargo run -p scenes`.

use bevy::prelude::*;
use scenes::CubeScenePlugin;

fn main() -> AppExit {
    App::new()
        .add_plugins((DefaultPlugins, CubeScenePlugin))
        .run()
}
