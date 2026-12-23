use std::path::PathBuf;

use eframe::egui::{self, Color32};

use egui::RichText;
use fastnote_domain::{
    modal_window::{
        ModalWindow, NewFileModalWindow, NewFolderModalWindow, NewPageModalWindow,
        NewProjectModalWindow, RenameModalWindow,
    },
    model::{
        fastnote_file::FastnoteFile,
        fastnote_folder::FastnoteFolder,
        fastnote_folderentry::FolderEntry,
        fastnote_project::{FastnoteProject, ItemType}, fastnote_project_manager::find_file_mut,
    },
};
use fastnote_state::state::{MenuMode, State};
use fastnote_tree::tree::Tree;


pub fn draw_left(ui: &mut egui::Ui, state: &mut State) {
    egui::Panel::left("left_panel")
        .resizable(true)
        .show(ui, |ui| {
            //.frame(egui::Frame{fill: Color32::fromrgb(255, 0, 0), ..Default..default()})
            match state.get_menu() {
                MenuMode::File => draw_file_menu_left(ui, state),

                _ => draw_home_menu_left(ui, state),
            }
        });

    if state.show_left
        && state.get_menu() != MenuMode::File
        && !state.opened_projects.current_fastnote_file.is_none()
    {
        egui::Panel::left("left_panel_secondary")
            .resizable(true)
            .show(ui, |ui| {
                draw_page_menu_left(ui, state);
            });
    }
    // Second panneau à gauche (comme OneNote)
}

//FILE
pub fn draw_file_menu_middle(ui: &mut egui::Ui, state: &mut State) {
    let mut opt_to_remove = None;
    ui.vertical(|ui| {
        for project in &mut state.opened_projects.projects {
            egui::Frame {
                fill: state
                    .theme
                    .ribbon_bg
                    .lerp_to_gamma(project.get_color(), project.get_color().intensity()),
                stroke: egui::Stroke::NONE, // pas de bordure
                corner_radius: egui::CornerRadius {
                    nw: 10,
                    ne: 10,
                    sw: 10,
                    se: 10,
                },
                inner_margin: egui::Margin {
                    left: 5,
                    right: 5,
                    top: 5,
                    bottom: 5,
                },
                outer_margin: egui::Margin {
                    left: 5,
                    right: 5,
                    top: 5,
                    bottom: 5,
                },
                ..Default::default()
            }
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let notebook_icon =
                        egui::Image::new(&state.icons.notebook).fit_to_original_size(0.1);
                    ui.add(notebook_icon);
                    // let text_pen =
                    //     RichText::new(project.get_name()).color(app.state.theme.ribbon_fg);
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| {
                            let mut name = project.get_name().to_string();
                            if ui.text_edit_singleline(&mut name).changed() {
                                project.set_name(name).unwrap();
                            }
                            let mut color = project.get_color();
                            if ui.color_edit_button_srgba(&mut color).changed() {
                                project.set_color(color).unwrap();
                            }

                            let icon = egui::Image::new(&state.icons.cross_folder)
                                .fit_to_exact_size(egui::vec2(24.0, 24.0));
                            let cross_button =
                                ui.add_sized([24.0, 24.0], egui::Button::image(icon).frame(false));
                            if cross_button.clicked() {
                                opt_to_remove = Some(project.path.clone());
                            }
                        });
                        let path_str = project
                            .path
                            .canonicalize()
                            .unwrap_or(project.path.clone())
                            .to_string_lossy()
                            .to_string();
                        let path_text = RichText::new(path_str).color(state.theme.ribbon_fg);
                        ui.label(path_text);
                    });
                });
            });
        }
    });
    if let Some(path_to_remove) = opt_to_remove {
        println!("Removeing project: {path_to_remove:?}");
        let res = state
            .opened_projects
            .unload_fastnote_project_from_path(path_to_remove);
    }
}
pub fn draw_file_menu_left(ui: &mut egui::Ui, state: &mut State) {
    ui.vertical(|ui| {
        ui.add_space(10f32);
        let new_folder_icon =
            egui::Image::new(&state.icons.plus).fit_to_exact_size(egui::vec2(32.0, 32.0));
        let new_folder_button = ui.add_sized(
            [32.0, 32.0],
            egui::Button::image(new_folder_icon).frame(false),
        );
        if new_folder_button.clicked() {
            if let Ok(path) = state.storage.get_default_project_folder() {
                if let Some(path) = rfd::FileDialog::new().set_directory(path).pick_folder() {
                    let dialog = NewProjectModalWindow {
                        path,
                        name: "".to_owned(),
                        color: Color32::BLACK,
                    };
                    state.modal_window_manager.modal_window = ModalWindow::NewProject(dialog);
                }
            } else {
                todo!()
            }
        }
        ui.add_space(10f32);
        let open_folder_icon =
            egui::Image::new(&state.icons.open_folder).fit_to_exact_size(egui::vec2(32.0, 32.0));
        let open_folder_button = ui.add_sized(
            [32.0, 32.0],
            egui::Button::image(open_folder_icon).frame(false),
        );
        if open_folder_button.clicked() {
            if let Ok(path) = state.storage.get_default_project_folder() {
                if let Some(path) = rfd::FileDialog::new().set_directory(path).pick_folder() {
                    state.user_opened_project(path);
                }
            } else {
                todo!();
            }
        }

        ui.add_space(10f32);
        let manage_icon =
            egui::Image::new(&state.icons.open_folder).fit_to_exact_size(egui::vec2(32.0, 32.0));
        let manage_button =
            ui.add_sized([32.0, 32.0], egui::Button::image(manage_icon).frame(false));
        if manage_button.clicked() {
            if let Ok(path) = state.storage.get_default_project_folder() {
                let res = std::process::Command::new("xdg-open").arg(&path).spawn();
                if res.is_err() {
                    println!("Could not lauch xdg-open")
                }
            } else {
                todo!();
            }
        }
        if open_folder_button.hovered() {
            ui.painter().rect_filled(
                open_folder_button.rect,
                4.0,
                egui::Color32::from_white_alpha(100),
            );
        }
        if new_folder_button.hovered() {
            ui.painter().rect_filled(
                new_folder_button.rect,
                4.0,
                egui::Color32::from_white_alpha(100),
            );
        }
        if manage_button.hovered() {
            ui.painter().rect_filled(
                manage_button.rect,
                4.0,
                egui::Color32::from_white_alpha(100),
            );
        }
    });
}

