use eframe::egui;
use fastnote_domain::{errors::error_manager::ErrorManager, icons::Icons, modal_windows::modal_window_manager::ModalWindowManager, model::{fastnote_project::ItemType, fastnote_project_manager::{OpenedProjectsManager, find_folder_mut, find_project_mut}}};

use crate::{
    tree::{toggle_item_open, Tree},
};

impl Tree {
    pub fn draw_tree(&mut self,
         ui: &mut egui::Ui,
         opened_project_manager: &mut OpenedProjectsManager,
         error_manager: &mut ErrorManager,
         modal_window_manager: &mut ModalWindowManager, icons: &Icons) {
        //, flat: &mut Vec<TreeItem>, state: &mut State
        let response = egui_dnd::dnd(ui, "fastnote_tree").show_vec(
            &mut self.content,
            |ui, item, handle, _state| {
                ui.horizontal(|ui| {
                    ui.add_space(item.depth as f32 * 20.0);

                    if item.kind == ItemType::Project || item.kind == ItemType::Folder {
                        let open = if item.kind == ItemType::Project {
                            let project = find_project_mut(opened_project_manager, item.path.clone());
                            if project.is_none() {
                                error_manager.push_minute_error(
                                    ui,
                                    format!("project is not find: {}", item.path.to_string_lossy()),
                                );
                                false
                            } else {
                                project.unwrap().manifest.is_open
                            }
                        } else {
                            let folder = find_folder_mut(opened_project_manager, item.path.clone());
                            if folder.is_none() {
                                error_manager.push_minute_error(
                                    ui,
                                    format!("folder is not find: {}", item.path.to_string_lossy()),
                                );
                                false
                            } else {
                                folder.unwrap().manifest.is_open
                            }
                        };
                        let arrow_icon = if open {
                            &icons.bold_down_arrow
                        } else {
                            &icons.bold_right_arrow
                        };
                        let arrow =
                            egui::Image::new(arrow_icon).fit_to_exact_size(egui::vec2(16.0, 16.0));

                        let arrow_resp =
                            ui.add_sized([16.0, 16.0], egui::Button::image(arrow).frame(false));

                        if arrow_resp.clicked() {
                            toggle_item_open(opened_project_manager, item, error_manager);
                        }
                    } else {
                        ui.add_space(16.);
                    }
                    handle.ui(ui, |ui| {
                        let label = egui::RichText::new(&item.name)
                            .size(18.0)
                            .color(egui::Color32::BLACK);

                        let response = ui.add(egui::Label::new(label).sense(egui::Sense::click()));
                        if response.clicked() {
                            if item.kind == ItemType::File {
                                toggle_item_open(opened_project_manager, item, error_manager);
                            }
                        }
                        response.context_menu(|ui| {
                            if ui.button("📁 Nouveau dossier").clicked() {
                                modal_window_manager.create_fastnote_folder(item.path.clone());
                                ui.close();
                            }
                            if ui.button("📄 Nouveau fichier").clicked() {
                                modal_window_manager.create_fastnote_file(item.path.clone());
                                ui.close();
                            }
                            if item.kind != ItemType::Project {
                                if ui.button("✏ Renommer").clicked() {
                                    modal_window_manager.rename_fastnote(item.path.clone());
                                    ui.close();
                                }
                            }
                            if ui.button("🗑 Supprimer").clicked() {
                                modal_window_manager.delete_fastnote(item.path.clone());
                                ui.close();
                            }
                            // if arrow.clicked() {
                            // toggle_item_open(app, item);
                        });
                    });
                });
            },
        );
        if response.is_drag_finished() {
            // let old_index = response.drag_source_index().unwrap();
            // let new_index = response.drag_target_index().unwrap();

            // let old_parent = flat[old_index].parent_path.clone();
            // let new_parent = flat[new_index].parent_path.clone();
        }
    }
}
