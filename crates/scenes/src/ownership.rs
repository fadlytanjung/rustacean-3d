//! Ownership move scene, Rust Book ch. 4.1: `let s2 = s1;` moves the value from `s1` to `s2`, and
//! `s1` can no longer be used. Drawn with the scene vocabulary (docs/05 §10) in the soft studio toy
//! style (docs/12 §7): the value is a glowing crate held by robot arm `s1`; on a move it travels to
//! arm `s2`, and `s1` fades to a grey ghost (still in scope, no longer usable).
//!
//! The whole timeline is one pure function, [`pose_at`], tested with plain numbers. The systems only
//! advance the clock and apply the pose (docs/13 §3).

use std::f32::consts::PI;

use bevy::camera::Hdr;
use bevy::color::Mix;
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::curve::{Curve, EaseFunction};
use bevy::light::CascadeShadowConfigBuilder;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;

// Palette, docs/12 §7.2.
const BACKDROP: Color = Color::srgb_u8(0xEF, 0xE9, 0xE1);
/// Lit by the rig, the table comes out close to the backdrop, and the fog hides where they meet.
const FLOOR: Color = Color::srgb_u8(0xE2, 0xD9, 0xCC);
const OWNER_1: Color = Color::srgb_u8(0x3F, 0x6F, 0xE0);
const OWNER_2: Color = Color::srgb_u8(0x2A, 0x8C, 0x5C);
const NEUTRAL: Color = Color::srgb_u8(0x6E, 0x74, 0x7E);
const VALUE: Color = Color::srgb_u8(0xE5, 0x7A, 0x1F);
/// Opaque light grey: see-through parts would show the joints inside each other.
const GHOST: Color = Color::srgb_u8(0xCF, 0xC9, 0xC1);
/// The value's glow at rest, as a multiple of its colour. Emissive light ignores the camera's
/// exposure, so this keeps the value the one bright object (docs/12 §7.4).
const GLOW: f32 = 1.0;

// Shapes, docs/12 §7.3. One unit is about a hand.
const S1_X: f32 = -1.6;
const S2_X: f32 = 1.6;
const BASE_HEIGHT: f32 = 0.12;
/// From the shoulder (top of the base) to the elbow; leans outward.
const LOWER_LENGTH: f32 = 0.8;
const LOWER_LEAN: f32 = 20.0 * PI / 180.0;
/// From the elbow to the wrist; leans back inward, so the palm sits over the base.
const UPPER_LENGTH: f32 = 0.6;
const UPPER_LEAN: f32 = 24.0 * PI / 180.0;
/// From the wrist to the underside of the palm. The palm stays level unless the arm leans.
const PALM_GAP: f32 = 0.04;
const PALM_HEIGHT: f32 = 0.06;
const CRATE_SIZE: f32 = 0.5;

// Motion, docs/12 §7.8.
/// How far `s2` leans toward `s1` to receive the crate.
const LEAN: f32 = 12.0 * PI / 180.0;
/// The relaxed pose `s1` springs to once it has let go (leaning outward).
const RELAX: f32 = 8.0 * PI / 180.0;
/// How high the crate arcs above the straight line between the palms.
const ARC_HEIGHT: f32 = 0.35;
/// Most the crate squashes (crouch, landing) or stretches (flight): 8 %, under the 10 % limit.
const SQUASH: f32 = 0.08;
const STRETCH: f32 = 0.08;
/// Extra glow at the peak of the pulse when the owner changes. Higher washes the orange out to
/// white (the tonemapper fades very bright colours toward white).
const PULSE: f32 = 0.8;

// Camera, docs/12 §7.6: looking down about 15°, with room above the crate's flight.
const CAMERA_START: Vec3 = Vec3::new(0.0, 2.7, 5.3);
const LOOK_AT: Vec3 = Vec3::new(0.0, 1.25, 0.0);
/// The push-in brings the camera this fraction of the way to what it looks at.
const PUSH_IN_FRACTION: f32 = 0.06;

// Rim light, docs/12 §7.5: a point light behind the table, because WebGL2 draws one directional light.
/// Far away (about 44 units), so it lights the whole table almost evenly; closer, the floor under it
/// shows as a bright band.
const RIM_AT: Vec3 = Vec3::new(9.0, 24.0, -36.0);
/// Well past the light's distance: Bevy fades a point light to nothing at its range.
const RIM_RANGE: f32 = 120.0;
/// Illuminance the rim gives at the middle of the table.
const RIM_LUX: f32 = 900.0;

