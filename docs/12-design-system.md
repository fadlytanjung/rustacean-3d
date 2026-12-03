# 12 — Design system

> **Status:** template, except §7 (scene art direction, spec 001 T001-15). The rest is filled by
> `/crew-design` before spec 003. Spec 001 pages use browser default styles.

## 1. Principles and what we avoid
## 2. Tokens
Source of truth: `contracts/design/tokens.json`. Colour roles, type scale, spacing, radius,
elevation, motion, breakpoints. Contrast pairs checked against WCAG AA.
## 3. Layout and window classes
## 4. Components
| Component | Variants | States |
|---|---|---|
## 5. Content style
## 6. Quality gates
| Gate | Tool | Fails when |
|---|---|---|

## 7. Scenes: art direction ("soft studio toy")
Chosen by the builder on 2026-12-03 (spec 001, AC-001-10). Applies to every Bevy scene that uses the
scene vocabulary (`05` §10). The `scene-design` skill applies these rules; `/scene-design` before
writing or changing a scene.

### 7.1 Idea
Rust ideas as toys on a studio table: rounded matte-and-gloss objects, soft warm light, a light
backdrop with no horizon, and one glowing object, the value the lesson is about. Calm, friendly,
readable at a glance. Motion explains the idea and never decorates. Words stay in HTML around the
canvas (screen readers, size), never inside the 3D scene.

### 7.2 Palette
Colours are sRGB hex; in code `Color::srgb_u8(..)`. Contrast is WCAG against the backdrop, computed
2026-12-03; objects needed to follow the lesson must reach 3:1 (WCAG 1.4.11).

| Role | Colour | Contrast vs backdrop | Use |
|---|---|---|---|
| Backdrop, fog, clear colour | `#EFE9E1` | — | The canvas background; the floor fades into it |
| Floor (table) | `#E2D9CC` | 1.16 (on purpose) | Matte surface that catches shadows |
| Owner 1 (blue) | `#3F6FE0` | 3.82 | First variable, e.g. `s1` |
| Owner 2 (green) | `#2A8C5C` | 3.48 | Second variable, e.g. `s2` |
| Owner 3 (purple) | `#7C5BD6` | 4.03 | Third variable |
| Owner 4 (teal) | `#1A8494` | 3.65 | Fourth variable |
| Owner 5 (pink) | `#C44A85` | 3.73 | Fifth variable |
| Neutral (bases, joints) | `#6E747E` | 3.90 | Machine parts that belong to no variable |
| Value body | `#E57A1F`, emissive | 2.44 | The value; glows (bloom) |
| Value straps | The owner's colour | as the owner | Bands on the value: who owns it right now; they also give the value an edge at 3:1 or more against the backdrop |
| Ghost (moved or dropped) | `#CFC9C1`, opaque | 1.36 (on purpose) | An owner that can no longer be used; the HTML text says the same. Opaque, because see-through parts showed the joints inside each other (T001-16) |
| Error | `#D93D42` | 3.71 | Only for what the compiler rejects |

- Never hue alone: owners also differ by position and by the name in the HTML legend, and each
  owner's base carries a shape badge (owner 1 round, owner 2 square, owner 3 triangle…).
- Legend swatches in HTML use the same colours.
- Lit colours shift with shading, so contrast is also sampled from rendered frames (T001-16,
  2026-12-03, poster frame in Chrome on WebGPU and on WebGL2, same result; median of each colour's
  pixels against the median backdrop): owner 1 blue 6.32, owner 2 green 5.08, value body 1.97 (its
  straps carry its edge). In the native render the lightest 10 % of green pixels, the top of the palm
  in the key light, reach only 1.94.

### 7.3 Shapes
- Rounded everywhere: capsules for limbs, spheres for joints, wide cylinders for bases. No bare
  sharp boxes except the value, which has straps and a lid line.
