#[cfg(not(target_arch = "wasm32"))]
use eframe::egui::ViewportBuilder;

mod app;
mod audio;
mod dsp;
mod ui;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default().with_inner_size((1280., 720.)), // taille fixe de 1280x720
        ..Default::default()
    };

    eframe::run_native(
        "Projet Signal - Visualisation de signal",
        options,
        Box::new(|cc| {
            egui_material_icons::initialize(&cc.egui_ctx); // pour les icones
            Ok(Box::new(app::WaveApp::new()))
        }),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _; // permet d'utiliser les éléments Javascript comme des éléments rust

    wasm_bindgen_futures::spawn_local(async {
        let canvas = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id("canvas")) // on récupère le canvas de la page pour y afficher nos éléments
            .and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
            .expect("canvas introuvable");

        eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| {
                    egui_material_icons::initialize(&cc.egui_ctx); // icônes
                    Ok(Box::new(app::WaveApp::new()))
                }),
            )
            .await
            .expect("échec du démarrage");
    });
}
