use std::{
    path::Path,
    sync::mpsc::{Receiver, Sender},
};

use eframe::egui;
use egui_material_icons::icons;

use crate::{
    audio::{Audio, MediaType, encode_wav, load_audio, load_wav},
    dsp::{
        self, Filter,
        waves::{Shape, Wave, render},
    },
    ui::toasts::ErrorToast,
};

pub struct Settings {
    pub volume: f32,
    pub downscale: usize,
}
// type de retour du décodeur : (type d'audio, nom du fichier, contenu)
pub type FilePickerDecodedAudio = Result<(MediaType, String, Vec<u8>), String>;

#[derive(Clone)]
pub enum PendingAction {
    DeleteWaves,
    DeleteFile,
}

pub struct WaveApp {
    pub samples: Vec<f32>,
    pub processed: Vec<f32>,
    pub sample_rate: u32,
    pub audio: Audio,
    pub waves: Vec<Wave>,
    pub duration: f32,
    pub filters: Vec<Box<dyn Filter>>,
    pub reset_view: bool,
    pub settings_open: bool,
    pub settings: Settings,
    pub errors: Vec<ErrorToast>,
    pub filename: Option<String>,
    pub show_confirmation_modal: Option<PendingAction>,
    file_tx: Sender<FilePickerDecodedAudio>,
    file_rx: Receiver<FilePickerDecodedAudio>,
}

impl WaveApp {
    pub fn new() -> Self {
        let sample_rate = 48000; // fréquence d'échantillonnage
        let duration = 0.1;
        // création d'un signal à la main
        let waves = vec![Wave {
            shape: Shape::Sine,
            freq: 440.0,
            amplitude: 0.5,
        }];
        let samples: Vec<f32> = render(&waves, sample_rate, duration);
        // canaux pour ouvrir les fichiers (demandes asynchrones)
        let (file_tx, file_rx) = std::sync::mpsc::channel();
        WaveApp {
            samples: samples.clone(),
            processed: samples,
            sample_rate,
            audio: Audio::new(),
            waves,
            duration: 2.0,
            filters: Vec::new(),
            reset_view: false,
            settings_open: false,
            settings: Settings {
                volume: 0.5,
                downscale: 1000,
            },
            errors: Vec::new(),
            filename: None,
            show_confirmation_modal: None,
            file_tx,
            file_rx,
        }
    }

    /// applique les filtres au signal stocké dans `samples` et le met dans `processed`
    pub fn apply_filters(&mut self) {
        let mut output = self.samples.clone();
        let sample_rate = self.sample_rate as f32;

        // chacun des filtres s'applique l'un après l'autre
        for filter in self.filters.iter_mut() {
            filter.process(&mut output, sample_rate);
        }

        self.processed = output;
    }

    /// panneau graphique qui gère le choix des filtres
    fn filter_panel(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        ui.horizontal(|ui| {
            ui.label("Filtres :");
            let filters: Vec<Box<dyn Filter>> = vec![
                Box::new(dsp::gain::Gain::default()),
                Box::new(dsp::lowpass::LowPass::default()),
                Box::new(dsp::highpass::HighPass::default()),
                Box::new(dsp::distorsion::Distorsion::default()),
                Box::new(dsp::inversion::Inversion::default()),
                Box::new(dsp::echo::Echo::default()),
            ];

            for available_filter in filters {
                // chaque filtre a son bouton avec son nom
                if ui.button(available_filter.name()).clicked() {
                    self.filters.push(available_filter);
                    changed = true;
                }
            }
        });

        let count = self.filters.len();
        let mut swap = None;
        let mut remove = None;

        for (i, filter) in self.filters.iter_mut().enumerate() {
            // on crée une tuile pour chaque filtre
            ui.push_id(i, |ui| {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(format!("{}. {}", i + 1, filter.name()));
                        // bouton pour monter le filtre (l'échanger avec le précédent)
                        if ui.add_enabled(i > 0, egui::Button::new("^")).clicked() {
                            swap = Some((i, i - 1));
                        }
                        // bouton pour descendre le filtre (échange avec le suivant)
                        if ui
                            .add_enabled(i + 1 < count, egui::Button::new("v"))
                            .clicked()
                        {
                            swap = Some((i, i + 1));
                        }
                        // Bouton pour retirer un filtre
                        if ui.button("Retirer").clicked() {
                            remove = Some(i);
                        }
                    });

                    for (label, value, range) in filter.params() {
                        // Compression qui ajoute les curseurs pour chaque filtre, et qui écoute le changement
                        // si on a un changement dans un filtre, alors `changed` devient vrai
                        changed |= ui
                            .add(egui::Slider::new(value, range).text(label))
                            .changed();
                    }
                });
            });
        }

        // mécanique d'échange
        if let Some((a, b)) = swap {
            self.filters.swap(a, b);
            changed = true;
        }

        // mécanique de suppression
        if let Some(i) = remove {
            self.filters.remove(i);
            changed = true;
        }

        changed
    }

    pub fn open_file(&mut self, ctx: &egui::Context) -> Result<(), Box<dyn std::error::Error>> {
        // La manière dont Rust gère la mémoire nous oblige à cloner ces variables
        // https://doc.rust-lang.org/book/ch04-00-understanding-ownership.html
        // En réalité, on clone juste des points (`Arc`), donc c'est très léger
        let tx = self.file_tx.clone();
        let ctx = ctx.clone();

        // tâche asynchrone pour demander à l'utilisateur de choisir un fichier
        let task = async move {
            let Some(file) = rfd::AsyncFileDialog::new()
                .add_filter("Audio Files", &["wav", "mp3", "flac", "ogg", "aac"])
                .pick_file()
                .await
            else {
                // annulation de l'utilisateur
                return;
            };
            let filename = file.file_name();
            let ext = Path::new(&filename)
                .extension()
                .and_then(|s| s.to_str())
                .map(|s| s.to_lowercase());

            let Some(media_type) = (match ext.as_deref() {
                Some("wav") => Some(MediaType::WAV),
                Some("mp3" | "flac" | "ogg" | "aac") => Some(MediaType::ValidAudio),
                Some(other) => {
                    // Extension non supportée ou absente
                    let _ = tx.send(Err(format!("Format non supporté : .{other}")));
                    ctx.request_repaint();
                    return;
                }
                None => {
                    // Pas d'extension
                    let _ = tx.send(Err("Pas d'extension sur le fichier".to_string()));
                    ctx.request_repaint();
                    return;
                }
            }) else {
                return;
            };

            let bytes = file.read().await;
            // envoi des données du fichier par le canal (en tant que bytes)
            let _ = tx.send(Ok((media_type, filename, bytes)));
            ctx.request_repaint();
        };

        // si c'est pour le web, on fait générer la tâche par wasm
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(task);

        // sinon pollster s'en occupe (crates.io/crates/pollster)
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(move || pollster::block_on(task));

        // reset la view pour bien voir l'onde du nouveau fichier
        self.reset_view = true;

        Ok(())
    }

    pub fn export_wav(&mut self) {
        if self.processed.is_empty() {
            self.push_error("Aucun audio à exporter".to_string());
            return;
        }

        let bytes = match encode_wav(&self.processed, self.sample_rate) {
            Ok(bytes) => bytes,
            Err(err) => {
                self.push_error(format!("Erreur d'encodage WAV : {err}"));
                return;
            }
        };

        let task = async move {
            let Some(file) = rfd::AsyncFileDialog::new()
                .add_filter("Fichier WAV", &["wav"])
                .set_file_name("export.wav")
                .save_file()
                .await
            else {
                return;
            };
            let _ = file.write(&bytes).await;
        };

        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(task);

        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(move || pollster::block_on(task));
    }

    fn play(&mut self) {
        if let Err(err) = self.audio.play(self.processed.clone(), self.sample_rate) {
            self.push_error(format!("Lecture impossible : {err}"));
        }
    }
}