- Scale: one Bevy unit is about a hand; a robot arm stands about 1.5 units, the value is 0.5.
- Robot arm (an owner): neutral base with the owner's shape badge, a lower arm leaning 20° outward,
  an elbow, an upper arm leaning 24° back in, and a flat palm that stays level over the base; limbs in
  the owner's colour, joints neutral. Straight arms read as posts; the bent elbow makes it an arm. The
  arm moves: it reaches, holds and lets go.
- Built from Bevy primitives (`Capsule3d`, `Sphere`, `Cylinder`, `Cuboid`, `Torus`, `Cone`). glTF
  models only when a primitive build cannot carry the idea; they need `bevy_gltf` and a recorded
  size cost.

### 7.4 Materials (`StandardMaterial`)
| Recipe | Settings | For |
|---|---|---|
| Toy plastic | `metallic` 0, `perceptual_roughness` 0.5, `clearcoat` 0.6, `clearcoat_perceptual_roughness` 0.25 | Arms, bases, badges |
| Value | Toy plastic plus `emissive` = body colour × 1 (linear); emissive ignores exposure, so this alone makes it the brightest object | The value; bloom picks it up |
| Matte | `perceptual_roughness` 0.95, no clearcoat | Floor |
| Ghost | Toy plastic in the ghost colour, opaque; the colour change is eased (`SineInOut`) | Moved-from or dropped owners |

### 7.5 Light rig
| Light | Bevy | Values (tuned in T001-16 from rendered frames) |
|---|---|---|
| Key | `DirectionalLight`, shadows on, from front-left above | `srgb(1.0, 0.95, 0.88)`, 2,400 lux, from (−2, 7, 3.5) toward the origin |
| Rim | `PointLight`, no shadows, from behind (not a second `DirectionalLight`: see below) | `srgb(0.86, 0.91, 1.0)`, 900 lux at the middle of the table (intensity = lux × 4π × distance²), at (9, 24, −36), range 120; outlines shapes against the backdrop |
| Fill | `AmbientLight` on the camera | `srgb(0.96, 0.94, 1.0)`, brightness 450, keeps shadows from going black |

The camera keeps Bevy's default exposure (EV100 9.7). The first values (6,000 and 2,500 lux) turned
every colour pastel and the floor white; at these values the lit floor comes out close to the
backdrop. Shadows use one cascade (the WebGL2 limit) with a maximum distance of 9 units, so they stay
sharp near the objects. A scene has exactly one directional light: on WebGL2 Bevy 0.20.1 draws only one
(`MAX_DIRECTIONAL_LIGHTS` is 1, `bevy_pbr` `render/light.rs`) and drops the others, not by spawn order.
With a directional rim, WebGL2 kept the rim (spawned second) and dropped the key: no shadows and a dark floor (found in the
T001-16 browser check). The rim is therefore a point light, placed far away so it lights the table
almost evenly. Soft shadows (`experimental_pbr_pcss`) were not tried in T001-16; shadows
are hard-edged.

### 7.6 Camera
- Perspective, vertical field of view about 35°, slightly above the table, looking down 15–20°. The
  ownership scene: camera at (0, 2.7, 5.3) looking at (0, 1.25, 0), 15° down.
- Frame the action in the middle 70 %; nothing important touches the edge.
- One slow push-in (5–8 % closer, `SineInOut`) during the key moment of a scene; no orbits, no
  shakes.

### 7.7 Post-processing
| Effect | Setting | Why |
|---|---|---|
| HDR | `Hdr` on the camera | Needed for bloom |
| Tonemapping | `Tonemapping::KhronosPbrNeutral` | Keeps base colours true; needs no lookup tables, so no size cost |
| Bloom | `Bloom::NATURAL` with intensity 0.12 | One glowing object |
| Fog | `DistanceFog`, backdrop colour, `FogFalloff::Linear` from 6 to 16 units | Floor melts into the backdrop: no horizon |
| Anti-aliasing | `Msaa::Sample4` | Clean edges on WebGL2 and WebGPU |

