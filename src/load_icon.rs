//load_icon.rs
//! просто загружает икноку
use egui::IconData;
use std::sync::Arc;
use image::load_from_memory_with_format;

pub fn load_icon() -> Arc<IconData> {
    let icon_bytes = include_bytes!("../assets/icon.ico");

    if let Ok(image) = load_from_memory_with_format(&icon_bytes[..], image::ImageFormat::Ico) {
        let image = image.to_rgba8();
        let (width, height) = image.dimensions();
        return Arc::new(IconData {
            rgba: image.into_raw(),
            width,
            height,
        });
    }

    // Fallback
    Arc::new(IconData {
        rgba: vec![0, 0, 0, 0],
        width: 1,
        height: 1,
    })
}