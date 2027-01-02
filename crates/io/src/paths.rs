
use std::path::PathBuf;

pub const OPENED_PROJECTS_FILE: &str = "common/opened_projects.json"; // File which contains opened project, must be used with "get_working_path"


pub const SETTINGS_FILE: &str = "settings.json";
pub const PERSISTENT: &str = "fastnote/persistent";
pub const PROJECT_DEFAULT_FOLDER: &str = "fastnote/persistent/projects/";

pub const SAVE_DEFAULT_FOLDER: &str = "fastnote/persistent/save/";


pub const COLOR_PALETTE : &str = "color_palette.json";
//relative path for project
pub const MAIN_DATA : &str = "main_data.json";
pub const NOTEBOOK : &str = "notebook";
pub const TREE_ORDER_FILE: &str = ".fastnote_order";

pub const ASSETS_FOLDERNAME: &str = "assets";
pub const IMAGE_FOLDERNAME: &str = "images";
pub const IMAGE_ASSETS_FILENAME: &str = "image_assets.json";

/// Racine des données persistantes de l'app (dossier data de l'OS).
pub fn get_working_path() -> PathBuf {
    dirs::data_dir().unwrap_or_else(|| PathBuf::from("."))
}

pub fn folder_exists(parent: &PathBuf, name: &str) -> bool {
    parent.join(name).exists()
}
