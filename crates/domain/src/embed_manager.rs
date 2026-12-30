use std::{
    path::{Path, PathBuf},
    rc::Rc,
};

use egui::ColorImage;

use crate::{embed::EmbeddedImage, storage::{SharedStorage, Storage}};

#[derive(Debug)]
pub struct EmbedCache {
    path: PathBuf,
    storage: SharedStorage,
    images: Vec<EmbeddedImage>,
}

impl EmbedCache {
    pub fn new(storage: SharedStorage, path: PathBuf) -> Self {
        Self { storage, path, images: vec![] }
    }
    pub fn add_image(&mut self, image: EmbeddedImage){
        self.storage.save_image(&image);
        self.images.push(image);
    }

}