/// A stretch of the timeline, in seconds after Play.
#[derive(Clone, Copy, Debug)]
struct Span {
    start: f32,
    end: f32,
}

impl Span {
    const fn new(start: f32, end: f32) -> Self {
        Self { start, end }
    }

    /// 0.0 before the span, 1.0 after it, linear in between.
    fn progress(self, t: f32) -> f32 {
        ((t - self.start) / (self.end - self.start)).clamp(0.0, 1.0)
    }

    /// [`Span::progress`] through an easing curve.
    fn eased(self, t: f32, ease: EaseFunction) -> f32 {
        ease.sample_clamped(self.progress(t))
    }
}

// The storyboard (tasks.md, T001-16): one idea per beat, still moments between beats.
/// `s2` leans toward `s1`, ready to receive.
const REACH: Span = Span::new(0.0, 0.4);
/// The crate crouches on `s1`'s palm before it jumps.
const ANTICIPATION: Span = Span::new(0.55, 0.8);
/// The crate arcs from `s1` to `s2`.
const TRAVEL: Span = Span::new(0.8, 1.5);
/// The crate squashes on `s2`'s palm, springs back and settles.
const LAND: Span = Span::new(1.5, 1.85);
/// `s2` straightens with the crate; its straps take `s2`'s colour and it glows once.
const TAKE: Span = Span::new(2.0, 2.4);
/// `s1` springs back to rest and fades to a ghost.
const RELEASE: Span = Span::new(2.55, 3.0);
/// The camera moves a little closer during the hand-over.
const PUSH_IN: Span = Span::new(0.55, 1.85);
/// Seconds from Play to the end frame.
const MOVE_SECONDS: f32 = RELEASE.end;

/// Everything that moves, at one moment of the timeline.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Pose {
    /// How far each arm leans, in radians about Z (positive leans to the left).
    s1_tilt: f32,
    s2_tilt: f32,
    /// Centre of the crate.
    crate_position: Vec3,
    /// Crate rotation about Z, in radians: it tilts with the palm it sits on.
    crate_tilt: f32,
    /// Squash and stretch; x · y · z is always 1.
    crate_scale: Vec3,
    /// Colour of the crate's straps: 0.0 is `s1`'s, 1.0 is `s2`'s.
    owner_mix: f32,
    /// Glow of the crate, as a multiple of its resting glow.
    glow: f32,
    /// `s1`'s look: 0.0 is its own colour, 1.0 the grey ghost.
    ghost: f32,
    /// Camera: 0.0 at the start position, 1.0 pushed in.
    push_in: f32,
}

/// The pose `elapsed` seconds after Play. Clamped: before 0 it is the poster, after
/// [`MOVE_SECONDS`] the end frame.
fn pose_at(elapsed: f32) -> Pose {
    use EaseFunction::{BackIn, BackOut, CubicInOut, ElasticOut, SineInOut};
    let t = elapsed;

    let s2_tilt = LEAN * (REACH.eased(t, CubicInOut) - TAKE.eased(t, CubicInOut));
    let s1_tilt = RELAX * RELEASE.eased(t, ElasticOut);

    // Negative squashes, positive stretches.
    let deform = if t < TRAVEL.start {
        // Crouch before the jump.
        -SQUASH * ANTICIPATION.eased(t, BackIn)
    } else if t < LAND.start {
        // Leaves crouched, stretches in flight, arrives at rest shape.
        let u = TRAVEL.progress(t);
        STRETCH * (PI * u).sin() - SQUASH * (1.0 - u).powi(3)
    } else {
        // Squashes on contact, springs back past rest, settles.
        -SQUASH * (1.0 - LAND.eased(t, BackOut))
    };
    let crate_scale = squash_scale(deform);

    let (crate_position, crate_tilt) = if t < TRAVEL.start {
        let palm = palm_top(Arm::S1, s1_tilt);
        (resting_on(palm, s1_tilt, crate_scale.y), s1_tilt)
    } else if t < LAND.start {
        let e = TRAVEL.eased(t, CubicInOut);
        let from = resting_on(palm_top(Arm::S1, 0.0), 0.0, crate_scale.y);
        let to = resting_on(palm_top(Arm::S2, LEAN), LEAN, crate_scale.y);
        (
            from.lerp(to, e) + Vec3::Y * ARC_HEIGHT * (PI * e).sin(),
            LEAN * e,
        )
    } else {
        let palm = palm_top(Arm::S2, s2_tilt);
        (resting_on(palm, s2_tilt, crate_scale.y), s2_tilt)
    };

    Pose {
        s1_tilt,
        s2_tilt,
        crate_position,
        crate_tilt,
        crate_scale,
        owner_mix: TAKE.eased(t, SineInOut),
        glow: 1.0 + PULSE * (PI * TAKE.progress(t)).sin(),
        ghost: RELEASE.eased(t, SineInOut),
        push_in: PUSH_IN.eased(t, SineInOut),
    }
}

