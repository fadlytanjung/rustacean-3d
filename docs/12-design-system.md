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
| Value straps | `#7E3B0C` | 6.92 | Dark bands on the value, so its edge reaches 3:1 |
| Ghost (moved or dropped) | `#9E978E` at 40 % alpha | 2.39 (on purpose) | An owner that can no longer be used; the HTML text says the same |
| Error | `#D93D42` | 3.71 | Only for what the compiler rejects |

- Never hue alone: owners also differ by position and by the name in the HTML legend, and each
  owner's base carries a shape badge (owner 1 round, owner 2 square, owner 3 triangle…).
- Legend swatches in HTML use the same colours.
- Lit colours shift with shading; T001-16 samples screenshot pixels to confirm 3:1 holds.

### 7.3 Shapes
- Rounded everywhere: capsules for limbs, spheres for joints, wide cylinders for bases. No bare
  sharp boxes except the value, which has straps and a lid line.
- Scale: one Bevy unit is about a hand; a robot arm stands about 1.8 units, the value is 0.5.
- Robot arm (an owner): neutral base with the owner's shape badge, lower arm, elbow, upper arm and a
  flat palm, limbs in the owner's colour, joints neutral. The arm moves: it reaches, holds and lets go.
- Built from Bevy primitives (`Capsule3d`, `Sphere`, `Cylinder`, `Cuboid`, `Torus`, `Cone`). glTF
  models only when a primitive build cannot carry the idea; they need `bevy_gltf` and a recorded
  size cost.

### 7.4 Materials (`StandardMaterial`)
| Recipe | Settings | For |
|---|---|---|
| Toy plastic | `metallic` 0, `perceptual_roughness` 0.5, `clearcoat` 0.6, `clearcoat_perceptual_roughness` 0.25 | Arms, bases, badges |
| Value | Toy plastic plus `emissive` = body colour × 2 (linear) | The value; bloom picks it up |
| Matte | `perceptual_roughness` 0.95, no clearcoat | Floor |
| Ghost | Neutral ghost colour, `AlphaMode::Blend`, alpha 0.4, no clearcoat | Moved-from or dropped owners |

### 7.5 Light rig
| Light | Bevy | Start values (tuned in T001-16, final values recorded here) |
|---|---|---|
| Key | `DirectionalLight`, shadows on, from front-left above | Warm white, about 6,000 lux |
| Rim | `DirectionalLight`, no shadows, from behind | Cool white, about 2,500 lux, outlines shapes against the backdrop |
| Fill | `AmbientLight` on the camera | Soft lavender-white, keeps shadows from going black |

Shadows use cascades sized for a small table (`CascadeShadowConfigBuilder`, short maximum
distance) so they stay sharp near the objects. Soft shadows (`experimental_pbr_pcss`) only if
T001-16 shows they work on WebGL2.

### 7.6 Camera
- Perspective, vertical field of view about 35°, slightly above the table, looking down 15–20°.
- Frame the action in the middle 70 %; nothing important touches the edge.
- One slow push-in (5–8 % closer, `SineInOut`) during the key moment of a scene; no orbits, no
  shakes.

### 7.7 Post-processing
| Effect | Setting | Why |
|---|---|---|
| HDR | `Hdr` on the camera | Needed for bloom |
| Tonemapping | `Tonemapping::KhronosPbrNeutral` | Keeps base colours true; needs no lookup tables, so no size cost |
| Bloom | `Bloom::NATURAL`, intensity lowered until only the value glows | One glowing object |
| Fog | `DistanceFog`, backdrop colour, `FogFalloff::Linear` | Floor melts into the backdrop: no horizon |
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
| Secondary action | When ownership changes, the value's glow pulses once and its straps take the new owner's colour | `SineInOut` |
| Staging | Whatever is not acting dims or stays still; one thing moves at a time | — |
| Reduced motion | Beats become short cross-fades with no travel (spec 003, NFR-003) | — |

### 7.9 Bevy 0.20.1 features and WebGL2 (checked in the crate source, 2026-12-03)
| Feature | Cargo feature | WebGL2 | WebGPU | Used | Size cost |
|---|---|---|---|---|---|
| PBR materials (clearcoat, emissive) | `bevy_pbr` (have) | yes | yes | yes | 0 (already in) |
| HDR camera, bloom | `bevy_post_process` | yes (own WebGL path) | yes | yes | measured in T001-16 |
| Tonemapping `KhronosPbrNeutral`, `AcesFitted` | (have) | yes | yes | `KhronosPbrNeutral` | 0 |
| Tonemapping `TonyMcMapface`, `AgX`, `BlenderFilmic` | `tonemapping_luts` (KTX2 + zstd) | yes | yes | no | not measured |
| Directional shadows, cascades | `bevy_light` (have) | yes | yes | yes | 0 |
| Soft shadows (PCSS) | `experimental_pbr_pcss` | test in T001-16 | yes | if both | measured in T001-16 |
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
