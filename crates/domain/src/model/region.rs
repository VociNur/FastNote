use std::{collections::HashMap, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::{model::chunk::Chunk, storage::SharedStorage};

pub const CHUNKS_PER_REGION_X: usize = 4;
pub const CHUNKS_PER_REGION_Y: usize = 4;
pub const CHUNK_PIXEL_SIZE_X: f32 = 2000.0;
pub const CHUNK_PIXEL_SIZE_Y: f32 = 1000.0;
pub const REGION_PIXEL_SIZE_X: f32 = CHUNK_PIXEL_SIZE_X * CHUNKS_PER_REGION_X as f32;
pub const REGION_PIXEL_SIZE_Y: f32 = CHUNK_PIXEL_SIZE_Y * CHUNKS_PER_REGION_Y as f32;

#[derive(Debug, Clone)]
pub struct RegionCache {
    pub regions: HashMap<(i32, i32), LoadedRegion>,
    pub page_path: PathBuf,
    storage: SharedStorage,
}

impl RegionCache {
    pub fn new(storage: SharedStorage, page_path: PathBuf) -> Self {
        Self {
            regions: HashMap::new(),
            page_path,
            storage,
        }
    }

    pub fn load_region(&mut self, rx: i32, ry: i32) {
        let key = (rx, ry);

        if self.regions.contains_key(&key) {
            return; // déjà chargée
        }

        // let region_path = self.page_path.join(format!("region_{}_{}.json", rx, ry));

        // let region_response = if region_path.exists() {
        //     // LoadedRegion::load(self.page_path.clone(), rx, ry) //pas ouf de réutiliser page_path, mais osef
        //     self.storage.load_region_file(&self.page_path, rx, ry)
        // } else {
        //     Ok(LoadedRegion::new(
        //         self.storage.clone(),
        //         self.page_path.clone(),
        //         rx,
        //         ry,
        //     ))
        // };
        let region_response = if self.storage.region_file_exists(&self.page_path, rx, ry) {
            println!("loading region");
            self.storage.load_region_file(&self.page_path, rx, ry)
        } else {
            Ok(LoadedRegion::new(
                self.storage.clone(),
                self.page_path.clone(),
                rx,
                ry,
            ))
        };

        let Ok(region) = region_response else {
            println!("Could not load: region: {:?} {} {}", self.page_path, rx, ry);
            return;
        };
        self.regions.insert(key, region);
    }

    pub fn save_region(&mut self, rx: i32, ry: i32) {
        let storage = self.storage.clone();
        let path = self.page_path.clone();
        let region = self.get_ensure_loaded_region(rx, ry);
        let res = storage.save_region_file(&path, region);
        if res.is_err() {
            println!("Erro r save region in region cache : {:?}", res.is_err());
        }
    }
    pub fn get_ensure_loaded_region_mut(&mut self, rx: i32, ry: i32) -> &mut LoadedRegion {
        self.ensure_region_loaded(rx, ry);
        self.regions.get_mut(&(rx, ry)).unwrap()
    }
    pub fn get_ensure_loaded_region(&mut self, rx: i32, ry: i32) -> &LoadedRegion {
        //use mut self.
        self.ensure_region_loaded(rx, ry);
        self.regions.get(&(rx, ry)).unwrap()
    }
    pub fn ensure_region_loaded(&mut self, rx: i32, ry: i32) {
        if self.get_region(rx, ry).is_none() {
            self.load_region(rx, ry);
        }
    }
    pub fn get_region_mut(&mut self, rx: i32, ry: i32) -> Option<&mut LoadedRegion> {
        self.regions.get_mut(&(rx, ry))
    }
    pub fn get_region(&self, rx: i32, ry: i32) -> Option<&LoadedRegion> {
        self.regions.get(&(rx, ry))
    }
    // pub fn get_strokes_chunk(self: &mut Self, rx: i32, ry: i32, chunk_index: u32) {
    //     let region = self.get_ensure_loaded_region(rx, ry);
    //     region.get_strokes_chunk(chunk_index)
    // }
}

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LoadedRegion {
    pub rx: i32,
    pub ry: i32,
    pub chunks: Vec<Chunk>, // 16 chunks
    #[serde(skip)]
    pub dirty: bool,
    #[serde(skip)]
    storage: Option<SharedStorage>,
}

impl LoadedRegion {
    pub fn new(storage: SharedStorage, region_path: PathBuf, rx: i32, ry: i32) -> Self {
        let s = Self {
            rx,
            ry,
            dirty: false,
            chunks: vec![Chunk::new_blank(); 16],
            storage: Some(storage.clone()),
        };
        // let res = s.save(region_path.clone());
        let res = storage.save_region_file(&region_path, &s);
        if res.is_err() {
            println!(
                "Error loaded region: {:?} {} {} {:?}",
                region_path.clone(),
                rx,
                ry,
                res.err()
            );
        }
        s
    }
    pub fn filename(&self) -> String {
        format!("region_{}_{}.json", self.rx, self.ry)
    }

    // pub fn save(&self, page_path: PathBuf) -> anyhow::Result<()> {
    //     self.storage
    //         .as_ref()
    //         .unwrap()
    //         .save_region_file(&page_path, &self)
    // }
    pub fn get_chunk(self: &Self, index: usize) -> &Chunk {
        &self.chunks[index]
    }
}