/// Where an arm's elbow is: the lower arm leans outward from the shoulder.
fn elbow(arm: Arm) -> Vec3 {
    Vec3::new(arm.x(), BASE_HEIGHT, 0.0)
        + Quat::from_rotation_z(arm.outward() * LOWER_LEAN) * Vec3::Y * LOWER_LENGTH
}

/// Angle of an arm's upper part about Z: leaning back inward, plus how far the arm leans.
fn upper_angle(arm: Arm, tilt: f32) -> f32 {
    -arm.outward() * UPPER_LEAN + tilt
}

/// Top centre of an arm's palm when the arm leans by `tilt`. Level when `tilt` is 0.
fn palm_top(arm: Arm, tilt: f32) -> Vec3 {
    elbow(arm)
        + Quat::from_rotation_z(upper_angle(arm, tilt)) * Vec3::Y * UPPER_LENGTH
        + Quat::from_rotation_z(tilt) * Vec3::Y * (PALM_GAP + PALM_HEIGHT)
}

/// Centre of the crate sitting on `palm` (tilted by `tilt`), squashed to `scale_y`: its bottom
/// stays on the palm.
fn resting_on(palm: Vec3, tilt: f32, scale_y: f32) -> Vec3 {
    palm + Quat::from_rotation_z(tilt) * Vec3::Y * (CRATE_SIZE / 2.0 * scale_y)
}

/// Centre of the crate at rest on an arm that does not lean.
fn crate_rest(arm: Arm) -> Vec3 {
    resting_on(palm_top(arm, 0.0), 0.0, 1.0)
}

/// Scale for a squash (`amount` < 0) or stretch (`amount` > 0) along Y that keeps the volume.
fn squash_scale(amount: f32) -> Vec3 {
    let y = 1.0 + amount;
    let xz = 1.0 / y.sqrt();
    Vec3::new(xz, y, xz)
}

/// Adds the ownership move scene. Space plays the move; Space again resets it.
pub struct OwnershipMovePlugin;

impl Plugin for OwnershipMovePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MoveState>()
            .insert_resource(CurrentPose(pose_at(0.0)))
            .insert_resource(ClearColor(BACKDROP))
            .add_systems(Startup, spawn_scene)
            .add_systems(
                Update,
                (
                    play_on_space,
                    advance_timeline,
                    (apply_pose_to_transforms, apply_pose_to_materials),
                )
                    .chain(),
            );
    }
}

/// The crate that stands for the Rust value.
#[derive(Component)]
struct ValueCrate;

/// Which variable a robot arm stands for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Arm {
    S1,
    S2,
}

impl Arm {
    fn x(self) -> f32 {
        match self {
            Arm::S1 => S1_X,
            Arm::S2 => S2_X,
        }
    }

    fn colour(self) -> Color {
        match self {
            Arm::S1 => OWNER_1,
            Arm::S2 => OWNER_2,
        }
    }

    /// Sign of a rotation about Z that leans this arm away from the middle.
    fn outward(self) -> f32 {
        match self {
            Arm::S1 => 1.0,
            Arm::S2 => -1.0,
        }
    }
}

/// The part of an arm above the elbow, which leans.
#[derive(Component)]
struct UpperArm(Arm);

#[derive(Component)]
struct SceneCamera;

/// Materials whose look follows the pose.
#[derive(Resource)]
struct Looks {
    s1_limb: Handle<StandardMaterial>,
    s1_joint: Handle<StandardMaterial>,
    crate_body: Handle<StandardMaterial>,
    crate_straps: Handle<StandardMaterial>,
}

/// The pose for this frame.
#[derive(Resource, Clone, Copy, PartialEq, Debug)]
struct CurrentPose(Pose);

/// Where the move is in its timeline.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub enum MoveState {
    /// The crate sits on `s1`.
    #[default]
    Ready,
    /// The move is playing; `elapsed` seconds since Play.
    Playing { elapsed: f32 },
    /// The crate sits on `s2`; `s1` is a ghost.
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

