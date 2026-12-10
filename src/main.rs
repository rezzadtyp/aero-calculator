mod app;
mod engine;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        "Calculator",
        options,
        Box::new(|_creation_context| Ok(Box::new(app::CalculatorApp::default()))),
    )
}
