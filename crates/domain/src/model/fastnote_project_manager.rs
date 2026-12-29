use std::path::{Path, PathBuf};

use eframe::egui::Color32;
use egui::Pos2;

use crate::{gpu_view::GpuView, model::{fastnote_file::FastnoteFile, fastnote_folder::FastnoteFolder, fastnote_folderentry::FolderEntry, fastnote_project::FastnoteProject, loaded_page::LoadedPage, pen::pen::Pen}, storage::SharedStorage};

#[derive(Clone)]
pub struct OpenedProjectsManager {
    pub projects: Vec<FastnoteProject>,
    storage: SharedStorage,
    //
    pub current_fastnote_file: Option<PathBuf>,
    pub loaded_page: Option<LoadedPage>,
}

// impl Default for OpenedProjectsManager {
//     fn default() -> OpenedProjectsManager {
//         let mut s = OpenedProjectsManager { projects: vec![] };
//         let res_def = OpenedProjectsManager::load_opened_project_manager(&mut s);
//         if res_def.is_ok() {
//             s
//         } else {
//             println!("Unable to load default opened projects");
//             OpenedProjectsManager::new_blank()
//         }
//     }
// }

impl OpenedProjectsManager {
    pub fn load(storage: SharedStorage) -> OpenedProjectsManager {
        let mut s = OpenedProjectsManager {
            storage: storage.clone(),
            projects: vec![],
            current_fastnote_file: None,
            // current_fastnote_page: None,
            loaded_page: None,
        };
        // let res_def = OpenedProjectsManager::load_opened_project_manager(&mut s);
        let vec_from_file_opt = storage.load_open_projects_file();
        if let Ok(vec_from_file) = vec_from_file_opt {
            for p in vec_from_file {
                // self.load_fastnote_project(p)?;
                let project_res = storage.load_project(&p);
                if let Ok(project) = project_res {
                    s.projects.push(project);
                }
            }
        } else {
            println!("Unable to load default opened projects file");
        }
        s
    }

    //devrait save ses fils ?
    pub fn save(&mut self) -> anyhow::Result<()> {
        let data: Vec<PathBuf> = self
            .projects
            .iter()
            .map(|p| p.path.clone())
            .collect::<Vec<PathBuf>>();
        self.storage.save_open_projects_file(&data)?;
        Ok(())
    }

    pub fn create_blank_project(
        self: &mut Self,
        path: PathBuf,
        name: String,
        color: Color32,
    ) -> anyhow::Result<()> {

        let project = FastnoteProject::create_blank(
                    self.storage.clone(),
                    path,
                    name,
                    color,
                )?;
        self.storage.save_project_file(&project)?;
        self.projects.push(project);
        // self.save_opened_project_manager();
        //
        Ok(())
    }

    pub fn load_fastnote_project(
        self: &mut Self,
        storage: SharedStorage,
        path: &Path,
    ) -> anyhow::Result<()> {
        // let project = FastnoteProject::load(path)?;
        // let project = self.storage.load_project(&path)?;
        let project = storage.load_project(path)?;
        self.projects.push(project);
        // self.save_opened_project_manager();
        Ok(())
    }
    //
    pub fn unload_fastnote_project_from_path(self: &mut Self, path: PathBuf) -> anyhow::Result<()> {
        self.projects.retain(|f| {
            f.path.canonicalize().is_ok()
                && path.canonicalize().is_ok()
                && f.path.canonicalize().unwrap() != path.canonicalize().unwrap()
        });
        self.save()?;
        Ok(())
    }

    // #[deprecated(since = "0.2.0", note = "use sm instead")]
    // pub fn load_opened_project_manager(&mut self) -> anyhow::Result<()> {
    // }

    // pub fn save_opened_project_manager(&mut self) {
    //     let path_opened_projects_data = get_working_path().join(OPENED_PROJECTS_FILE);
    //     let data: Vec<PathBuf> = self
    //         .projects
    //         .iter()
    //         .map(|p| p.path.clone())
    //         .collect::<Vec<PathBuf>>();
    //     let res_json = serde_json::to_string_pretty(&data);
    //     if res_json.is_err() {
    //         println!("[OpenedProject->Save] Could not cast to json");
    //         return;
    //     }
    //     let json = res_json.unwrap();
    //     save_persistent_data(path_opened_projects_data, &json);
    // }

    pub fn new_blank(storage: SharedStorage) -> Self {
        Self {
            storage,
            projects: vec![],
            current_fastnote_file: None,
            // current_fastnote_page: None,
            loaded_page: None,
        }
    }
    /// Nettoie les erreurs expirées
    pub fn open_page(&mut self, gpu_view: &mut GpuView, path: PathBuf) -> anyhow::Result<()> {
        gpu_view.top_left = Pos2::ZERO;
        // self.loaded_page = Some(self.storage.load_page_file(&path)?);
        self.loaded_page = Some(LoadedPage::new(self.storage.clone(), path));
        Ok(())
    }
    pub fn save_visible_strokes(&mut self, pen: &Pen, top_left_gpu_view: Pos2) {
        let loaded_page_opt = self.loaded_page.take();
        match loaded_page_opt {
            None => {}
            Some(mut loaded_page) => {
                loaded_page
                    .save_current_stroke(pen, top_left_gpu_view);
                self.loaded_page = Some(loaded_page);
            }
        }
    }
}
pub fn find_project_mut(opened_projects: &mut OpenedProjectsManager, path: PathBuf) -> Option<&mut FastnoteProject> {
    opened_projects
        .projects
        .iter_mut()
        .find(|p| p.path == path)
}
pub fn find_folder_mut(opened_projects: &mut OpenedProjectsManager, path: PathBuf) -> Option<&mut FastnoteFolder> {
    for project in &mut opened_projects.projects {
        if let Some(folder) = find_folder_rec(&mut project.children, path.clone()) {
            return Some(folder);
        }
    }
    None
}
pub fn find_folder_rec(
    entries: &mut Vec<FolderEntry>,
    path: PathBuf,
) -> Option<&mut FastnoteFolder> {
    for entry in entries {
        match entry {
            FolderEntry::Folder(f) => {
                if f.path == path {
                    return Some(f);
                }
                if let Some(found) = find_folder_rec(&mut f.children, path.clone()) {
                    return Some(found);
                }
            }
            _ => {}
        }
    }
    None
}
pub fn find_file_mut(opened_projects: &mut OpenedProjectsManager, path: PathBuf) -> Option<&mut FastnoteFile> {
    for project in &mut opened_projects.projects {
        if let Some(file) = find_file_rec(&mut project.children, path.clone()) {
            return Some(file);
        }
    }
    None
}
pub fn find_file_rec(entries: &mut Vec<FolderEntry>, path: PathBuf) -> Option<&mut FastnoteFile> {
    for entry in entries {
        match entry {
            FolderEntry::File(f) => {
                if f.path == path {
                    return Some(f);
                }
            }
            FolderEntry::Folder(folder) => {
                if let Some(found) = find_file_rec(&mut folder.children, path.clone()) {
                    return Some(found);
                }
            }
        }
    }
    None
}

