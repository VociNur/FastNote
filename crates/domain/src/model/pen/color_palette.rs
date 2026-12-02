use serde::{Deserialize, Serialize};

use crate::{model::pen::pen::Pen, storage::SharedStorage};

#[derive(Default, Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ColorPalette {
    pub pen: Pen,
    pub palette: Vec<Pen>,
    pub is_editing: bool,
    #[serde(skip)]
    pub storage: Option<SharedStorage>,
}

impl ColorPalette {
    pub fn add_default_pen_to_palette(&mut self) {
        self.palette.push(Pen::default());
        let opt_storage = self.storage.as_ref();
        if let Some(storage) = opt_storage {
            storage.save_color_palette_file(&self);
        }
    }
}
