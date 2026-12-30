use std::path::{Path, PathBuf};

use arboard::ImageData;
use egui::ColorImage;



#[derive(Debug)]
pub struct EmbeddedImage{
    x: i64,
    y: i64,
    asset_path: PathBuf,
    pub image: ImageData<'static>,
}


impl EmbeddedImage{
    pub fn new(x: i64, y:i64, asset_path: PathBuf, image: ImageData<'static>) -> Self{
        Self{
            x, y, asset_path, image
        }
        
    }
}

