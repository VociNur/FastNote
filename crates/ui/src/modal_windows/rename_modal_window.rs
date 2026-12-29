use eframe::egui;
use fastnote_domain::modal_windows::modal_window::{ModalWindow, RenameModalWindow};
use fastnote_state::state::State;

pub fn draw_rename_modal_window(ui: &egui::Ui, state: &mut State, modal: &mut RenameModalWindow) {
    egui::Modal::new(egui::Id::new("rename_modal")).show(ui, |ui| {
        ui.heading("Renommer");

        ui.label("Nouveau nom :");
        let response = ui.text_edit_singleline(&mut modal.new_name);

        ui.separator();

        ui.horizontal(|ui| {
            let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));

            if ui.button("Renommer").clicked() || enter {
                let new_path = modal.old_path.parent().unwrap().join(&modal.new_name);

                std::fs::rename(&modal.old_path, &new_path).ok();

                // Reload du projet
                state.reload_current_project();

                state.modal_window_manager.modal_window = ModalWindow::None;
            }

            if ui.button("Annuler").clicked() {
                state.modal_window_manager.modal_window = ModalWindow::None;
            }
        });
    });
}