/// Toy plastic (docs/12 §7.4).
fn toy(colour: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: colour,
        metallic: 0.0,
        perceptual_roughness: 0.5,
        clearcoat: 0.6,
        clearcoat_perceptual_roughness: 0.25,
        ..default()
    }
}

/// Matte, for the floor (docs/12 §7.4).
fn matte(colour: Color) -> StandardMaterial {
    StandardMaterial {
        base_color: colour,
        perceptual_roughness: 0.95,
        ..default()
    }
}

fn spawn_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // The table: large enough that its edges disappear in the fog.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(40.0, 40.0))),
        MeshMaterial3d(materials.add(matte(FLOOR))),
    ));

    let (s1_limb, s1_joint) = spawn_arm(&mut commands, &mut meshes, &mut materials, Arm::S1);
    spawn_arm(&mut commands, &mut meshes, &mut materials, Arm::S2);

    // The value: a crate tied with two straps in its owner's colour, like a parcel.
    let crate_body = materials.add(StandardMaterial {
        emissive: LinearRgba::from(VALUE) * GLOW,
        ..toy(VALUE)
    });
    let crate_straps = materials.add(toy(OWNER_1));
    let body = meshes.add(Cuboid::new(CRATE_SIZE, CRATE_SIZE, CRATE_SIZE));
    let wrap = CRATE_SIZE * 1.04;
    let band_around = meshes.add(Cuboid::new(wrap, 0.07, wrap));
    let band_over = meshes.add(Cuboid::new(0.07, wrap, wrap));
    commands
        .spawn((
            ValueCrate,
            Transform::from_translation(crate_rest(Arm::S1)),
            Visibility::default(),
        ))
        .with_children(|parcel| {
            parcel.spawn((Mesh3d(body), MeshMaterial3d(crate_body.clone())));
            parcel.spawn((Mesh3d(band_around), MeshMaterial3d(crate_straps.clone())));
            parcel.spawn((Mesh3d(band_over), MeshMaterial3d(crate_straps.clone())));
        });

    commands.insert_resource(Looks {
        s1_limb,
        s1_joint,
        crate_body,
        crate_straps,
    });

    // Light rig (docs/12 §7.5), sized for the camera's default exposure (EV100 9.7): the floor ends up
    // about as bright as the backdrop. WebGL2 draws one directional light with one shadow cascade.
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(1.0, 0.95, 0.88),
            illuminance: 2_400.0,
            shadow_maps_enabled: true,
            ..default()
        },
        CascadeShadowConfigBuilder {
            num_cascades: 1,
            maximum_distance: 9.0,
            ..default()
        }
        .build(),
        Transform::from_xyz(-2.0, 7.0, 3.5).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        PointLight {
            color: Color::srgb(0.86, 0.91, 1.0),
            // Lumens that give RIM_LUX at the middle of the table: E = I / (4π d²).
            intensity: RIM_LUX * 4.0 * PI * RIM_AT.length_squared(),
            range: RIM_RANGE,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_translation(RIM_AT),
    ));

    // Camera and post-processing (docs/12 §7.6, §7.7).
    commands.spawn((
        SceneCamera,
        Camera3d::default(),
        Hdr,
        Tonemapping::KhronosPbrNeutral,
        Bloom {
            intensity: 0.12,
            ..Bloom::NATURAL
        },
        DistanceFog {
            color: BACKDROP,
            falloff: FogFalloff::Linear {
                start: 6.0,
                end: 16.0,
            },
            ..default()
        },
        Msaa::Sample4,
        AmbientLight {
            color: Color::srgb(0.96, 0.94, 1.0),
            brightness: 450.0,
            ..default()
        },
        Projection::from(PerspectiveProjection {
            fov: 35.0_f32.to_radians(),
            ..default()
        }),
        Transform::from_translation(CAMERA_START).looking_at(LOOK_AT, Vec3::Y),
    ));
}