Not used: depth of field, motion blur, chromatic aberration (they hurt reading), and anything
that runs on WebGPU only (SSAO, atmosphere, auto exposure): a scene must look the same on WebGL2.

### 7.8 Motion rules
Every motion is a pure function of elapsed seconds, tested with injected time (`13` §3). Curves are
Bevy's `EaseFunction` (`Curve<f32>`, `sample_clamped`) or `EasingCurve::new(start, end, f)`.

| Principle | Rule | Curve |
|---|---|---|
| Timing | One idea per beat; a beat lasts 0.3–0.8 s; a whole idea 2–3 s; 0.15–0.25 s still between beats | — |
| Anticipation | Before a value travels, it dips and squashes a little | `BackIn` |
| Arcs | Things travel on arcs, never straight lines | Sine arc on height |
| Slow in, slow out | Travel eases at both ends | `CubicInOut` or `SmootherStep` |
| Overshoot and settle | Landing overshoots slightly, then settles | `BackOut` |
| Squash and stretch | At most 10 %, volume kept (x · y · z = 1) | Derived from vertical speed |
| Follow-through | The arm that lets go recoils a little, then rests | `ElasticOut`, small amplitude |
| Secondary action | When ownership changes, the value's glow pulses once (up to 1.8 × its resting glow; brighter washes the orange to white in the tonemapper) and its straps take the new owner's colour | `SineInOut` |
| Staging | Whatever is not acting dims or stays still; one thing moves at a time | — |
| Reduced motion | Beats become short cross-fades with no travel (spec 003, NFR-003) | — |

### 7.9 Bevy 0.20.1 features and WebGL2 (checked in the crate source, 2026-12-03)
| Feature | Cargo feature | WebGL2 | WebGPU | Used | Size cost |
|---|---|---|---|---|---|
| PBR materials (clearcoat, emissive) | `bevy_pbr` (have) | yes | yes | yes | 0 (already in) |
| HDR camera, bloom | `bevy_post_process` | yes (own WebGL path) | yes | yes | With `bevy_curve` and the T001-16 scene, Brotli: WebGL2 2,808,834 → 2,880,364 B (+71,530), WebGPU 2,328,803 → 2,407,443 B (+78,640), 2026-12-03; the features were not measured apart |
| Easing curves (`EaseFunction`) | `bevy_curve` | yes | yes | yes | in the row above |
| Directional lights | (have) | one only (`MAX_DIRECTIONAL_LIGHTS` is 1); the others are dropped, not by spawn order | up to 10 | one, the key; the rim is a `PointLight` | 0 |
| Tonemapping `KhronosPbrNeutral`, `AcesFitted` | (have) | yes | yes | `KhronosPbrNeutral` | 0 |
| Tonemapping `TonyMcMapface`, `AgX`, `BlenderFilmic` | `tonemapping_luts` (KTX2 + zstd) | yes | yes | no | not measured |
| Directional shadows, cascades | `bevy_light` (have) | yes | yes | yes | 0 |
| Soft shadows (PCSS) | `experimental_pbr_pcss` | not tried (T001-16) | yes | no | not measured |
| Distance fog | `bevy_pbr` (have) | yes | yes | yes | 0 |
| MSAA | `bevy_render` (have) | yes | yes | yes | 0 |
| SMAA, FXAA | `bevy_anti_alias` | not checked | yes | no (MSAA) | — |
| SSAO | `bevy_pbr` | no (needs storage textures) | yes | no | — |
| Atmosphere, auto exposure | `bevy_pbr`, `bevy_post_process` | no (needs compute) | yes | no | — |
| glTF models, animation clips | `bevy_gltf`, `bevy_animation` | yes | yes | not yet | not measured |

### 7.10 Do and don't
- Do: one glowing object; owners in the palette order; rounded shapes; a still frame that explains
  the idea on its own (the poster and the reduced-motion view).
- Don't: pure black or pure white, rainbow colour, text in the 3D scene, fast camera moves, more
  than one thing moving at once, effects that only WebGPU can draw.
