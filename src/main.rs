mod downloader;
mod history;
mod ui;
mod utils;

use libadwaita::prelude::*;

fn main() {
    let _ = libadwaita::init();

    let app = libadwaita::Application::builder()
        .application_id("com.example.YtGtk")
        .build();

    app.connect_activate(ui::build_main_window);
    app.run();
}