/// One robot arm (docs/12 §7.3): a base with the owner's shape badge, a lower arm leaning out, an
/// elbow, and an upper arm leaning back in with a level palm. Returns its limb and joint materials.
fn spawn_arm(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    arm: Arm,
) -> (Handle<StandardMaterial>, Handle<StandardMaterial>) {
    let limb = materials.add(toy(arm.colour()));
    let joint = materials.add(toy(NEUTRAL));

    let base = meshes.add(Cylinder::new(0.34, BASE_HEIGHT));
    // Owner 1 round, owner 2 square: never colour alone (docs/12 §7.2).
    let badge = match arm {
        Arm::S1 => meshes.add(Sphere::new(0.07)),
        Arm::S2 => meshes.add(Cuboid::new(0.12, 0.12, 0.12)),
    };
    let shoulder = meshes.add(Sphere::new(0.12));
    let lower = meshes.add(Capsule3d::new(0.085, LOWER_LENGTH - 2.0 * 0.085));
    let elbow_joint = meshes.add(Sphere::new(0.12));
    let upper = meshes.add(Capsule3d::new(0.075, UPPER_LENGTH - 2.0 * 0.075));
    let wrist = meshes.add(Sphere::new(0.07));
    let palm = meshes.add(Cylinder::new(0.3, PALM_HEIGHT));

    let shoulder_at = Vec3::Y * BASE_HEIGHT;
    let elbow_at = elbow(arm) - Vec3::X * arm.x();
    let palm_level = Quat::from_rotation_z(arm.outward() * UPPER_LEAN);

    commands
        .spawn((
            Transform::from_xyz(arm.x(), 0.0, 0.0),
            Visibility::default(),
        ))
        .with_children(|parts| {
            parts.spawn((
                Mesh3d(base),
                MeshMaterial3d(joint.clone()),
                Transform::from_xyz(0.0, BASE_HEIGHT / 2.0, 0.0),
            ));
            parts.spawn((
                Mesh3d(badge),
                MeshMaterial3d(limb.clone()),
                Transform::from_xyz(0.0, BASE_HEIGHT + 0.05, 0.24),
            ));
            parts.spawn((
                Mesh3d(shoulder),
                MeshMaterial3d(joint.clone()),
                Transform::from_translation(shoulder_at),
            ));
            parts.spawn((
                Mesh3d(lower),
                MeshMaterial3d(limb.clone()),
                Transform::from_translation(shoulder_at.lerp(elbow_at, 0.5))
                    .with_rotation(Quat::from_rotation_z(arm.outward() * LOWER_LEAN)),
            ));
            parts.spawn((
                Mesh3d(elbow_joint),
                MeshMaterial3d(joint.clone()),
                Transform::from_translation(elbow_at),
            ));
            parts
                .spawn((
                    UpperArm(arm),
                    Transform::from_translation(elbow_at)
                        .with_rotation(Quat::from_rotation_z(upper_angle(arm, 0.0))),
                    Visibility::default(),
                ))
                .with_children(|upper_parts| {
                    upper_parts.spawn((
                        Mesh3d(upper),
                        MeshMaterial3d(limb.clone()),
                        Transform::from_xyz(0.0, UPPER_LENGTH / 2.0, 0.0),
                    ));
                    upper_parts.spawn((
                        Mesh3d(wrist),
                        MeshMaterial3d(joint.clone()),
                        Transform::from_xyz(0.0, UPPER_LENGTH, 0.0),
                    ));
                    // Turned back by the upper arm's lean, so it is level when the arm is.
                    upper_parts.spawn((
                        Mesh3d(palm),
                        MeshMaterial3d(limb.clone()),
                        Transform::from_translation(
                            Vec3::Y * UPPER_LENGTH
                                + palm_level * Vec3::Y * (PALM_GAP + PALM_HEIGHT / 2.0),
                        )
                        .with_rotation(palm_level),
                    ));
                });
        });

    (limb, joint)
}

/// Keyboard control (NFR-003): Space plays the move, or resets it once it is done.
fn play_on_space(keys: Option<Res<ButtonInput<KeyCode>>>, mut state: ResMut<MoveState>) {
    if keys.is_some_and(|keys| keys.just_pressed(KeyCode::Space)) {
        state.toggle();
    }
}

/// Moves the clock on while playing and works out this frame's pose.
fn advance_timeline(time: Res<Time>, mut state: ResMut<MoveState>, mut pose: ResMut<CurrentPose>) {
    let elapsed = match *state {
        MoveState::Ready => 0.0,
        MoveState::Playing { elapsed } => {
            let elapsed = elapsed + time.delta_secs();
            *state = if elapsed >= MOVE_SECONDS {
                MoveState::Done
            } else {
                MoveState::Playing { elapsed }
            };
            elapsed
        }
        MoveState::Done => MOVE_SECONDS,
    };
    // Only a real change marks the pose changed, so still frames touch no material.
    pose.set_if_neq(CurrentPose(pose_at(elapsed)));
}

/// The scene camera, kept apart from the crate and arm queries that also write `Transform`.
type CameraOnly = (With<SceneCamera>, Without<ValueCrate>, Without<UpperArm>);

