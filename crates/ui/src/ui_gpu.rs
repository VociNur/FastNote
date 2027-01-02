use std::path::Path;

use eframe::egui;
use fastnote_domain::geometry::rect_points_to_pixels;
use fastnote_gpu::main_gpu::draw_gpu;
use fastnote_state::state::State;

pub fn draw_ui_gpu(ui: &mut egui::Ui, state: &mut State) {
    if state.opened_projects.loaded_page.is_some() {
        egui::CentralPanel::default().show(ui, |ui| {
            let rect = ui.available_rect_before_wrap();
            let pixel_rect = rect_points_to_pixels(rect, ui.pixels_per_point());
            state.gpu_rect_pix = Some(pixel_rect);
            state.gpu_rect_egui = Some(rect);

            ui.painter().rect_filled(rect, 0.0, egui::Color32::WHITE);
            let painter = ui.painter();

            let zoom = state.gpu_view.get_zoom();
            let offset = state.gpu_view.top_left; // le décalage actuel

            // Lignes horizontales tous les 50 pixels (dans l'espace canvas)
            let line_spacing = 50.0 * zoom / ui.pixels_per_point();
            let start_y = rect.min.y - (offset.y * zoom / ui.pixels_per_point()) % line_spacing;
            let mut y = start_y;
            while y < rect.max.y {
                painter.line_segment(
                    [egui::pos2(rect.min.x, y), egui::pos2(rect.max.x, y)],
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(200, 210, 255)),
                );
                y += line_spacing / ui.pixels_per_point();
            }

            // Marge verticale rouge
            let margin_x = rect.min.x + 80.0 * zoom - offset.x * zoom / ui.pixels_per_point();
            if margin_x > rect.min.x && margin_x < rect.max.x {
                painter.line_segment(
                    [
                        egui::pos2(margin_x, rect.min.y),
                        egui::pos2(margin_x, rect.max.y),
                    ],
                    egui::Stroke::new(1.5_f32, egui::Color32::from_rgb(255, 100, 100)),
                );
            }
            // chunks
            let line_spacing = 1000.0 * zoom;
            let start_y = rect.min.y - (offset.y * zoom / ui.pixels_per_point()) % line_spacing;
            let mut y = start_y;
            while y < rect.max.y {
                painter.line_segment(
                    [egui::pos2(rect.min.x, y), egui::pos2(rect.max.x, y)],
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0, 255, 0)),
                );
                y += line_spacing / ui.pixels_per_point();
            }
            let line_spacing = 2000.0 * zoom;
            let start_x = rect.min.x - (offset.x * zoom / ui.pixels_per_point()) % line_spacing;
            let mut x = start_x;
            while x < rect.max.x {
                painter.line_segment(
                    [egui::pos2(x, rect.min.y), egui::pos2(x, y)],
                    egui::Stroke::new(1.0_f32, egui::Color32::from_rgb(0, 255, 0)),
                );
                x += line_spacing / ui.pixels_per_point();
            }

            if let (Some(start), Some(current)) =
                (state.start_pos_touchpad_pix, state.current_pos_touchpad_pix)
            {
                println!("draw a blue rectangle");
                let selection = egui::Rect::from_two_pos(start, current);

                painter.rect_stroke(
                    selection,
                    0.0,
                    egui::Stroke::new(2.0, egui::Color32::from_rgb(0, 150, 255)), // bleu
                    egui::StrokeKind::Outside,
                );

                painter.rect_filled(
                    selection,
                    0.0,
                    egui::Color32::from_rgba_unmultiplied(0, 150, 255, 40), // bleu transparent
                );
            }
            //embed
            // state.opened_projects.loaded_page.as_ref().unwrap().show(ui, &state.gpu_view, &rect);

            let gpu_view = state.gpu_view.clone();
            if let Some(lp) = state.opened_projects.loaded_page.as_mut() {
                lp.show(ui, &gpu_view, &rect);
            } // gpu
            draw_gpu(ui, state, rect);

            draw_around_image(ui, state);

            // gpu
            // -------------- DEBUG -----------

            // let strokes = app.state.current_file
            //     .as_ref()
            //     .map(|f| f.strokes.clone())
            //     .unwrap_or_default();
            // for stroke in &strokes {
            //     let zoom   = app.state.gpu_view.zoom;
            //     let offset = app.state.gpu_view.top_left;

            //     let screen_min = rect.min + egui::vec2(
            //         (stroke.bbox.min.x - offset.x) * zoom,
            //         (stroke.bbox.min.y - offset.y) * zoom,
            //     );
            //     let screen_max = rect.min + egui::vec2(
            //         (stroke.bbox.max.x - offset.x) * zoom,
            //         (stroke.bbox.max.y - offset.y) * zoom,
            //     );

            //     painter.rect_stroke(
            //         egui::Rect::from_min_max(screen_min, screen_max),
            //         0.0,
            //         egui::Stroke::new(1.0, egui::Color32::RED),
            //         egui::StrokeKind::Outside,
            //     );
            // }
        });
    }
}
fn draw_around_image(ui: &mut egui::Ui, state: &mut State) {
    let Some(lp) = state.opened_projects.loaded_page.as_ref() else {
        return;
    };
    let Some(image_path) = lp.current_image.as_ref() else {
        return;
    };
    let Some(image) = lp.embed.get_image_from_path(image_path) else {
        return;
    };

    let ppp = ui.pixels_per_point();
    let zoom = state.gpu_view.get_zoom();
    let top_left = state.gpu_view.top_left;
    let rect = ui.min_rect();
    let screen_pos = rect.min + (image.pos - top_left) * zoom / ppp;
    let size = image.size * zoom / ppp;
    let image_rect = egui::Rect::from_min_size(screen_pos, size);

    let painter = ui.painter();
    // cadre autour de l'image sélectionnée
    painter.rect_stroke(
        image_rect,
        2.0,
        egui::Stroke::new(2.0, egui::Color32::from_rgb(255, 165, 0)), // orange
        egui::StrokeKind::Middle,
    );
    // poignées aux 4 coins (pour déplacer / redimensionner)
    let r = 5.0;
    for corner in [
        image_rect.left_top(),
        image_rect.right_top(),
        image_rect.right_bottom(),
        image_rect.left_bottom(),
    ] {
        painter.circle_filled(corner, r, egui::Color32::WHITE);
        painter.circle_stroke(
            corner,
            r,
            egui::Stroke::new(1.5, egui::Color32::from_rgb(255, 165, 0)),
        );
    }
}
