use crate::maths::{Point2, Vec2};

#[derive(Debug, Clone, Copy)]
pub struct Particle {
    pub position: Point2,
    pub velocity: Vec2,
    pub mass: f64,
}

impl Particle {
    pub fn new(position: Point2, velocity: Vec2, mass: f64) -> Self {
        Self {
            position,
            velocity,
            mass,
        }
    }

    pub fn step(&mut self, acceleration: Vec2, dt: f64) {
        self.velocity = self.velocity.add(acceleration.scale(dt));
        self.position.translate(self.velocity.scale(dt));
    }

    pub fn kinetic_energy(&self) -> f64 {
        let speed = self.velocity.magnitude();
        0.5 * self.mass * speed * speed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_particle_step_advances_position() {
        let mut p = Particle::new(Point2::new(0.0, 0.0), Vec2::zero(), 2.0);
        p.step(Vec2::new(2.0, 0.0), 1.0);
        assert!((p.position.x - 2.0).abs() < 1e-9);
        assert!((p.velocity.x - 2.0).abs() < 1e-9);
    }
}