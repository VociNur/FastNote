use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddedImage {
    #[serde(default)]
    pub pos: egui::Vec2,
    #[serde(default)]
    pub size: egui::Vec2,
    #[serde(default)]
    pub img_path: PathBuf,
}

impl EmbeddedImage {
    pub fn new(pos: egui::Vec2, size: egui::Vec2, img_path: PathBuf) -> Self {
        Self {
            pos,
            size,
            img_path,
        }
    }
}
