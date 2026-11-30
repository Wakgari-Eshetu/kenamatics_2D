# Kinematics 2D (`kinematics_2d`)

Part 1 of a Rust learning series modeling 2D geometry, discrete-time projectile kinematics, and a native interactive GUI dashboard in Rust.

## Problem Statement

Learning Rust works best when core domain logic is separated from presentation and tested independently, rather than buried inside one large `main.rs` file or tied to external scripting languages.

`kinematics_2d` addresses this by:
- Separating 2D spatial/vector math (`math2d`) from particle state and time-step integration (`particle`)
- Using semi-implicit Euler stepping (`v = v + a * dt`, `p = p + v * dt`) and kinetic energy calculations (`KE = 0.5 * m * |v|^2`)
- Pairing a clean, testable physics core with an interactive native GUI dashboard (`app`) built with `eframe` / `egui`

## Project Structure

```text
kinematics_2d/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs        # Launches the eframe native window
    ├── math2d.rs      # Vec2 and Point2 types + geometry/vector operations & tests
    ├── particle.rs    # Particle state, Euler time-stepping, kinetic energy & tests
    └── app.rs         # Interactive dashboard: sliders, playback controls, 2D plot & telemetry
