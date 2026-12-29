use std::path::PathBuf;

use eframe::egui::{self, Color32};
use fastnote_domain::{
    modal_windows::modal_window::{ModalWindow, NewPageModalWindow},
    model::fastnote_page::FastnotePage,
    names::is_valid_folder_name,
    storage::SharedStorage,
};
use fastnote_io::folder_exists;
use fastnote_state::state::State;

pub fn draw_new_page_modal_window(
    ui: &egui::Ui,
    state: &mut State,
    modal: &mut NewPageModalWindow,
) {
    egui::Modal::new(egui::Id::new("new_file_modal")).show(ui, |ui| {
        if modal.folder_name.is_empty() {
            //osef pas d’erreur ici
        } else if !is_valid_folder_name(&modal.folder_name) {
            // draw_error_banner(ui, "Caractère non valide dans le nom de fichier");
            state.error_manager.push_instant_error("Caractère non valide dans le nom de fichier");
        } else if folder_exists(&modal.parent, &modal.folder_name) {
            // draw_error_banner(ui, "Un fichier portant ce nom existe déjà");
            state.error_manager.push_instant_error("Un fichier portant ce nom existe déjà");
        }

        ui.heading("Nouvelle page");
        ui.add_space(10.0);

        ui.label("Nom du fichier (obligatoire) :");
        ui.text_edit_singleline(&mut modal.folder_name);

        ui.label("Nom personnalisé (facultatif) :");
        ui.text_edit_singleline(&mut modal.display_name);

        ui.add_space(10.0);

        if ui.button("Créer").clicked() {
            // Ici tu feras la vraie création plus tard
            if !is_valid_folder_name(&modal.folder_name) {
                return;
            }

            if folder_exists(&modal.parent, &modal.folder_name) {
                return;
            }
            state.modal_window_manager.modal_window = ModalWindow::None;
            let create_response = create_fastnote_page(
                state.storage.clone(),
                &modal.parent,
                &modal.folder_name,
                &modal.display_name,
            );
            if let Err(err) = create_response {
                state.error_manager.push_unsafe_minute_error(format!(
                    "Could not create page: {}",
                    err.to_string()
                ));
            }
            state.reload_current_project();
        }

        if ui.button("Annuler").clicked() {
            state.modal_window_manager.modal_window = ModalWindow::None;
        }
    });
}
pub fn create_fastnote_page(
    storage: SharedStorage,
    parent: &PathBuf,
    folder_name: &str,
    display_name: &str,
) -> anyhow::Result<()> {
    let page_path = parent.join(folder_name);
    // 3. Créer le manifest.json
    let _page = FastnotePage::create_blank(
        storage,
        page_path,
        display_name.to_string(),
        Color32::from_rgb(200, 200, 200),
    )?;
    Ok(())
}
