use crate::math2d::{Point2, Vec2};
use crate::particle::Particle;
use eframe::egui;

pub struct KinematicsApp {
    // Adjustable parameters
    v0: f64,
    angle_deg: f64,
    y0: f64,
    gravity: f64,
    dt: f64,
    mass: f64,

    // Simulation state
    particle: Particle,
    time: f64,
    running: bool,
    trail: Vec<Point2>,
}

impl Default for KinematicsApp {
    fn default() -> Self {
        let mut app = Self {
            v0: 11.7,
            angle_deg: 18.4,
            y0: 10.0,
            gravity: 9.81,
            dt: 0.1,
            mass: 1.5,
            particle: Particle::new(Point2::new(0.0, 10.0), Vec2::zero(), 1.5),
            time: 0.0,
            running: false,
            trail: Vec::new(),
        };
        app.reset_simulation();
        app
    }
}

impl KinematicsApp {
    fn reset_simulation(&mut self) {
        let rad = self.angle_deg.to_radians();
        let vx = self.v0 * rad.cos();
        let vy = self.v0 * rad.sin();
        self.particle = Particle::new(
            Point2::new(0.0, self.y0),
            Vec2::new(vx, vy),
            self.mass,
        );
        self.time = 0.0;
        self.trail.clear();
        self.trail.push(self.particle.position);
    }

    fn step_once(&mut self) {
        let accel = Vec2::new(0.0, -self.gravity);
        self.particle.step(accel, self.dt);
        self.time += self.dt;
        self.trail.push(self.particle.position);

        // Stop automatically if projectile hits ground (y < 0)
        if self.particle.position.y <= 0.0 && self.time > 0.0 {
            self.running = false;
        }
    }
}

impl eframe::App for KinematicsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.running {
            self.step_once();
            ctx.request_repaint();
        }

        // Left sidebar: interactive parameter controls
        egui::SidePanel::left("controls_panel")
            .resizable(false)
            .default_width(260.0)
            .show(ctx, |ui| {
                ui.heading("Kinematics 2D Controls");
                ui.separator();

                let mut changed = false;
                changed |= ui
                    .add(egui::Slider::new(&mut self.v0, 1.0..=30.0).text("Speed v0 (m/s)"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut self.angle_deg, -45.0..=85.0).text("Angle (deg)"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut self.y0, 0.0..=25.0).text("Height y0 (m)"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut self.gravity, 1.0..=20.0).text("Gravity (m/s²)"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut self.dt, 0.01..=0.5).text("Time step dt (s)"))
                    .changed();
                changed |= ui
                    .add(egui::Slider::new(&mut self.mass, 0.5..=10.0).text("Mass (kg)"))
                    .changed();

                if changed {
                    self.running = false;
                    self.reset_simulation();
                }

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let label = if self.running { "Pause" } else { "Play" };
                    if ui.button(label).clicked() {
                        self.running = !self.running;
                    }
                    if ui.button("Step").clicked() {
                        self.running = false;
                        self.step_once();
                    }
                    if ui.button("Reset").clicked() {
                        self.running = false;
                        self.reset_simulation();
                    }
                });

                ui.add_space(16.0);
                ui.separator();
                ui.heading("Live Telemetry");
                ui.label(format!("Time (t): {:.2} s", self.time));
                ui.label(format!(
                    "Position: ({:.2}, {:.2}) m",
                    self.particle.position.x, self.particle.position.y
                ));
                ui.label(format!(
                    "Velocity: ({:.2}, {:.2}) m/s",
                    self.particle.velocity.x, self.particle.velocity.y
                ));
                ui.label(format!(
                    "Kinetic Energy: {:.2} J",
                    self.particle.kinetic_energy()
                ));
            });

        // Main canvas: 2D trajectory visualization
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Semi-Implicit Euler 2D Trajectory");

            let available = ui.available_size();
            let (response, painter) =
                ui.allocate_painter(available, egui::Sense::hover());
            let rect = response.rect;

            // Background and border
            painter.rect_filled(rect, 6.0, egui::Color32::from_rgb(20, 24, 32));
            painter.rect_stroke(
                rect,
                6.0,
                egui::Stroke::new(1.0, egui::Color32::from_gray(70)),
                egui::StrokeKind::Inside,
            );

            // World-to-screen mapping (x: 0..35m, y: 0..30m)
            let max_x = 35.0_f32;
            let max_y = 30.0_f32;
            let pad = 24.0_f32;
            let plot_w = (rect.width() - 2.0 * pad).max(1.0);
            let plot_h = (rect.height() - 2.0 * pad).max(1.0);

            let to_screen = |p: Point2| -> egui::Pos2 {
                let sx = rect.left() + pad + ((p.x as f32 / max_x) * plot_w);
                let sy = rect.bottom() - pad - ((p.y as f32 / max_y) * plot_h);
                egui::pos2(sx, sy)
            };

            // Ground line (y = 0)
            let ground_y = rect.bottom() - pad;
            painter.line_segment(
                [
                    egui::pos2(rect.left() + pad, ground_y),
                    egui::pos2(rect.right() - pad, ground_y),
                ],
                egui::Stroke::new(1.5, egui::Color32::from_rgb(90, 110, 130)),
            );

            // Trajectory path & step markers
            if self.trail.len() >= 2 {
                let screen_pts: Vec<egui::Pos2> =
                    self.trail.iter().map(|&pt| to_screen(pt)).collect();
                painter.add(egui::Shape::line(
                    screen_pts.clone(),
                    egui::Stroke::new(2.0, egui::Color32::from_rgb(76, 175, 240)),
                ));
                for pt in &screen_pts {
                    painter.circle_filled(*pt, 2.5, egui::Color32::from_rgb(140, 210, 255));
                }
            }

            // Current particle position
            let current_pos = to_screen(self.particle.position);
            painter.circle_filled(current_pos, 6.0, egui::Color32::from_rgb(255, 110, 80));
        });
    }
}