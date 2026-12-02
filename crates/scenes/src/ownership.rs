//! Ownership move scene, Rust Book ch. 4.1: `let s2 = s1;` moves the value from `s1` to `s2`, and
//! `s1` can no longer be used. Drawn with the scene vocabulary (docs/05 §10): the value is a crate
//! held by a robot arm; on a move the crate travels to the new arm and the old arm fades out.

use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::prelude::*;

/// Seconds the move takes from start to finish.
pub const MOVE_SECONDS: f32 = 1.5;
/// Where arm `s1` holds the crate.
pub const S1_HOLD: Vec3 = Vec3::new(-1.5, 1.5, 0.0);
/// Where arm `s2` holds the crate.
pub const S2_HOLD: Vec3 = Vec3::new(1.5, 1.5, 0.0);
/// How high the crate arcs above the straight line between the arms.
const ARC_HEIGHT: f32 = 0.8;

/// Adds the ownership move scene. Space plays the move; Space again resets it.
pub struct OwnershipMovePlugin;

impl Plugin for OwnershipMovePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MoveState>()
            .add_systems(Startup, spawn_scene)
            .add_systems(Update, (play_on_space, animate_move).chain());
    }
}

/// The cube that stands for the Rust value.
#[derive(Component)]
pub struct ValueCrate;

/// Which variable a robot arm stands for.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arm {
    S1,
    S2,
}

/// Where the move is in its timeline.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub enum MoveState {
    /// The crate sits on `s1`.
    #[default]
    Ready,
    /// The crate is travelling; `elapsed` seconds since Play.
    Playing { elapsed: f32 },
    /// The crate sits on `s2`; `s1` is gone.
    Done,
}

impl MoveState {
    /// Play from the start, or reset when the move has finished.
    pub fn toggle(&mut self) {
        *self = match self {
            MoveState::Ready => MoveState::Playing { elapsed: 0.0 },
            MoveState::Playing { .. } => *self,
            MoveState::Done => MoveState::Ready,
        };
    }
}

