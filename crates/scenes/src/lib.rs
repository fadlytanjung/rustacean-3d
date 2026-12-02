//! Bevy scenes for the lessons (docs/05 §10). Spec 001 spike: one cube, the "crate" a Rust value
//! is drawn as.

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;

/// Adds the spike scene to a Bevy app.
pub struct CubeScenePlugin;

impl Plugin for CubeScenePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_cube_scene);
    }
}

/// Marks the cube that stands for a Rust value (docs/05 §10: "a crate held by a robot arm").
#[derive(Component)]
pub struct ValueCrate;

/// Spawns one cube, a light, and a camera looking at the cube.
fn spawn_cube_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        ValueCrate,
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.80, 0.45, 0.20))),
        Transform::default(),
    ));
    commands.spawn((
        PointLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
    ));
    commands.spawn((
        Camera3d::default(),
        // The default (TonyMcMapface) needs lookup tables that add size to the WASM; this one
        // does not (NFR-001 size budget).
        Tonemapping::AcesFitted,
        Transform::from_xyz(-2.5, 2.5, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Groundwork for AC-001-5: the spike scene has exactly one crate, one light and one camera.
    /// Runs the startup system without a window or GPU.
    #[test]
    fn cube_scene_spawns_one_crate_one_light_one_camera() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_plugins(CubeScenePlugin);

        app.update();

        let world = app.world_mut();
        assert_eq!(
            world.query::<(&ValueCrate, &Mesh3d)>().iter(world).count(),
            1
        );
        assert_eq!(world.query::<&PointLight>().iter(world).count(), 1);
        assert_eq!(world.query::<&Camera3d>().iter(world).count(), 1);
    }
}
