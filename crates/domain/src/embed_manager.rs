use std::{collections::HashMap, path::PathBuf};

use crate::{embed::EmbeddedImage, storage::SharedStorage};

pub struct EmbedCache {
    assets_path: PathBuf,
    storage: SharedStorage,
    images: Vec<EmbeddedImage>,
    textures: HashMap<PathBuf, egui::TextureHandle>,
}

impl std::fmt::Debug for EmbedCache {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmbedCache")
            .field("assets_path", &self.assets_path)
            .field("images", &self.images)
            .field("textures", &self.textures.len()) // juste le nombre
            .finish()
    }
}

impl EmbedCache {
    pub fn new(storage: SharedStorage, assets_path: PathBuf) -> Self {
        Self {
            storage,
            assets_path,
            images: vec![],
            textures: HashMap::new(),
        }
    }
    pub fn load_image(
        &mut self,
        ctx: &egui::Context,
        embedded_image: EmbeddedImage,
        png_image: Vec<u8>,
    ) {
        if self.textures.contains_key(&embedded_image.img_path) {
            //déjà ok
            return;
        }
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
        let color_image = egui::ColorImage::from_rgba_unmultiplied(
            [image.width() as usize, image.height() as usize],
            image.as_raw(),
        );
        let tex = ctx.load_texture(
            embedded_image.img_path.to_string_lossy().as_ref(),
            color_image,
            egui::TextureOptions::LINEAR,
        );
        self.textures.insert(embedded_image.img_path.clone(), tex);
    }
    pub fn load_image_from_path(
        &mut self,
        ctx: &egui::Context,
        embedded_image: EmbeddedImage,
    ) -> anyhow::Result<()> {
        if self.textures.contains_key(&embedded_image.img_path) {
            //déjà ok
            return Ok(());
        }
        let img_path = self.storage.load_image(&embedded_image.img_path)?;
        self.load_image(ctx, embedded_image, img_path);
        Ok(())
    }
    pub fn add_image(
        &mut self,
        ctx: &egui::Context,
        embedded_image: EmbeddedImage,
        png_image: Vec<u8>,
    ) {
        self.load_image(ctx, embedded_image.clone(), png_image);
        self.images.push(embedded_image);
        self.save();
    }

    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        gpu_view: &crate::gpu_view::GpuView,
        rect: &egui::Rect,
    ) {
        for image in &self.images.clone() {
            let img_path = &image.img_path;
            let res = self.load_image_from_path(ui.ctx(), image.clone());
            if res.is_err() {
                println!("err while loading a new image ?");
                continue;
            }
            let texture_opt = self.textures.get(img_path);
            let Some(texture) = texture_opt else {
                println!("could not load image: {}", img_path.to_string_lossy());
                continue;
            };
            // let zoom = gpu_view.get_zoom();
            // let top_left = gpu_view.top_left.to_vec2();
            // let screen_pos = rect.min * ui.pixels_per_point() + (image.pos - top_left) * zoom;
            // let size = image.size * zoom; // * zoom; // garde w/h de l'embed ou de l'image décodée

            // ui.put(
            //     egui::Rect::from_min_size(
            //         screen_pos / ui.pixels_per_point(),
            //         size / ui.pixels_per_point(),
            //     ),
            //     egui::Image::new(texture),
            // );
            let ppp = ui.pixels_per_point();
            let zoom = gpu_view.get_zoom();
            let top_left = gpu_view.top_left;
            let screen_pos = rect.min + (image.pos - top_left) * zoom / ppp;
            let size = image.size * zoom / ppp;
            let sized_texture = egui::load::SizedTexture::new(texture.id(), size); // size en points
            ui.put(
                egui::Rect::from_min_size(screen_pos, size),
                egui::Image::new(sized_texture),
            );
        }
    }

    pub(crate) fn load_or_new(storage: SharedStorage, asset_path: &PathBuf) -> EmbedCache {
        let embed_cache_opt = storage.load_image_list(asset_path);
        let Ok(img_list) = embed_cache_opt else {
            println!("(DEBUG)unable to load embed cache, creating new one");
            return EmbedCache::new(storage, asset_path.clone());
        };
        println!("(DEBUG)embed manager loaded");
        Self {
            assets_path: asset_path.clone(),
            images: img_list,
            storage: storage.clone(),
            textures: HashMap::new(),
        }
    }
    pub(crate) fn save(&self) {
        let err = self
            .storage
            .save_image_list(&self.assets_path, &self.images);
        if err.is_err() {
            println!("(DEBUG)error while saving embed manager !");
        }
        println!("(DEBUG)save embed manager");
    }

    pub(crate) fn get_image_at(&self, pos_pix: egui::Pos2) -> Option<PathBuf> {
        let mut path = None;
        for image in &self.images {
            if image.contains(pos_pix) {
                path = Some(image.img_path.clone());
            }
        }
        path
    }

    pub fn get_image_from_path(&self, image_path: &PathBuf) -> Option<&EmbeddedImage>{
        for image in &self.images{
            if image.img_path.eq(image_path) {
                return Some(image);
            }
        }
        None
    }
}
