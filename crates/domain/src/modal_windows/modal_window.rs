use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModalWindow {
    None,
    Taken,
    NewProject(NewProjectModalWindow),
    NewFolder(NewFolderModalWindow),
    NewFile(NewFileModalWindow),
    Rename(RenameModalWindow),
    NewPage(NewPageModalWindow),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewFileModalWindow {
    pub folder_name: String,  // nom réel du dossier
    pub display_name: String, // nom personnalisé
    // pub color: egui::Color32,
    pub parent: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewPageModalWindow {
    pub parent: PathBuf,
    pub folder_name: String,  // nom réel du dossier
    pub display_name: String, // nom personnalisé
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewProjectModalWindow {
    pub name: String,
    pub color: egui::Color32,
    pub path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenameModalWindow {
    pub old_path: PathBuf,
    pub new_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewFolderModalWindow {
    pub parent: PathBuf,
    pub folder_name: String,
    pub display_name: String,
}

impl ModalWindow {
    pub fn take(&mut self) -> ModalWindow {
        std::mem::replace(self, ModalWindow::Taken)
    }
}

impl Default for NewProjectModalWindow {
    fn default() -> Self {
        Self {
            name: String::new(),
            color: egui::Color32::BLUE,
            path: PathBuf::new(),
        }
    }
}
impl Default for RenameModalWindow {
    fn default() -> Self {
        Self {
            old_path: PathBuf::new(),
            new_name: String::new(),
        }
    }
}

impl RenameModalWindow {
    pub fn new(old_path: PathBuf) -> Self {
        Self {
            old_path,
            new_name: "".to_owned(),
        }
    }
}
impl NewPageModalWindow {
    pub fn new(parent: PathBuf) -> Self {
        Self {
            parent,
            folder_name: String::new(),
            display_name: String::new(),
        }
    }
}

impl Default for NewFileModalWindow {
    fn default() -> Self {
        Self {
            folder_name: String::new(),
            display_name: String::new(),
            parent: PathBuf::new(),
        }
    }
}
impl NewFileModalWindow {
    pub fn new(parent: PathBuf) -> Self {
        NewFileModalWindow {
            folder_name: "".to_owned(),
            display_name: "".to_owned(),
            parent,
        }
    }
}

impl NewFolderModalWindow {
    pub fn new(parent: PathBuf) -> Self {
        NewFolderModalWindow {
            folder_name: "".to_owned(),
            display_name: "".to_owned(),
            parent,
        }
    }
}
impl Default for NewFolderModalWindow {
    fn default() -> Self {
        Self {
            folder_name: String::new(),
            display_name: String::new(),
            parent: PathBuf::new(),
        }
    }
}
