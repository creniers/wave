#[cfg(not(target_arch = "wasm32"))]
pub mod native;
#[cfg(not(target_arch = "wasm32"))]
pub use native::Audio;

#[cfg(target_arch = "wasm32")]
pub mod web;
#[cfg(target_arch = "wasm32")]
pub use web::Audio;

pub mod decoder;
pub use decoder::{encode_wav, load_audio, load_wav};

pub enum MediaType {
    WAV,
    ValidAudio,
}
