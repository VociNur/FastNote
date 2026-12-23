use std::{path::PathBuf, time::Duration};

use eframe::egui::{self, Pos2, Rect};
use fastnote_domain::{
    errors::{error_manager::ErrorManager, errors::DebugInfo}, gpu_view::GpuView, icons::Icons, modal_window::{
        ModalWindow, NewFileModalWindow, NewFolderModalWindow, NewProjectModalWindow,
        RenameModalWindow,
    }, modal_window_manager::ModalWindowManager, model::{
        fastnote_file::FastnoteFile, fastnote_folder::FastnoteFolder,
        fastnote_folderentry::FolderEntry, fastnote_project::FastnoteProject,
        fastnote_project_manager::OpenedProjectsManager, loaded_page::LoadedPage,
        pen::color_palette::ColorPalette,
    }, storage::SharedStorage
};
use fastnote_tree::tree::Tree;
use serde::{Deserialize, Serialize};

use crate::{themes::ThemeData};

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
    pub modal_window_manager: ModalWindowManager,
    pub opened_projects: OpenedProjectsManager,
    // pub current_fastnote_page: Option<PathBuf>,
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
    // pub errors: Vec<DisplayError>,
    pub error_manager: ErrorManager,
    pub storage: SharedStorage,

    pub tree: Tree,
}

impl State {
    pub fn load(storage: SharedStorage, icons: Icons) -> Self {
        let color_palette = storage
            .load_color_palette_file()
            .unwrap_or(ColorPalette::default());
        let opened_project_manager = OpenedProjectsManager::load(storage.clone());
        let tree = Tree::new(&opened_project_manager.projects);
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
            tree,
            modal_window_manager: ModalWindowManager::new(),
            cursor_icon: egui::CursorIcon::Default,
            opened_projects: opened_project_manager,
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
            error_manager: ErrorManager::new(),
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
        self.opened_projects
            .save_visible_strokes(&self.color_palette.pen, self.gpu_view.top_left);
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
            self.error_manager.push_unsafe_minute_error(format!(
                "Not able to load path {:?} because of {:?}",
                path, err
            ));
        }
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
// pub fn find_project_mut(state: &mut State, path: PathBuf) -> Option<&mut FastnoteProject> {
//     state
//         .opened_projects
//         .projects
//         .iter_mut()
//         .find(|p| p.path == path)
// }
// pub fn find_folder_mut(state: &mut State, path: PathBuf) -> Option<&mut FastnoteFolder> {
//     for project in &mut state.opened_projects.projects {
//         if let Some(folder) = find_folder_rec(&mut project.children, path.clone()) {
//             return Some(folder);
//         }
//     }
//     None
// }
