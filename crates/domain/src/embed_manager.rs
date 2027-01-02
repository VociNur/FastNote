use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    rc::Rc,
};

use eframe::egui_wgpu::Texture;
use egui::ColorImage;

use crate::{
    embed::EmbeddedImage,
    storage::{SharedStorage, Storage},
};

pub struct EmbedCache {
    page_path: PathBuf,
    storage: SharedStorage,
    images: Vec<EmbeddedImage>,
    textures: HashMap<PathBuf, egui::TextureHandle>,
}

impl std::fmt::Debug for EmbedCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmbedCache")
            .field("page_path", &self.page_path)
            .field("images", &self.images)
            .field("textures", &self.textures.len()) // juste le nombre
            .finish()
    }
}

impl EmbedCache {
    pub fn new(storage: SharedStorage, page_path: PathBuf) -> Self {
        Self {
            storage,
            page_path,
            images: vec![],
            textures: HashMap::new(),
        }
    }
    pub fn add_image(&mut self, ctx: &egui::Context, embedded_image: EmbeddedImage, png_image: Vec<u8>) {
        if !self.textures.contains_key(&embedded_image.img_path) {
            //on met dans la mémoire si il n’y est pas
            let err_res = self
                .storage
                .save_image(&embedded_image.img_path, &png_image);
            if let Err(err) = err_res {
                println!("{}", err);
                println!("continue...");
                println!("ce cas ne devrait jamais arriver techniquement");
            }
            // on load la texture une fois pour toute
            let image_res = image::load_from_memory(&png_image);
            let Ok(dyn_image) = image_res else {
                println!("could not load the texture !");
                return;
            };
            let image = dyn_image.to_rgba8();
            let color_image = egui::ColorImage::from_rgba_unmultiplied([image.width() as usize, image.height() as usize], image.as_raw());
            let tex = ctx.load_texture(embedded_image.img_path.to_string_lossy().as_ref(), color_image, egui::TextureOptions::LINEAR);
            self.textures.insert(embedded_image.img_path.clone(), tex);
        }
        self.images.push(embedded_image);
    }

    pub fn show(&self, ui: &mut egui::Ui, gpu_view: &crate::gpu_view::GpuView, rect: &egui::Rect) {
        for image in &self.images{
            let img_path = &image.img_path;
            let texture_opt = self.textures.get(img_path);
            let Some(texture) = texture_opt else{
                println!("could not load image: {}", img_path.to_string_lossy());
                continue;
            };
            let zoom = gpu_view.get_zoom();
            let top_left = gpu_view.top_left.to_vec2();
            let screen_pos = rect.min + (egui::vec2(image.x as f32, image.y as f32) - top_left) * zoom;
            let size = image.size * zoom; // garde w/h de l'embed ou de l'image décodée

            ui.put(egui::Rect::from_min_size(screen_pos, size), egui::Image::new(texture));

            
        }
    }
}
