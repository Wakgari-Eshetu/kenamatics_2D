mod maths;
mod position;
mod render;

use maths::{Point2, Vec2};
use position::Particle;
use render::draw_frame;

fn main() {
    let gravity = Vec2::new(0.0, -9.81);
    let dt = 0.1;
    let max_x = 12.0;
    let max_y = 12.0;

    let mut projectile = Particle::new(Point2::new(0.0, 10.0), Vec2::new(6.0, 2.0), 1.5);

    println!(
        "t=0.0s | pos=({:.2}, {:.2}) | KE={:.2}J",
        projectile.position.x,
        projectile.position.y,
        projectile.kinetic_energy()
    );
    draw_frame(projectile.position, max_x, max_y);

    for step_idx in 1..=10 {
        projectile.step(gravity, dt);
        let t = (step_idx as f64) * dt;
        println!(
            "t={:.1}s | pos=({:.2}, {:.2}) | vel=({:.2}, {:.2}) | KE={:.2}J",
            t,
            projectile.position.x,
            projectile.position.y,
            projectile.velocity.x,
            projectile.velocity.y,
            projectile.kinetic_energy()
        );
        draw_frame(projectile.position, max_x, max_y);
    }
}