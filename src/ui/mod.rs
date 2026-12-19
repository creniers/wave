use eframe::egui::{self, Color32, Ui};
use egui_material_icons::icons;

pub mod modal;
pub mod plot;
pub mod toasts;

use crate::{
    app::{PendingAction, WaveApp},
    dsp::waves::{Shape, Wave},
};

/// limite le nombre de points tracés. renvoie le min/max de chaque bucket
pub fn downsample(samples: &[f32], buckets: usize) -> Vec<(f32, f32)> {
    let bucket_size = samples.len().div_ceil(buckets).max(1);
    samples
        .chunks(bucket_size)
        .map(|block| {
            let min = block.iter().copied().fold(f32::INFINITY, f32::min);
            let max = block.iter().copied().fold(f32::NEG_INFINITY, f32::max);
            (min, max)
        })
        .collect()
}

// choisit la palette de couleur pour les ondes
fn palette(i: usize) -> Color32 {
    let colors = [
        Color32::from_rgb(239, 71, 111),  // Rose
        Color32::from_rgb(255, 146, 76),  // Orange
        Color32::from_rgb(255, 209, 102), // Jaune
        Color32::from_rgb(6, 214, 160),   // Turquoise
        Color32::from_rgb(17, 138, 178),  // Bleu
        Color32::from_rgb(7, 59, 76),     // Bleu foncé
        Color32::from_rgb(114, 70, 161),  // Violet
        Color32::from_rgb(190, 75, 219),  // Mauve
        Color32::from_rgb(255, 105, 180), // Hot pink
        Color32::from_rgb(76, 175, 80),   // Vert
        Color32::from_rgb(139, 195, 74),  // Vert clair
        Color32::from_rgb(0, 150, 136),   // Teal
        Color32::from_rgb(3, 169, 244),   // Cyan
        Color32::from_rgb(63, 81, 181),   // Indigo
        Color32::from_rgb(156, 39, 176),  // Violet foncé
        Color32::from_rgb(233, 30, 99),   // Magenta
        Color32::from_rgb(244, 67, 54),   // Rouge
        Color32::from_rgb(255, 112, 67),  // Corail
        Color32::from_rgb(121, 85, 72),   // Marron
        Color32::from_rgb(158, 158, 158), // Gris
        Color32::from_rgb(96, 125, 139),  // Bleu gris
        Color32::from_rgb(205, 220, 57),  // Lime
        Color32::from_rgb(0, 188, 212),   // Cyan clair
        Color32::from_rgb(103, 58, 183),  // Violet
    ];

    colors[i % colors.len()]
}

impl WaveApp {
    pub fn settings_panel(&mut self, ui: &mut Ui) {
        egui::Panel::left("settings_panel")
            .default_size(200.)
            .resizable(false)
            .show_collapsible(ui, &mut self.settings_open, |ui| {
                ui.heading("Paramètres");
                ui.separator();
                ui.add(egui::Slider::new(&mut self.settings.volume, 0.0..=1.0).text("Volume"));
                ui.add(
                    egui::Slider::new(&mut self.settings.downscale, 100..=100000).text("Échelle"),
                );
                ui.label("L'échelle est le nombre de points utilisés pour dessiner le graphe. Réduire ce paramètre si votre ordinateur est lent");
            });
    }

    pub fn source_panel(&mut self, ui: &mut Ui) -> bool {
        ui.horizontal(|ui| {
            if ui
                .button((icons::ICON_FILE_EXPORT.outlined(), "Exporter en WAV"))
                .clicked()
            {
                self.export_wav();
            }

            if ui
                .button((
                    icons::ICON_UPLOAD_FILE.outlined(),
                    "Charger un fichier audio",
                ))
                .clicked()
            {
                self.show_confirmation_modal = Some(PendingAction::DeleteWaves);
            }

            if let Some(name) = self.filename.clone() {
                ui.label(format!("Fichier audio : {}", name));
            }
        });

        let mut changed = false;
        let mut remove = None;

        for (i, osc) in self.waves.iter_mut().enumerate() {
            ui.push_id(i, |ui| {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.colored_label(palette(i), "●");

                        egui::ComboBox::from_id_salt("shape")
                            .selected_text(osc.shape.name())
                            .show_ui(ui, |ui| {
                                for shape in Shape::ALL {
                                    changed |= ui
                                        .selectable_value(&mut osc.shape, shape, shape.name())
                                        .changed();
                                }
                            });

                        if ui.button("Retirer").clicked() {
                            remove = Some(i);
                        }
                    });

                    changed |= ui
                        .add(
                            egui::Slider::new(&mut osc.freq, 20.0..=5000.0)
                                .logarithmic(true)
                                .suffix(" Hz"),
                        )
                        .changed();
                });
            });
        }

        if let Some(i) = remove {
            self.waves.remove(i);
            changed = true;
        }
        if ui.button("+ Ajouter une onde").clicked() {
            if self.filename.is_some() {
                self.show_confirmation_modal = Some(PendingAction::DeleteFile);
            } else {
                self.waves.push(Wave {
                    shape: Shape::Sine,
                    freq: 440.,
                    amplitude: 0.5,
                });
                changed = true;
            }
        }

        changed
    }
}
