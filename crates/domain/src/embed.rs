use std::path::PathBuf;

use egui::Rect;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EmbeddedImage {
    #[serde(default)]
    pub pos: egui::Pos2,
    #[serde(default)]
    pub size: egui::Vec2,
    #[serde(default)]
    pub img_path: PathBuf,
}

impl EmbeddedImage {
    pub fn new(pos: egui::Pos2, size: egui::Vec2, img_path: PathBuf) -> Self {
        Self {
            pos,
            size,
            img_path,
        }
    }
    pub fn contains(&self, pos: egui::Pos2) -> bool {
        Rect::from_min_size(self.pos, self.size).contains(pos)
    }
}