fn apply_pose_to_transforms(
    pose: Res<CurrentPose>,
    mut crates: Query<&mut Transform, (With<ValueCrate>, Without<UpperArm>)>,
    mut uppers: Query<(&UpperArm, &mut Transform), Without<ValueCrate>>,
    mut cameras: Query<&mut Transform, CameraOnly>,
) {
    let pose = pose.0;
    for mut transform in &mut crates {
        transform.translation = pose.crate_position;
        transform.rotation = Quat::from_rotation_z(pose.crate_tilt);
        transform.scale = pose.crate_scale;
    }
    for (upper, mut transform) in &mut uppers {
        let tilt = match upper.0 {
            Arm::S1 => pose.s1_tilt,
            Arm::S2 => pose.s2_tilt,
        };
        transform.rotation = Quat::from_rotation_z(upper_angle(upper.0, tilt));
    }
    for mut transform in &mut cameras {
        let position = CAMERA_START.lerp(LOOK_AT, PUSH_IN_FRACTION * pose.push_in);
        *transform = Transform::from_translation(position).looking_at(LOOK_AT, Vec3::Y);
    }
}

fn apply_pose_to_materials(
    pose: Res<CurrentPose>,
    looks: Option<Res<Looks>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(looks) = looks else { return };
    if !pose.is_changed() && !looks.is_added() {
        return;
    }
    let pose = pose.0;
    if let Some(mut straps) = materials.get_mut(&looks.crate_straps) {
        straps.base_color = OWNER_1.mix(&OWNER_2, pose.owner_mix);
    }
    if let Some(mut body) = materials.get_mut(&looks.crate_body) {
        body.emissive = LinearRgba::from(VALUE) * (GLOW * pose.glow);
    }
    for (handle, colour) in [(&looks.s1_limb, OWNER_1), (&looks.s1_joint, NEUTRAL)] {
        if let Some(mut material) = materials.get_mut(handle) {
            material.base_color = colour.mix(&GHOST, pose.ghost);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    const EPS: f32 = 1e-4;

    /// Every 10 ms from before Play to past the end.
    fn samples() -> impl Iterator<Item = f32> {
        (-50..=400).map(|i| i as f32 * 0.01)
    }

    fn mid(span: Span) -> f32 {
        (span.start + span.end) / 2.0
    }

    // --- The arms (pure geometry) ---

    #[test]
    fn palms_sit_over_their_bases_and_are_level_at_rest() {
        for arm in [Arm::S1, Arm::S2] {
            let palm = palm_top(arm, 0.0);
            assert!((palm.x - arm.x()).abs() < 0.1, "{arm:?}: {palm}");
            // The elbow sticks out, which makes the arm read as an arm.
            assert!((elbow(arm).x - arm.x()) * arm.x().signum() > 0.2, "{arm:?}");
        }
        let (s1, s2) = (palm_top(Arm::S1, 0.0), palm_top(Arm::S2, 0.0));
        assert!(
            (s1.y - s2.y).abs() < EPS && (s1.x + s2.x).abs() < EPS,
            "mirrored: {s1} {s2}"
        );
    }

    #[test]
    fn leaning_left_moves_a_palm_to_the_left() {
        for arm in [Arm::S1, Arm::S2] {
            assert!(palm_top(arm, LEAN).x < palm_top(arm, 0.0).x, "{arm:?}");
        }
    }

    // --- The timeline (pure) ---

    #[test]
    fn pose_before_play_is_the_poster() {
        let poster = pose_at(0.0);
        assert!(poster.crate_position.abs_diff_eq(crate_rest(Arm::S1), EPS));
        assert_eq!(poster.crate_scale, Vec3::ONE);
        assert_eq!(
            (poster.s1_tilt, poster.s2_tilt, poster.crate_tilt),
            (0.0, 0.0, 0.0)
        );
        assert_eq!(
            (poster.owner_mix, poster.ghost, poster.push_in),
            (0.0, 0.0, 0.0)
        );
        assert_eq!(poster.glow, 1.0);
        assert_eq!(pose_at(-1.0), poster);
    }

    #[test]
    fn pose_after_the_timeline_is_the_end_frame() {
        let end = pose_at(MOVE_SECONDS);
        assert!(
            end.crate_position.abs_diff_eq(crate_rest(Arm::S2), EPS),
            "{end:?}"
        );
        assert!(end.crate_scale.abs_diff_eq(Vec3::ONE, EPS));
        assert!((end.s1_tilt - RELAX).abs() < EPS && end.s2_tilt.abs() < EPS);
        assert!(end.crate_tilt.abs() < EPS);
        assert_eq!((end.owner_mix, end.ghost, end.push_in), (1.0, 1.0, 1.0));
        assert!((end.glow - 1.0).abs() < EPS);
        assert_eq!(pose_at(MOVE_SECONDS + 1.0), end);
    }

    #[test]
    fn crate_stays_on_s1_until_it_jumps() {
        for t in samples().filter(|t| *t < TRAVEL.start) {
            let x = pose_at(t).crate_position.x;
            assert!((x - crate_rest(Arm::S1).x).abs() < EPS, "t = {t}");
        }
    }

    #[test]
    fn crate_bottom_stays_on_the_palm_while_it_squashes() {
        for t in samples().filter(|t| *t < TRAVEL.start || *t >= LAND.start) {
            let pose = pose_at(t);
            let (arm, tilt) = if t < TRAVEL.start {
                (Arm::S1, pose.s1_tilt)
            } else {
                (Arm::S2, pose.s2_tilt)
            };
            let bottom = pose.crate_position
                - Quat::from_rotation_z(pose.crate_tilt)
                    * Vec3::Y
                    * (CRATE_SIZE / 2.0 * pose.crate_scale.y);
            assert!(
                bottom.abs_diff_eq(palm_top(arm, tilt), EPS),
                "t = {t}: {pose:?}"
            );
        }
    }

    #[test]
    fn crate_crouches_before_it_jumps_and_squashes_when_it_lands() {
        assert!(pose_at(ANTICIPATION.end - 0.01).crate_scale.y < 1.0 - SQUASH / 2.0);
        assert!(pose_at(LAND.start).crate_scale.y < 1.0 - SQUASH / 2.0);
        assert!(pose_at(mid(TRAVEL)).crate_scale.y > 1.0 + STRETCH / 2.0);
    }

    #[test]
    fn squash_and_stretch_keep_the_volume_within_ten_percent() {
        for t in samples() {
            let scale = pose_at(t).crate_scale;
            assert!((scale.x * scale.y * scale.z - 1.0).abs() < EPS, "t = {t}");
            assert!((scale.y - 1.0).abs() <= 0.10, "t = {t}: {scale}");
        }
    }

    #[test]
    fn crate_arcs_above_both_palms_and_only_moves_toward_s2() {
        let top = pose_at(mid(TRAVEL)).crate_position.y;
        assert!(top > crate_rest(Arm::S1).y + ARC_HEIGHT / 2.0, "{top}");
        let xs: Vec<f32> = samples()
            .filter(|t| (TRAVEL.start..=TRAVEL.end).contains(t))
            .map(|t| pose_at(t).crate_position.x)
            .collect();
        assert!(xs.windows(2).all(|w| w[0] <= w[1] + EPS), "{xs:?}");
    }

    #[test]
    fn crate_never_jumps_between_frames() {
        // 10 ms apart the flight moves about 0.1 units at its fastest; a snap from one arm to the
        // other would be over 3 units.
        let positions: Vec<Vec3> = samples().map(|t| pose_at(t).crate_position).collect();
        for (i, w) in positions.windows(2).enumerate() {
            assert!(
                w[0].distance(w[1]) < 0.2,
                "sample {i}: {} -> {}",
                w[0],
                w[1]
            );
        }
        // Where one beat hands over to the next, 1 ms apart.
        for edge in [TRAVEL.start, LAND.start] {
            let gap = pose_at(edge - 1e-3)
                .crate_position
                .distance(pose_at(edge).crate_position);
            assert!(gap < 0.03, "at {edge} s: {gap}");
        }
    }

    #[test]
    fn s2_leans_in_to_receive_then_straightens_with_the_crate() {
        assert_eq!(pose_at(0.0).s2_tilt, 0.0);
        for t in samples().filter(|t| (REACH.end..=TAKE.start).contains(t)) {
            assert!((pose_at(t).s2_tilt - LEAN).abs() < EPS, "t = {t}");
        }
        assert!(pose_at(TAKE.end).s2_tilt.abs() < EPS);
    }

    #[test]
    fn one_thing_at_a_time_owner_colour_glow_and_ghost_wait_for_the_landing() {
        for t in samples().filter(|t| *t < TAKE.start) {
            let pose = pose_at(t);
            assert_eq!((pose.owner_mix, pose.glow), (0.0, 1.0), "t = {t}");
        }
        for t in samples().filter(|t| *t < RELEASE.start) {
            let pose = pose_at(t);
            assert_eq!((pose.ghost, pose.s1_tilt), (0.0, 0.0), "t = {t}");
        }
        assert!((pose_at(mid(TAKE)).glow - (1.0 + PULSE)).abs() < EPS);
        assert!(pose_at(mid(TAKE)).owner_mix > 0.0);
    }

    #[test]
    fn squash_scale_keeps_volume() {
        for amount in [-0.1, -SQUASH, 0.0, STRETCH, 0.1] {
            let scale = squash_scale(amount);
            assert!((scale.x * scale.y * scale.z - 1.0).abs() < EPS);
            assert!((scale.y - (1.0 + amount)).abs() < EPS);
        }
    }

    #[test]
    fn span_progress_is_clamped_at_its_boundaries() {
        let span = Span::new(1.0, 2.0);
        assert_eq!(span.progress(0.5), 0.0);
        assert_eq!(span.progress(1.0), 0.0);
        assert_eq!(span.progress(1.5), 0.5);
        assert_eq!(span.progress(2.0), 1.0);
        assert_eq!(span.progress(2.5), 1.0);
    }

    // --- The scene (ECS, injected time) ---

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

    fn material(app: &App, pick: impl Fn(&Looks) -> &Handle<StandardMaterial>) -> StandardMaterial {
        let world = app.world();
        let handle = pick(world.resource::<Looks>()).clone();
        world
            .resource::<Assets<StandardMaterial>>()
            .get(&handle)
            .unwrap()
            .clone()
    }

    /// AC-001-5: before Play the crate stays on `s1`, and `s1` has its own colour.
    #[test]
    fn test_ac001_5_crate_waits_on_s1_until_play() {
        let mut app = scene_app();
        for _ in 0..30 {
            app.update();
        }

        assert_eq!(*app.world().resource::<MoveState>(), MoveState::Ready);
        assert!(crate_translation(&mut app).abs_diff_eq(crate_rest(Arm::S1), EPS));
        assert_eq!(material(&app, |looks| &looks.s1_limb).base_color, OWNER_1);
        assert_eq!(material(&app, |looks| &looks.s1_joint).base_color, NEUTRAL);
    }

    /// AC-001-5: after Play the crate ends on `s2`, and all of `s1` is the grey ghost.
    #[test]
    fn test_ac001_5_play_moves_crate_to_s2_and_s1_becomes_a_ghost() {
        let mut app = scene_app();
        app.world_mut().resource_mut::<MoveState>().toggle();

        // 100 ms per update; run past MOVE_SECONDS.
        for _ in 0..40 {
            app.update();
        }

        assert_eq!(*app.world().resource::<MoveState>(), MoveState::Done);
        assert!(crate_translation(&mut app).abs_diff_eq(crate_rest(Arm::S2), EPS));
        assert_eq!(material(&app, |looks| &looks.s1_limb).base_color, GHOST);
        assert_eq!(material(&app, |looks| &looks.s1_joint).base_color, GHOST);
    }

    /// AC-001-10 (motion rule "secondary action"): the straps show the owner, before and after.
    #[test]
    fn test_ac001_10_straps_take_the_new_owners_colour() {
        let mut app = scene_app();
        assert_eq!(
            material(&app, |looks| &looks.crate_straps).base_color,
            OWNER_1
        );

        app.world_mut().resource_mut::<MoveState>().toggle();
        for _ in 0..40 {
            app.update();
        }
        assert_eq!(
            material(&app, |looks| &looks.crate_straps).base_color,
            OWNER_2
        );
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

    /// Bevy draws only one directional light on WebGL2 (`MAX_DIRECTIONAL_LIGHTS` is 1 there) and
    /// drops the others, not by spawn order: a second one replaced the key light and its shadows.
    #[test]
    fn scene_has_one_directional_light_for_webgl2() {
        let mut app = scene_app();
        let world = app.world_mut();
        let lights: Vec<&DirectionalLight> =
            world.query::<&DirectionalLight>().iter(world).collect();
        assert_eq!(lights.len(), 1);
        assert!(lights[0].shadow_maps_enabled);
    }

    #[test]
    fn scene_has_one_crate_and_two_arms() {
        let mut app = scene_app();
        let world = app.world_mut();
        assert_eq!(world.query::<&ValueCrate>().iter(world).count(), 1);
        let arms: Vec<Arm> = world
            .query::<&UpperArm>()
            .iter(world)
            .map(|u| u.0)
            .collect();
        assert_eq!(arms.len(), 2);
        assert!(arms.contains(&Arm::S1) && arms.contains(&Arm::S2));
    }
}