/// Progress of the move, from 0.0 (crate on `s1`) to 1.0 (crate on `s2`), eased so it starts and
/// stops gently. Clamped: before the start it is 0, after the end it is 1.
pub fn move_progress(elapsed_secs: f32) -> f32 {
    let t = (elapsed_secs / MOVE_SECONDS).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Crate position for a given progress: along the line from `s1` to `s2`, lifted in an arc.
pub fn crate_position(progress: f32) -> Vec3 {
    S1_HOLD.lerp(S2_HOLD, progress) + Vec3::Y * ARC_HEIGHT * (progress * std::f32::consts::PI).sin()
}

fn spawn_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Floor.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(6.0, 4.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.35, 0.35, 0.38))),
    ));

    // Two arms: a post and a platform each, sharing one material so the arm fades as a whole.
    let post = meshes.add(Cylinder::new(0.08, 1.2));
    let platform = meshes.add(Cuboid::new(0.8, 0.1, 0.8));
    for (arm, colour) in [
        (Arm::S1, Color::srgb(0.25, 0.50, 0.85)),
        (Arm::S2, Color::srgb(0.30, 0.70, 0.40)),
    ] {
        let x = if arm == Arm::S1 { S1_HOLD.x } else { S2_HOLD.x };
        let material = materials.add(StandardMaterial {
            base_color: colour,
            alpha_mode: AlphaMode::Blend,
            ..default()
        });
        commands.spawn((
            arm,
            Mesh3d(post.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(x, 0.6, 0.0),
        ));
        commands.spawn((
            arm,
            Mesh3d(platform.clone()),
            MeshMaterial3d(material),
            Transform::from_xyz(x, 1.2, 0.0),
        ));
    }

    // The value.
    commands.spawn((
        ValueCrate,
        Mesh3d(meshes.add(Cuboid::new(0.5, 0.5, 0.5))),
        MeshMaterial3d(materials.add(Color::srgb(0.80, 0.45, 0.20))),
        Transform::from_translation(S1_HOLD),
    ));

    commands.spawn((
        PointLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(2.0, 6.0, 4.0),
    ));
    commands.spawn((
        Camera3d::default(),
        // The default (TonyMcMapface) needs lookup tables that add size to the WASM; this one
        // does not (NFR-001 size budget).
        Tonemapping::AcesFitted,
        Transform::from_xyz(0.0, 3.0, 6.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
    ));
}

/// Keyboard control (NFR-003): Space plays the move, or resets it once it is done.
fn play_on_space(keys: Option<Res<ButtonInput<KeyCode>>>, mut state: ResMut<MoveState>) {
    if keys.is_some_and(|keys| keys.just_pressed(KeyCode::Space)) {
        state.toggle();
    }
}

/// Moves the crate along its arc and fades arm `s1` as the move progresses.
fn animate_move(
    time: Res<Time>,
    mut state: ResMut<MoveState>,
    mut crates: Query<&mut Transform, With<ValueCrate>>,
    arms: Query<(&Arm, &MeshMaterial3d<StandardMaterial>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let progress = match *state {
        MoveState::Ready => 0.0,
        MoveState::Playing { elapsed } => {
            let elapsed = elapsed + time.delta_secs();
            *state = if elapsed >= MOVE_SECONDS {
                MoveState::Done
            } else {
                MoveState::Playing { elapsed }
            };
            move_progress(elapsed)
        }
        MoveState::Done => 1.0,
    };

    for mut transform in &mut crates {
        transform.translation = crate_position(progress);
    }
    for (arm, material) in &arms {
        if *arm == Arm::S1
            && let Some(mut asset) = materials.get_mut(&material.0)
        {
            asset.base_color.set_alpha(1.0 - progress);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    fn scene_app() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                100,
            )))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_plugins(OwnershipMovePlugin);
        app.update();
        app
    }

    fn crate_translation(app: &mut App) -> Vec3 {
        let world = app.world_mut();
        world
            .query_filtered::<&Transform, With<ValueCrate>>()
            .single(world)
            .unwrap()
            .translation
    }

    fn s1_alpha(app: &mut App) -> f32 {
        let world = app.world_mut();
        let handle = world
            .query::<(&Arm, &MeshMaterial3d<StandardMaterial>)>()
            .iter(world)
            .find(|(arm, _)| **arm == Arm::S1)
            .unwrap()
            .1
            .0
            .clone();
        world
            .resource::<Assets<StandardMaterial>>()
            .get(&handle)
            .unwrap()
            .base_color
            .alpha()
    }

    #[test]
    fn move_progress_is_clamped_and_eased_at_its_boundaries() {
        assert_eq!(move_progress(-0.1), 0.0);
        assert_eq!(move_progress(0.0), 0.0);
        assert_eq!(move_progress(MOVE_SECONDS / 2.0), 0.5);
        assert_eq!(move_progress(MOVE_SECONDS), 1.0);
        assert_eq!(move_progress(MOVE_SECONDS + 0.1), 1.0);
    }

    #[test]
    fn move_progress_never_goes_backwards() {
        let samples: Vec<f32> = (0..=300).map(|i| move_progress(i as f32 * 0.01)).collect();
        assert!(samples.windows(2).all(|w| w[0] <= w[1]));
    }

    #[test]
    fn crate_position_starts_on_s1_and_ends_on_s2() {
        assert!(crate_position(0.0).abs_diff_eq(S1_HOLD, 1e-5));
        assert!(crate_position(1.0).abs_diff_eq(S2_HOLD, 1e-5));
        assert!(crate_position(0.5).y > S1_HOLD.y);
    }

    /// AC-001-5: before Play the crate stays on `s1` and `s1` is fully visible.
    #[test]
    fn test_ac001_5_crate_waits_on_s1_until_play() {
        let mut app = scene_app();
        for _ in 0..30 {
            app.update();
        }

        assert_eq!(*app.world().resource::<MoveState>(), MoveState::Ready);
        assert!(crate_translation(&mut app).abs_diff_eq(S1_HOLD, 1e-5));
        assert_eq!(s1_alpha(&mut app), 1.0);
    }

    /// AC-001-5: after Play the crate ends on `s2` and `s1` has faded out.
    #[test]
    fn test_ac001_5_play_moves_crate_to_s2_and_fades_s1() {
        let mut app = scene_app();
        app.world_mut().resource_mut::<MoveState>().toggle();

        // 100 ms per update; run past MOVE_SECONDS.
        for _ in 0..30 {
            app.update();
        }

        assert_eq!(*app.world().resource::<MoveState>(), MoveState::Done);
        assert!(crate_translation(&mut app).abs_diff_eq(S2_HOLD, 1e-5));
        assert_eq!(s1_alpha(&mut app), 0.0);
    }

    #[test]
    fn toggle_plays_from_ready_and_resets_when_done() {
        let mut state = MoveState::Ready;
        state.toggle();
        assert_eq!(state, MoveState::Playing { elapsed: 0.0 });
        state.toggle();
        assert_eq!(state, MoveState::Playing { elapsed: 0.0 });
        state = MoveState::Done;
        state.toggle();
        assert_eq!(state, MoveState::Ready);
    }

    #[test]
    fn scene_has_one_crate_and_two_arms() {
        let mut app = scene_app();
        let world = app.world_mut();
        assert_eq!(world.query::<&ValueCrate>().iter(world).count(), 1);
        let arms: Vec<Arm> = world.query::<&Arm>().iter(world).copied().collect();
        assert_eq!(arms.iter().filter(|a| **a == Arm::S1).count(), 2);
        assert_eq!(arms.iter().filter(|a| **a == Arm::S2).count(), 2);
    }
}
