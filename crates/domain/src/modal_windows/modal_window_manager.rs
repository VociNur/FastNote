use std::path::PathBuf;

use crate::modal_windows::modal_window::{ModalWindow, NewFileModalWindow, NewFolderModalWindow, RenameModalWindow};

pub struct ModalWindowManager{
    pub modal_window: ModalWindow,
}
impl ModalWindowManager{
    pub fn new() -> Self{
        ModalWindowManager{
            modal_window: ModalWindow::None
        }
    }
    
    pub fn create_fastnote_folder(&mut self, path: PathBuf) {
        self.modal_window = ModalWindow::NewFolder(NewFolderModalWindow::new(path))
    }
    pub fn create_fastnote_file(&mut self, path: PathBuf) {
        self.modal_window = ModalWindow::NewFile(NewFileModalWindow::new(path))
    }
    pub fn rename_fastnote(&mut self, path: PathBuf) {
        self.modal_window = ModalWindow::Rename(RenameModalWindow::new(path))
    }
    pub fn delete_fastnote(&mut self, path: PathBuf) {
        self.modal_window = ModalWindow::NewFolder(NewFolderModalWindow::new(path))
    }
}