impl eframe::App for WaveApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // gestion des fichiers, s'active uniquement quand on envoie quelque chose dans l'envoyeur (`file_tx`)
        if let Ok(file_bytes) = self.file_rx.try_recv() {
            match file_bytes {
                Ok((media_type, filename, bytes)) => {
                    let method = match media_type {
                        MediaType::WAV => load_wav,
                        MediaType::ValidAudio => load_audio,
                    };
                    match method(&bytes) {
                        Ok(wav) => {
                            // si on arrive à charger le son du fichier, on stoppe l'ancien audio,
                            // on parse les samples et on applique directement les filtres
                            self.audio.stop();
                            (self.samples, self.sample_rate) = wav;
                            self.apply_filters();
                            self.filename = Some(filename);
                        }
                        Err(err) => {
                            self.push_error(format!("Fichier invalide : {err}"));
                        }
                    }
                }
                Err(err) => {
                    self.push_error(format!("Erreur lors du décodage du fichier : {err}"));
                }
            }
        }

        // panneau de paramètres
        self.settings_panel(ui);

        egui::Frame::central_panel(ui.style()).show(ui, |ui| {
            // gestion des inputs clavier
            let space = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Space));
            if space {
                if self.audio.is_playing() {
                    self.audio.stop();
                } else {
                    self.play();
                }
            }
            // boutons de suivi audio de la piste (lecture, stop, chargement du fichier audio) + bouton de paramètres
            ui.horizontal(|ui| {
                if ui
                    .button((icons::ICON_PLAY_ARROW.outlined(), "Lecture"))
                    .clicked()
                {
                    self.play();
                }
                if ui.button((icons::ICON_STOP.outlined(), "Stop")).clicked() {
                    self.audio.stop();
                }
                
                // test d'erreur
                // if ui.button(icons::ICON_ERROR).clicked() {
                //     self.push_error("Test erreur");
                // }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(icons::ICON_SETTINGS.outlined()).clicked() {
                        self.settings_open = !self.settings_open;
                    }
                });
            });

            ui.separator();

            if self.source_panel(ui) {
                self.audio.stop();
                self.sample_rate = 48_000;
                self.samples = render(&self.waves, self.sample_rate, self.duration);
                self.apply_filters();
            }

            ui.separator();

            // panneau de filtres + application des filtres si changement
            if self.filter_panel(ui) {
                self.apply_filters();
                self.audio.stop();
            }

            ui.separator();

            // fait bouger la ligne pendant la lecture
            if self.audio.has_stream() {
                ui.ctx().request_repaint();
            }

            // arrête la ligne quand la lecture est finie
            if !self.audio.is_playing() {
                self.audio.stop();
            }

            self.plot_view(ui);
        });

        self.show_errors(ui.ctx());
        self.confirmation_modal(ui);
    }
}
