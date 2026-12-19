use eframe::egui::{self, Ui};

use crate::{
    app::{PendingAction, WaveApp},
    dsp::waves::{Shape, Wave, render},
};

impl WaveApp {
    pub fn confirmation_modal(&mut self, ui: &mut Ui) {
        if let Some(action) = self.show_confirmation_modal.clone() {
            let modal =
                egui::Modal::new(egui::Id::unique("confirm_clear_other_elements")).show(ui, |ui| {
                    ui.set_width(300.0);
                    ui.heading("Confirmation");
                    ui.label("Voulez-vous remplacer le contenu actuel par le nouveau ? Vous pourriez perdre des données");
                    ui.add_space(12.0);

                    ui.horizontal(|ui| {
                        if ui.button("Annuler").clicked() {
                            self.show_confirmation_modal = None;
                        }

                        let confirm_btn = egui::Button::new("Confirmer")
                            .fill(egui::Color32::from_rgb(180, 40, 40));

                        if ui.add(confirm_btn).clicked() {
                            match action {
                                PendingAction::DeleteWaves => {
                                    self.waves.clear();
                                    self.samples.clear();
                                    let _ = self.open_file(ui.ctx());
                                },
                                PendingAction::DeleteFile => {
                                    self.filename = None;
                                    self.waves.push(Wave {
                                        shape: Shape::Sine,
                                        freq: 440.,
                                        amplitude: 0.5,
                                    });
                                    self.sample_rate = 48_000;
                                    self.samples = render(
                                        &self.waves,
                                        self.sample_rate,
                                        self.duration,
                                    );
                                },
                            }
                            // on enlève tous les filtres, on actualise
                            self.filters.clear();
                            self.apply_filters();
                            self.show_confirmation_modal = None;
                        }
                    });
                });

            if modal.should_close() {
                self.show_confirmation_modal = None;
            }
        }
    }
}
