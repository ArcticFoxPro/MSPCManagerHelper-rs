#![windows_subsystem = "windows"]

mod features;
mod translator;
mod ui;
mod utils;

use windows_reactor::*;

fn main() -> Result<()> {
    let _bootstrap = windows_reactor::bootstrap::initialize()?;

    App::new()
        .title("MSPCManagerHelper Beta v0.3.0")
        .backdrop(Backdrop::Mica)
        .inner_size(960.0, 540.0)
        .render(ui::main_app::app)
}
