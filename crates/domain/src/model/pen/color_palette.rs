use serde::{Deserialize, Serialize};

use crate::{model::pen::pen::Pen, storage::SharedStorage};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorPalette {
    pub pen: Pen,
    pub palette: Vec<Pen>,
    pub is_editing: bool,
    #[serde(skip)]
    pub storage: Option<SharedStorage>,
}

impl ColorPalette {
    pub fn new(sh: SharedStorage) -> Self{
        Self{
            pen: Pen::default(),
            palette: vec![Pen::default()],
            is_editing: false,
            storage: Some(sh),
        }
    }
    pub fn add_default_pen_to_palette(&mut self) {
        self.palette.push(Pen::default());
        let opt_storage = self.storage.as_ref();
        if let Some(storage) = opt_storage {
            storage.save_color_palette_file(&self);
        }
    }
}
