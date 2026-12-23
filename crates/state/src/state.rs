use std::{path::PathBuf, time::Duration};

use eframe::egui::{self, Pos2, Rect};
use fastnote_domain::{
    modal_window::{
        ModalWindow, NewFileModalWindow, NewFolderModalWindow, NewProjectModalWindow,
        RenameModalWindow,
    },
    model::{
        fastnote_file::FastnoteFile, fastnote_folder::FastnoteFolder,
        fastnote_folderentry::FolderEntry, fastnote_project::FastnoteProject,
        fastnote_project_manager::OpenedProjectsManager, loaded_page::LoadedPage,
        pen::color_palette::ColorPalette,
    },
    storage::SharedStorage,
};
use fastnote_tree::tree::Tree;
use serde::{Deserialize, Serialize};

use crate::{
    errors::{DebugInfo, DisplayError},
    gpu_view::GpuView,
    icons::Icons,
    themes::ThemeData,
};

#[derive(Default, Clone)]
pub struct WindowState {
    pub pos: egui::Pos2,
    // pub ppp: f32, // pixels_per_point
}

#[derive(PartialEq, PartialOrd, Clone, Copy, Deserialize, Serialize)]
pub enum MenuMode {
    File,
    Home,
    Insert,
    Draw,
    History,
    View,
    Edition,
}
impl Default for MenuMode {
    fn default() -> Self {
        MenuMode::File
    }
}
impl MenuMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            MenuMode::File => "File",
            MenuMode::Home => "Home",
            MenuMode::Insert => "Insert",
            MenuMode::Draw => "Draw",
            MenuMode::History => "History",
            MenuMode::View => "View",
            MenuMode::Edition => "Edition",
        }
    }
}

pub struct State {
    menu_mode: MenuMode,
    pub theme: ThemeData,
    pub icons: Icons,

    pub top_level_rect_egui: Option<Rect>,
    pub gpu_rect_egui: Option<Rect>,
    pub top_level_rect_pix: Option<Rect>,
    pub gpu_rect_pix: Option<Rect>,
    //File
    pub modal_window: ModalWindow,
    pub opened_projects: OpenedProjectsManager,
    pub current_fastnote_file: Option<PathBuf>,
    // pub current_fastnote_page: Option<PathBuf>,
    pub loaded_page: Option<LoadedPage>,
    //Menu
    // pub file_tree: FileTreeState,
    pub show_left: bool,

    // pub pen: Pen,
    pub cursor_icon: egui::CursorIcon,
    pub color_palette: ColorPalette,
    pub edition_open: bool,

    pub gpu_view: GpuView,
    pub touchpad_scalor_settings_x: f32,
    pub touchpad_scalor_settings_y: f32,
    pub app_have_focus: bool,

    pub start_pos_touchpad_pix: Option<Pos2>,
    pub current_pos_touchpad_pix: Option<Pos2>,

    pub x_screen_size: u32,
    pub y_screen_size: u32,
    pub ppp: f32,

    pub debug_info: DebugInfo,
    pub nbr_redraw: u32,
    pub errors: Vec<DisplayError>,
    pub storage: SharedStorage,

    pub tree: Tree,
}

impl State {
    pub fn load(storage: SharedStorage, icons: Icons) -> Self {
        let color_palette = storage
            .load_color_palette_file()
            .unwrap_or(ColorPalette::default());
        Self {
            top_level_rect_pix: None,
            gpu_rect_pix: None,
            storage: storage.clone(),
            top_level_rect_egui: None,
            gpu_rect_egui: None,
            menu_mode: MenuMode::File,
            theme: ThemeData::default(),
            icons: icons,
            show_left: true,
            color_palette: color_palette,
            tree: FileTreeState::default(),
            modal_window: ModalWindow::None,
            cursor_icon: egui::CursorIcon::Default,
            opened_projects: OpenedProjectsManager::load(storage),

            current_fastnote_file: None,
            // current_fastnote_page: None,
            loaded_page: None,
            edition_open: false,
            gpu_view: GpuView::default(),
            touchpad_scalor_settings_x: 4., //user will be able to change it
            touchpad_scalor_settings_y: 4.,
            app_have_focus: false,
            start_pos_touchpad_pix: None,
            current_pos_touchpad_pix: None,
            x_screen_size: 1,
            y_screen_size: 1,
            // last_pen_state: None,
            // clicks: vec![],
            ppp: 1.,
            debug_info: DebugInfo::default(),
            nbr_redraw: 0,
            errors: vec![],
        }
    }
}

