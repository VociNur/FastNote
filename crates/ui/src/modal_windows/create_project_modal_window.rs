use std::path::PathBuf;

use eframe::egui;
use fastnote_domain::modal_windows::modal_window::{ModalWindow, NewProjectModalWindow};
use fastnote_state::state::State;



pub fn draw_new_project_modal_window(
    ui: &egui::Ui,
    state: &mut State,
    new_project_modal_window: &mut NewProjectModalWindow,
) {
    egui::Modal::new(egui::Id::new("new_project_modal")).show(ui, |ui| {
        ui.heading("New project");

        ui.label("Project name :");
        let response = ui.text_edit_singleline(&mut new_project_modal_window.name);

        ui.label("Couleur :");
        ui.color_edit_button_srgba(&mut new_project_modal_window.color);

        ui.separator();

        ui.horizontal(|ui: &mut egui::Ui| {
            let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

            if ui.button("Créer").clicked() || enter {
                state.user_created_project(new_project_modal_window);
                state.modal_window_manager.modal_window = ModalWindow::None;
            }
            if ui.button("Annuler").clicked() {
                state.modal_window_manager.modal_window = ModalWindow::None;
            }
        });
    });
}
