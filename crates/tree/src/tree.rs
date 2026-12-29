use eframe::egui::Ui;
use fastnote_domain::{errors::error_manager::ErrorManager, icons::Icons, modal_windows::modal_window_manager::ModalWindowManager, model::{fastnote_folderentry::FolderEntry, fastnote_project::{FastnoteProject, ItemType}, fastnote_project_manager::{OpenedProjectsManager, find_folder_mut, find_project_mut}}};

use crate::tree_item::TreeItem;

pub struct Tree{
    pub content: Vec<TreeItem>,
}


impl Tree{
    pub fn new(projects: &[FastnoteProject]) -> Self {
        
        let mut flat = Vec::new();
        for project in projects {
            flatten_project(project, &mut flat);
        }
        Self{
            content: flat
        }
    }

    pub fn draw(&mut self, ui: &mut Ui, opened_projects_manager: &mut OpenedProjectsManager,error_manager: &mut ErrorManager, modal_window_manager: &mut ModalWindowManager, icons: &Icons){
        
        self.draw_tree(ui,opened_projects_manager, error_manager, modal_window_manager, icons);
    }
}

fn flatten_project(project: &FastnoteProject, out: &mut Vec<TreeItem>) {
    out.push(TreeItem {
        path: project.path.clone(),
        name: project.manifest.name.clone(),
        kind: ItemType::Project,
        depth: 0,
        is_open: project.manifest.is_open,
    });
    if project.manifest.is_open {
        flatten_folder_entries(&project.children, 1, out);
    }
}


pub fn toggle_item_open(project_manager: &mut OpenedProjectsManager, item: &TreeItem, error_manager: &mut ErrorManager) {
    match item.kind {
        ItemType::Project => {
            if let Some(project) = find_project_mut(project_manager, item.path.clone()) {
                project.manifest.is_open = !project.manifest.is_open;
                let response_save = project.storage.save_project_file(&project);

                if let Err(err) = response_save {
                    error_manager.push_unsafe_minute_error(err.to_string());
                }
            }
        }
        ItemType::Folder => {
            if let Some(folder) = find_folder_mut(project_manager, item.path.clone()) {
                folder.manifest.is_open = !folder.manifest.is_open;
                let response_save = folder.storage.save_folder_file(&folder);
                if let Err(err) = response_save {
                    error_manager.push_unsafe_minute_error(err.to_string());
                }
            }
        }
        ItemType::File => project_manager.current_fastnote_file = Some(item.path.clone()),
        _ => {}
    }
}
pub fn flatten_folder_entries(entries: &Vec<FolderEntry>, depth: usize, out: &mut Vec<TreeItem>) {
    for entry in entries {
        match entry {
            FolderEntry::Folder(f) => {
                out.push(TreeItem {
                    path: f.path.clone(),
                    name: f.manifest.name.clone(),
                    kind: ItemType::Folder,
                    depth,
                    is_open: f.manifest.is_open,
                });
                if f.manifest.is_open {
                    flatten_folder_entries(&f.children, depth + 1, out);
                }
            }

            FolderEntry::File(f) => {
                out.push(TreeItem {
                    path: f.path.clone(),
                    name: f.manifest.name.clone(),
                    kind: ItemType::File,
                    depth,
                    is_open: false,
                });
            }
        }
    }
}