impl State {
    pub fn set_menu(&mut self, menu: MenuMode) {
        if menu == MenuMode::Edition {
            self.edition_open = true;
        } else {
            self.menu_mode = menu
        }
    }
    pub fn get_menu(&self) -> MenuMode {
        self.menu_mode
    }
    pub fn save_visible_strokes(&mut self) {
        let loaded_page_opt = self.loaded_page.take();
        match loaded_page_opt {
            None => {}
            Some(mut loaded_page) => {
                loaded_page
                    .save_current_stroke(&self.color_palette.pen, self.gpu_view.top_left.clone());
                self.loaded_page = Some(loaded_page);
            }
        }
    }
    pub fn reload_current_project(&mut self) {
        self.opened_projects = OpenedProjectsManager::load(self.storage.clone());
    }
    pub fn user_opened_project(&mut self, path: PathBuf) {
        println!("Opened");
        println!("path: {:?}", path);
        let res = self
            .opened_projects
            .load_fastnote_project(self.storage.clone(), &path.clone());
        if let Err(err) = res {
            println!("Not able to load path ! {:?}", path);
            // self.push_minute_error(ui, message);
            self.push_unsafe_minute_error(format!(
                "Not able to load path {:?} because of {:?}",
                path, err
            ));
        }
    }
    pub fn push_error(&mut self, ui: &egui::Ui, message: impl Into<String>, seconds: f64) {
        self.errors
            .push(DisplayError::new(message, Duration::from_secs_f64(seconds)));
        ui.request_repaint_after_secs(seconds as f32);
    }

    pub fn push_instant_error(&mut self, message: impl Into<String>) {
        self.errors
            .push(DisplayError::new(message, Duration::from_secs_f64(0.)));
    }
    pub fn push_minute_error(&mut self, ui: &egui::Ui, message: impl Into<String>) {
        self.errors
            .push(DisplayError::new(message, Duration::from_secs_f64(60.)));
        ui.request_repaint_after_secs(60.);
    }

    pub fn push_unsafe_minute_error(&mut self, message: impl Into<String>) {
        self.errors
            .push(DisplayError::new(message, Duration::from_secs_f64(60.)));
    }
    /// Nettoie les erreurs expirées
    pub fn cleanup_errors(&mut self) {
        self.errors.retain(|e| e.is_active());
    }
    pub fn open_page(&mut self, path: PathBuf) -> anyhow::Result<()> {
        self.gpu_view.top_left = Pos2::ZERO;
        // self.loaded_page = Some(self.storage.load_page_file(&path)?);
        self.loaded_page = Some(LoadedPage::new(self.storage.clone(), path));
        Ok(())
    }
    pub fn user_created_project(&mut self, new_project_modal_window: &NewProjectModalWindow) {
        let dialog = new_project_modal_window;
        let err = self.opened_projects.create_blank_project(
            dialog.path.clone().join(dialog.name.clone()),
            dialog.name.clone(),
            dialog.color,
        );
        println!("{:?}", err);
    }
}
pub fn find_project_mut(state: &mut State, path: PathBuf) -> Option<&mut FastnoteProject> {
    state
        .opened_projects
        .projects
        .iter_mut()
        .find(|p| p.path == path)
}
pub fn find_folder_mut(state: &mut State, path: PathBuf) -> Option<&mut FastnoteFolder> {
    for project in &mut state.opened_projects.projects {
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
pub fn find_file_mut(state: &mut State, path: PathBuf) -> Option<&mut FastnoteFile> {
    for project in &mut state.opened_projects.projects {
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

pub fn create_fastnote_folder(path: PathBuf, state: &mut State) {
    state.modal_window = ModalWindow::NewFolder(NewFolderModalWindow::new(path))
}
pub fn create_fastnote_file(path: PathBuf, state: &mut State) {
    state.modal_window = ModalWindow::NewFile(NewFileModalWindow::new(path))
}
pub fn rename_fastnote(path: PathBuf, state: &mut State) {
    state.modal_window = ModalWindow::Rename(RenameModalWindow::new(path))
}
pub fn delete_fastnote(path: PathBuf, state: &mut State) {
    state.modal_window = ModalWindow::NewFolder(NewFolderModalWindow::new(path))
}
