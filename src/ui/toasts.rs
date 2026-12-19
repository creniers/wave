use std::time::Duration;
use web_time::Instant;

use eframe::egui;

use crate::app::WaveApp;

pub struct ErrorToast {
    message: String,
    expires_at: Instant,
}

impl WaveApp {
    pub fn push_error(&mut self, msg: impl Into<String>) {
        self.errors.push(ErrorToast {
            message: msg.into(),
            expires_at: Instant::now() + Duration::from_secs(5),
        });
    }

    pub fn show_errors(&mut self, ctx: &egui::Context) {
        // Supprimer les erreurs expirées
        let now = Instant::now();
        self.errors.retain(|e| e.expires_at > now);

        if self.errors.is_empty() {
            return;
        }

        // Demander à egui de redessiner pour que la notification disparaisse à temps
        ctx.request_repaint_after(Duration::from_millis(200));

        egui::Area::new(egui::Id::unique("error_toasts"))
            .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-16.0, 16.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                for err in &self.errors {
                    egui::Frame::new()
                        .fill(egui::Color32::from_rgb(160, 35, 35))
                        .inner_margin(10.0)
                        .corner_radius(10.0)
                        .show(ui, |ui| {
                            ui.set_min_width(240.0);
                            ui.colored_label(egui::Color32::WHITE, &err.message);
                        });
                    ui.add_space(6.0);
                }
            });
    }
}
