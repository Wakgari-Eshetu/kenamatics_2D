# Kinematics 2D (`kinematics_2d`)

Part 1 of a Rust learning series built using **Rust Book Chapters 1–5** (variables, control flow, ownership/borrowing, slices, structs, and methods—prior to enums, pattern matching, collections, and file/CLI I/O).

## Problem Statement

When learning Rust up through Chapter 5, many practice snippets are too small to show how types and methods work together, while full CLI or file-based tools require features from later chapters (`Option`/`Result`, `Vec`, modules, and I/O crates).

`kinematics_2d` solves this by modeling a discrete-time 2D motion simulation entirely in memory:
- Separating **locations** (`Point2`) from **directions/rates of change** (`Vec2`)
- Grouping physical state and behavior inside `Particle`
- Enforcing mutation vs. read-only access through `&mut self` and `&self`
- Verifying core math and step behavior with built-in unit tests (`#[test]`)

## Domain Design

- **`Vec2`**: Represents 2D displacement, velocity, or acceleration `(x, y)` with `add`, `scale`, `dot`, and `magnitude`.
- **`Point2`**: Represents a 2D position `(x, y)` with in-place `translate(&mut self, delta)` and `distance_to(&self, other)`.
- **`Particle`**: Combines `position`, `velocity`, and `mass`, advancing state via discrete time steps (`step(&mut self, acceleration, dt)`) and computing `kinetic_energy(&self)`.

## Key Rust Concepts Used (Chapters 1–5)

- **Structs & `impl` blocks**: Associated constructors (`new`, `zero`), read-only methods (`&self`), and mutating methods (`&mut self`).
- **`Copy` vs. Move semantics**: Small `f64` structs (`Vec2`, `Point2`, `Particle`) derive `Copy` so math expressions remain ergonomic without unintended moves.
- **Unit testing**: `#[cfg(test)]` tests check vector math, point distance, and time-step updates.

## Usage

Run the simulation:

```bash
cargo run

kinematics_2d/
├── Cargo.toml
└── src/
    ├── main.rs        # Simulation loop, constants, and entry point
    ├── math2d.rs      # Vec2 and Point2 types + geometry/vector operations
    ├── particle.rs    # Particle state + semi-implicit Euler stepping + KE
    └── render.rs      # Fixed-size [[char; GRID_W]; GRID_H] terminal grid renderer
    