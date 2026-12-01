use eframe::egui;
use fastnote_state::state::State;

use crate::{menu::draw_menu, ribbon::draw_ribbon};

pub fn draw_top_bar(ui: &mut egui::Ui, state: &mut State) {
    egui::Panel::top("top_panel").show(ui, |ui| {
        //.frame(egui::Frame{fill: Color32::fromrgb(255, 0, 0), ..Default..default()})
        draw_menu(ui, state);
        ui.add_space(state.theme.space_between_menu_and_ribbon);
        draw_ribbon(ui, state);
    });
}
