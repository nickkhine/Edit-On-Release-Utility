#![windows_subsystem = "windows"]

#[cfg(not(windows))]
compile_error!("Edit On Release Trainer only supports Windows.");

mod app;
mod audio;
mod binding;
mod config;
mod input;
mod shared;
mod win;

use std::sync::Arc;

use audio::Audio;
use config::Config;
use shared::Shared;

pub const APP_NAME: &str = "Edit On Release Trainer";

fn main() -> eframe::Result {
    if win::already_running() {
        win::show_message(&format!("{APP_NAME} is already running."));
        return Ok(());
    }

    let config = Config::load();
    let audio = Audio::start(config.volume);
    let shared = Arc::new(Shared::new(audio, &config));

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([360.0, 290.0])
            .with_resizable(false)
            .with_maximize_button(false)
            .with_icon(
                eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
                    .expect("embedded icon is a valid PNG"),
            ),
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| {
            shared.set_repaint_context(cc.egui_ctx.clone());
            // Raw input registration is per-process and the last registration wins. winit registers
            // its own foreground-only target when eframe creates the event loop, so ours must happen
            // afterwards (i.e. here) or the trainer stops hearing input whenever Fortnite has focus.
            input::spawn(shared.clone());
            Ok(Box::new(app::TrainerApp::new(shared, config)))
        }),
    )
}