//HOME
pub fn draw_home_menu_left(ui: &mut egui::Ui, state: &mut State) {
    let show_menu_button =
        egui::Image::new(&state.icons.plus).fit_to_exact_size(egui::vec2(32.0, 32.0));
    let show_menu_button = ui.add_sized(
        [32.0, 32.0],
        egui::Button::image(show_menu_button).frame(false),
    );
    if show_menu_button.clicked() {
        state.show_left = !state.show_left;
    }
    if !state.show_left {
        return;
    }
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            show_notebooks(ui, state);
        });
}
pub fn show_notebooks(ui: &mut egui::Ui, state: &mut State) {
    // let mut flat = Vec::new();
    // for project in state.opened_projects.clone().projects.iter() {
    //  flatten_project(project, &mut flat);
    // }
    let mut tree = Tree::new(&state.opened_projects.projects.clone());
    tree.draw(ui,&mut state.opened_projects, &mut state.error_manager, &mut state.modal_window_manager, &state.icons);
}




pub fn draw_page_menu_left(ui: &mut egui::Ui, state: &mut State) {
    // On récupère juste le path du fichier
    let Some(path_file) = state.opened_projects.current_fastnote_file.clone() else {
        return;
    };

    // On récupère le fichier (emprunt mutable court)
    let Some(file) = find_file_mut(&mut state.opened_projects, path_file.clone()) else {
        state.error_manager.push_minute_error(ui, "Could not load file for left page menu.");
        return;
    };

    // --- 1) On clone les pages AVANT la closure ---
    let mut pages: Vec<(PathBuf, String)> = file
        .children
        .iter()
        .map(|entry| {
            (
                entry.path.clone(),
                entry
                    .path
                    .file_name()
                    .unwrap_or_default()
                    .to_str()
                    .unwrap()
                    .to_owned(),
            )
        })
        .collect();
    ui.vertical(|ui| {
        ui.heading("Pages");
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            // Bouton + Page (juste un print)
            if ui.button("+ Page").clicked() {
                println!("(DEBUG) Create page");
                state.modal_window_manager.modal_window = ModalWindow::NewPage(NewPageModalWindow {
                    parent: state.opened_projects.current_fastnote_file.clone().unwrap(),
                    folder_name: "".to_owned(),
                    display_name: "".to_owned(),
                })
            }

            // Bouton + Page (juste un print)
            if ui.button("Reload Page").clicked() {
                println!("(DEBUG) Reload page");
                state.opened_projects.loaded_page.as_mut().unwrap().clear_buffer_finished = true;
                state.opened_projects.loaded_page.as_mut().unwrap().clear_buffer_current = true;
            }
        });
        ui.separator();

        // --- 2) DnD sur les pages clonées ---
        let response = egui_dnd::dnd(ui, "pages_dnd").show_vec(
            &mut pages,
            |ui, (path, name), handle, _state| {
                ui.horizontal(|ui| {
                    handle.ui(ui, |ui| {
                        let label = egui::RichText::new(name.clone())
                            .size(18.0)
                            .color(Color32::BLACK);

                        let response = ui.add(egui::Label::new(label).sense(egui::Sense::click()));

                        // Clic gauche → print
                        if response.clicked() {
                            println!("(DEBUG) Opening page: {}", name);
                            // app.state.current_fastnote_page = Some(path.clone());
                            state.opened_projects.open_page(&mut state.gpu_view,path.clone());
                        }

                        // Clic droit → print
                        response.context_menu(|ui| {
                            if ui.button("✏ Renommer").clicked() {
                                println!("(DEBUG) Rename page: {}", name);
                                ui.close();
                            }

                            if ui.button("🗑 Supprimer").clicked() {
                                println!("(DEBUG) Delete page: {}", name);
                                ui.close();
                            }
                        });
                    });
                });
            },
        );

        // On peut print le résultat du DnD
        if response.is_drag_finished() {
            // println!("(DEBUG) Pages reordered:");
            // for (i, (_, name)) in pages.iter().enumerate() {
            //     println!("  {} → {}", i, name);
            // }
            //
            //
            //Over file, permit to drop the last one
            let Some(file) = find_file_mut(&mut state.opened_projects, path_file.clone()) else {
                state.error_manager.push_minute_error(ui, "Could not load file for left page menu.");
                return;
            };
            file.manifest.order = pages.into_iter().map(|(_, n)| n).collect();
            file.update_page_order();
        }
    });
}
