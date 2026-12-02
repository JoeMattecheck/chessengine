mod board;
mod game;
mod moves;
mod ui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    eframe::run_native(
        "Rust Chess",
        options,
        Box::new(|_cc| Ok(Box::new(ui::ChessApp::new()))),
    )
}
