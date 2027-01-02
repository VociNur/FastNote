use std::path::PathBuf;

use fastnote_domain::model::fastnote_project::ItemType;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TreeItem {
    pub path: PathBuf,
    pub name: String,
    pub kind: ItemType,
    pub depth: usize,
    pub is_open: bool,
}
