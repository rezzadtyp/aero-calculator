mod app;
mod engine;
mod ui;

fn main() -> Result<(), slint::PlatformError> {
    ui::run()
}
