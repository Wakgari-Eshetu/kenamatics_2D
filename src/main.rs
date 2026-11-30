mod render;
mod maths;
mod position;

use render::KinematicsApp;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([960.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Kinematics 2D — Rust Interactive Dashboard",
        options,
        Box::new(|_cc| Ok(Box::new(KinematicsApp::default()))),
    )
}