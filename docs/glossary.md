# Glossary

| Term | Meaning |
|---|---|
| AC-NNN-n | Acceptance criterion n of spec NNN |
| TNNN-nn | Task nn of spec NNN |
| FR / NFR | Functional / non-functional requirement |
| ADR | Architecture decision record |
| FSRS | Free Spaced Repetition Scheduler: computes when a missed question is due again |
| Scene vocabulary | The fixed set of 3D metaphors for Rust ideas (`docs/05` §10) |
| Learning mode | Rules that keep the builder learning: By-hand tasks, "Rust you just met" notes (constitution P10) |
| By hand | A task the builder writes personally; the agent only reviews |
| Cap | A Cloud Run max-instance limit or per-user daily limit that bounds cost |
| ECS | Entity Component System, Bevy's model: entities are IDs, components are plain data on them, systems are functions that query components |
| Plugin (Bevy) | A struct that adds systems and resources to an `App`; scenes are plugins (`CubeScenePlugin`) |
| Value crate | The cube that stands for a Rust value in a scene (`scenes::ownership::ValueCrate`, `docs/05` §10) |
| Renderer | The browser graphics API a scene module is built for: `webgpu` or `webgl2`; one module each |
| Arm | A robot arm that stands for a variable and holds a value crate (`scenes::ownership::Arm`) |
