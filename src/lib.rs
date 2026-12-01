// #![warn(clippy::all, rust_2018_idioms)]
use std::path::PathBuf;

// use egui::Color32;
pub mod app;

pub fn folder_exists(parent: &PathBuf, name: &str) -> bool {
    parent.join(name).exists()
}
