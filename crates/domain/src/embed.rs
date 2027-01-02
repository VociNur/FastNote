use std::path::PathBuf;



#[derive(Debug)]
pub struct EmbeddedImage{
    pub x: i64,
    pub y: i64,
    pub size: egui::Vec2,
    pub img_path: PathBuf,
}


impl EmbeddedImage{
    pub fn new(x: i64, y:i64, size: egui::Vec2, img_path: PathBuf) -> Self{
        Self{
            x, y, size, img_path
        }
        
    }
}

