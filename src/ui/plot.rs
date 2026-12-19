use crate::{app::WaveApp, ui::downsample};

use eframe::egui::{Color32, Stroke, Ui};
use egui_plot::{Line, Plot, PlotPoints};

impl WaveApp {
    pub fn plot_view(&mut self, ui: &mut Ui) {
        let sample_rate = self.sample_rate as f64;
        let len = self.processed.len();

        let h = ui.available_height();

        let mut plot = Plot::new("wave")
            .height(h)
            .center_y_axis(true)
            .include_x(0.0)
            .include_x(len as f64 / sample_rate)
            .include_y(-1.0)
            .include_y(1.0);

        // redimensionne quand on charge un nouveau fichier
        if self.reset_view {
            plot = plot.reset();
            self.reset_view = false
        }

        plot.show(ui, |plot_ui| {
            // ligne de lecture
            let playhead = self
                .audio
                .has_stream()
                .then(|| self.audio.position() as f64 / self.sample_rate as f64);

            // portion visible
            let bounds = plot_ui.plot_bounds();
            let start = ((bounds.min()[0] * sample_rate).max(0.0) as usize).min(len);
            let end = ((bounds.max()[0] * sample_rate).max(0.0) as usize).clamp(start, len);

            // downsample : on calcule que ce que l'utilisateur voit
            let visible = &self.processed[start..end];
            let bucket_size = visible.len().div_ceil(self.settings.downscale).max(1);

            let points: PlotPoints = downsample(visible, self.settings.downscale)
                .into_iter()
                .enumerate()
                .flat_map(|(i, (min, max))| {
                    let x = (start + i * bucket_size) as f64 / sample_rate;
                    [[x, min as f64], [x, max as f64]]
                })
                .collect();

            plot_ui.line(Line::new("signal", points).stroke(Stroke::new(2., Color32::DARK_RED)));
            // affichage de la tête de lecture
            if let Some(t) = playhead {
                let extremas = PlotPoints::from(vec![[t, -1.0], [t, 1.0]]);
                plot_ui
                    .line(Line::new("playing", extremas).stroke(Stroke::new(1.0, Color32::BLUE)));
            }
        });
    }
}
