use eframe::egui::{self, Color32};
use fastnote_domain::{
    modal_windows::modal_window::{ModalWindow, NewFileModalWindow},
    model::fastnote_file::FastnoteFile,
    names::is_valid_folder_name,
};
use fastnote_io::folder_exists;
use fastnote_state::state::State;

pub fn draw_new_file_modal_window(
    ui: &egui::Ui,
    state: &mut State,
    modal: &mut NewFileModalWindow,
) {
    egui::Modal::new(egui::Id::new("new_file_modal")).show(ui, |ui| {
        ui.heading("Nouveau fichier");
        if modal.folder_name.is_empty() {
            //osef pas d’erreur ici
        } else if !is_valid_folder_name(&modal.folder_name) {
            // draw_error_banner(ui, "Caractère non valide dans le nom de fichier");
            state.error_manager.push_instant_error("Caractère non valide dans le nom de fichier");
        } else if folder_exists(&modal.parent, &modal.folder_name) {
            // draw_error_banner(ui, "Un fichier portant ce nom existe déjà");
            state.error_manager.push_instant_error("Un fichier portant ce nom existe déjà");
        }
        ui.label("Nom du fichier (obligatoire) :");
        ui.text_edit_singleline(&mut modal.folder_name);

        ui.label("Nom personnalisé (facultatif) :");
        ui.text_edit_singleline(&mut modal.display_name);

        ui.separator();

        ui.horizontal(|ui| {
            if ui.button("Créer").clicked() {
                // Validation
                if !is_valid_folder_name(&modal.folder_name) {
                    return;
                }

                if folder_exists(&modal.parent, &modal.folder_name) {
                    return;
                }

                // Création dossier
                let folder_path = modal.parent.join(&modal.folder_name);
                std::fs::create_dir_all(&folder_path).ok();

                // Création manifest
                let file_response = FastnoteFile::create_blank(
                    folder_path,
                    modal.folder_name.clone(),
                    Color32::BLUE,
                    state.storage.clone(),
                );
                match file_response {
                    Ok(file) => {
                        let save_response = state.storage.save_file_file(&file);
                        if let Err(err) = save_response {
                            state.error_manager.push_instant_error(err.to_string());
                        }
                    }
                    Err(err) => {
                        state.error_manager.push_instant_error(err.to_string());
                    }
                }

                state.reload_current_project();
                state.modal_window_manager.modal_window = ModalWindow::None;
            }

            if ui.button("Annuler").clicked() {
                state.modal_window_manager.modal_window = ModalWindow::None;
            }
        });
    });
}
