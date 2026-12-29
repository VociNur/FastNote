use std::{
    path::{Path, PathBuf},
    rc::Rc,
};

use crate::storage::{SharedStorage, Storage};

#[derive(Debug)]
pub struct EmbedCache {
    path: PathBuf,
    storage: SharedStorage
}

impl EmbedCache {
    pub fn new(storage: SharedStorage, path: PathBuf) -> Self {
        Self { storage, path }
    }
}
