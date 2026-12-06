use std::sync::Arc;
use std::sync::atomic::Ordering;

use eframe::egui::{self, Align, Color32, Layout, RichText};

use crate::audio::Sound;
use crate::config::Config;
use crate::shared::{Shared, Target};

const ACTIVE_GREEN: Color32 = Color32::from_rgb(70, 200, 100);

pub struct TrainerApp {
    shared: Arc<Shared>,
    volume: u32,
    saved: Config,
}

impl TrainerApp {
    pub fn new(shared: Arc<Shared>, config: Config) -> Self {
        Self {
            shared,
            volume: config.volume,
            saved: config,
        }
    }

    fn binding_button(&self, ui: &mut egui::Ui, target: Target, label: String, capturing: bool) {
        let text = if capturing {
            "Press a key... (Esc to cancel)".to_owned()
        } else {
            label
        };
        let response = ui.add(egui::Button::new(text).min_size(egui::vec2(190.0, 0.0)));
        if response.clicked() {
            if capturing {
                self.shared.cancel_capture();
            } else {
                self.shared.begin_capture(target);
            }
        }
        // Otherwise binding Space/Enter would also "click" the focused button and restart capture.
        response.surrender_focus();
    }

    /// Persists settings once they settle, including bindings changed from the input thread.
    fn save_if_changed(&mut self, ctx: &egui::Context) {
        let bindings = self.shared.bindings();
        let current = Config {
            volume: self.volume,
            edit_binding: bindings.edit,
            toggle_binding: bindings.toggle,
        };
        if current != self.saved && !ctx.input(|i| i.pointer.any_down()) {
            current.save();
            self.saved = current;
        }
    }
}

impl eframe::App for TrainerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let bindings = self.shared.bindings();
        let enabled = self.shared.is_enabled();

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                let (status, color) = if enabled {
                    ("ACTIVE", ACTIVE_GREEN)
                } else {
                    ("PAUSED", Color32::GRAY)
                };
                ui.label(RichText::new(status).size(22.0).strong().color(color));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .button(if enabled { "Pause" } else { "Resume" })
                        .clicked()
                    {
                        self.shared.toggle_enabled();
                    }
                });
            });
            ui.weak(format!(
                "Press {} anywhere (even in-game) to pause or resume.",
                bindings.toggle.label()
            ));

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);

            egui::Grid::new("settings")
                .num_columns(2)
                .spacing([12.0, 10.0])
                .show(ui, |ui| {
                    ui.label("Edit key");
                    self.binding_button(
                        ui,
                        Target::Edit,
                        bindings.edit.label(),
                        bindings.capturing == Some(Target::Edit),
                    );
                    ui.end_row();

                    ui.label("Pause hotkey");
                    self.binding_button(
                        ui,
                        Target::Toggle,
                        bindings.toggle.label(),
                        bindings.capturing == Some(Target::Toggle),
                    );
                    ui.end_row();

                    ui.label("Volume");
                    ui.horizontal(|ui| {
                        let slider =
                            ui.add(egui::Slider::new(&mut self.volume, 0..=100).suffix("%"));
                        if slider.changed() {
                            self.shared.audio.set_volume(self.volume);
                        }
                        let test = ui.button("Test");
                        if slider.drag_stopped() || test.clicked() {
                            self.shared.audio.play(Sound::Mistake);
                        }
                    });
                    ui.end_row();
                });

            ui.add_space(4.0);
            ui.separator();
            ui.horizontal(|ui| {
                let mistakes = self.shared.mistakes.load(Ordering::Relaxed);
                ui.label(format!("Mistakes this session: {mistakes}"));
                if ui.small_button("Reset").clicked() {
                    self.shared.mistakes.store(0, Ordering::Relaxed);
                }
            });
        });

        self.save_if_changed(ctx);
    }
}
