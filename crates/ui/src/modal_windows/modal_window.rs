use eframe::egui;
use fastnote_domain::modal_windows::modal_window::ModalWindow;
use fastnote_state::state::State;

use crate::modal_windows::{
    create_project_modal_window::draw_new_project_modal_window,
    new_file_modal_window::draw_new_file_modal_window,
    new_folder_modal_window::draw_new_folder_modal_window,
    new_page_modal_window::draw_new_page_modal_window,
    rename_modal_window::draw_rename_modal_window,
};

pub fn draw_modal_window(ui: &egui::Ui, state: &mut State) {
    let mut modal_window = state.modal_window_manager.modal_window.take();
    // println!("modal w indow {:?}", modal_window);
    match modal_window {
        ModalWindow::None => {}
        ModalWindow::Taken => {}
        ModalWindow::NewProject(ref mut new_project_modal_window) => {
            let screen = ui.max_rect();

            ui.painter()
                .rect_filled(screen, 0.0, egui::Color32::from_black_alpha(50));

            draw_new_project_modal_window(ui, state, new_project_modal_window)
        }
        ModalWindow::NewFolder(ref mut new_folder_modal_window) => {
            let screen = ui.max_rect();

            ui.painter()
                .rect_filled(screen, 0.0, egui::Color32::from_black_alpha(50));
            draw_new_folder_modal_window(ui, state, new_folder_modal_window);
        }
        ModalWindow::NewFile(ref mut new_file_modal_window) => {
            let screen = ui.max_rect();

            ui.painter()
                .rect_filled(screen, 0.0, egui::Color32::from_black_alpha(50));
            draw_new_file_modal_window(ui, state, new_file_modal_window);
        }
        ModalWindow::Rename(ref mut modal) => {
            let screen = ui.max_rect();

            ui.painter()
                .rect_filled(screen, 0.0, egui::Color32::from_black_alpha(50));
            draw_rename_modal_window(ui, state, modal);
        }
        ModalWindow::NewPage(ref mut modal) => {
            let screen = ui.max_rect();

            ui.painter()
                .rect_filled(screen, 0.0, egui::Color32::from_black_alpha(50));
            draw_new_page_modal_window(ui, state, modal);
        }
    }
    if state.modal_window_manager.modal_window == ModalWindow::Taken {
        state.modal_window_manager.modal_window = modal_window;
    }
}
