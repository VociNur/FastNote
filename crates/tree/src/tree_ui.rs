use eframe::egui;
use fastnote_domain::model::fastnote_project::ItemType;
use fastnote_state::state::{
    create_fastnote_file, create_fastnote_folder, delete_fastnote, find_folder_mut,
    find_project_mut, rename_fastnote, State,
};

use crate::{
    tree::{toggle_item_open, Tree},
    tree_item::TreeItem,
};
impl Tree {
    pub fn draw_tree(&self, ui: &mut egui::Ui, state: &mut State) {
        //, flat: &mut Vec<TreeItem>, state: &mut State
        let response = egui_dnd::dnd(ui, "fastnote_tree").show_vec(
            &self.content,
            |ui, item, handle, _state| {
                ui.horizontal(|ui| {
                    ui.add_space(item.depth as f32 * 20.0);

                    if item.kind == ItemType::Project || item.kind == ItemType::Folder {
                        let open = if item.kind == ItemType::Project {
                            let project = find_project_mut(state, item.path.clone());
                            if project.is_none() {
                                state.push_minute_error(
                                    ui,
                                    format!("project is not find: {}", item.path.to_string_lossy()),
                                );
                                false
                            } else {
                                project.unwrap().manifest.is_open
                            }
                        } else {
                            let folder = find_folder_mut(state, item.path.clone());
                            if folder.is_none() {
                                state.push_minute_error(
                                    ui,
                                    format!("folder is not find: {}", item.path.to_string_lossy()),
                                );
                                false
                            } else {
                                folder.unwrap().manifest.is_open
                            }
                        };
                        let arrow_icon = if open {
                            &state.icons.bold_down_arrow
                        } else {
                            &state.icons.bold_right_arrow
                        };
                        let arrow =
                            egui::Image::new(arrow_icon).fit_to_exact_size(egui::vec2(16.0, 16.0));

                        let arrow_resp =
                            ui.add_sized([16.0, 16.0], egui::Button::image(arrow).frame(false));

                        if arrow_resp.clicked() {
                            toggle_item_open(state, item);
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
                                toggle_item_open(state, item);
                            }
                        }
                        response.context_menu(|ui| {
                            if ui.button("📁 Nouveau dossier").clicked() {
                                create_fastnote_folder(item.path.clone(), state);
                                ui.close();
                            }
                            if ui.button("📄 Nouveau fichier").clicked() {
                                create_fastnote_file(item.path.clone(), state);
                                ui.close();
                            }
                            if item.kind != ItemType::Project {
                                if ui.button("✏ Renommer").clicked() {
                                    rename_fastnote(item.path.clone(), state);
                                    ui.close();
                                }
                            }
                            if ui.button("🗑 Supprimer").clicked() {
                                delete_fastnote(item.path.clone(), state);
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
