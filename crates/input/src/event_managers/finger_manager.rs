use arboard::Clipboard;
use eframe::egui::{self, Event, Pos2, TouchId};
use fastnote_state::state::State;

pub struct Finger {
    pub id: TouchId,
    pub begin_pos: Pos2,
    pub tap: bool,
}

pub struct UserInputs {
    pub fingers: Vec<Finger>,
}

impl Default for UserInputs {
    fn default() -> Self {
        Self { fingers: vec![] }
    }
}

pub struct FingerManager {
    pub user_inputs: UserInputs,
}

impl Default for FingerManager {
    fn default() -> Self {
        Self {
            user_inputs: UserInputs::default(),
        }
    }
}

impl FingerManager {
    pub fn manage_events(
        self: &mut Self,
        state: &mut State,
        event: Event,
        ppp: f32,
        ctx: &egui::Context,
    ) {
        match event {
            //on évite ce cas là, egui plante si il y a du texte.
            // egui::Event::Paste(_text) => {
            //
            // }
            egui::Event::Key {
                key,
                physical_key: _,
                pressed,
                repeat: _,
                modifiers,
            } => {
                // println!("pressed: {}", pressed);
                // println!("key name: {}", key.name());
                // println!("ctrl: {}", modifiers.ctrl);
                //on préfère détecter le cas pressed = false, car sinon egui bloque l’action
                if !pressed && modifiers.ctrl && key.eq(&egui::Key::V) {
                    // println!("OK !");
                    if let Ok(mut cb) = Clipboard::new() {
                        match cb.get_image() {
                            Ok(img) => {
                                println!(
                                    "image collée : {}x{} px, {} octets",
                                    img.width,
                                    img.height,
                                    img.bytes.len()
                                );

                                // 1) bytes RGBA du presse-papiers → PNG en mémoire (Vec<u8>)
                                let rgba_opt = image::RgbaImage::from_raw(
                                    img.width as u32,
                                    img.height as u32,
                                    img.bytes.to_vec(),
                                );
                                let Some(rgba) = rgba_opt else {
                                    println!("rgba failed");
                                    return;
                                };
                                println!("rgba succeed !");
                                let width = rgba.width() as f32;
                                let height = rgba.height() as f32;

                                let mut png_bytes: Vec<u8> = Vec::new();
                                let image_error = image::DynamicImage::ImageRgba8(rgba).write_to(
                                    &mut std::io::Cursor::new(&mut png_bytes),
                                    image::ImageFormat::Png,
                                );
                                if image_error.is_err() {
                                    println!("image error failed");
                                    return;
                                };

                                println!("got image !");

                                if let Some(loaded_page) = &mut state.opened_projects.loaded_page {
                                    println!("enter if !");
                                    //cette ligne fait buguer ???
                                    // let mouse_pos_egui = ctx.input(|i| i.pointer.hover_pos());
                                    //deux trois opérations à faire sur mouse_pos_egui

                                    println!("adding image");
                                    loaded_page.add_image(
                                        ctx,
                                        png_bytes,
                                        egui::Pos2::new(0., 0.),
                                        egui::Vec2::new(width, height),
                                    );
                                    println!("image added");
                                } else {
                                    state
                                        .error_manager
                                        .push_unsafe_minute_error("Aucune page n’est ouverte");
                                }
                                // let tex = ui.ctx().load_texture("clipboard_img", color_image, Default::default());
                                // puis ui.image(tex) quelque part
                            }
                            Err(_) => {
                                // osef
                                match cb.get_text() {
                                    Ok(text) => {
                                        println!("text: {}", text);
                                    }
                                    Err(_) => {
                                        println!("could not retrieve neither text nor image");
                                    }
                                }
                            }
                        }
                    } else {
                        state.error_manager.push_unsafe_minute_error(
                            "Clipboard is not supported on this device !",
                        );
                    }
                }
            }
            egui::Event::Touch {
                device_id: _device_id,
                id,
                phase,
                pos,
                force: _force,
            } => {
                // println!("event {:?}", event);
                match phase {
                    egui::TouchPhase::Start => {
                        let mut finger = Finger {
                            id,
                            begin_pos: pos,
                            tap: true,
                        };
                        self.on_finger_start(state, &mut finger);
                        self.user_inputs.fingers.push(finger);
                    }

                    egui::TouchPhase::Move => {
                        let opt_finger_id =
                            self.user_inputs.fingers.iter().position(|f| f.id == id);
                        if let Some(finger_id) = opt_finger_id {
                            // let finger = &mut self.user_inputs.fingers[finger_id].clone();
                            self.on_finger_move(state, finger_id, pos, ppp);
                            self.user_inputs.fingers[finger_id].begin_pos = pos;
                        }
                    }

                    egui::TouchPhase::End | egui::TouchPhase::Cancel => {
                        // println!("Touchphase cancel ?? {:?}", event);
                        let opt_finger_id =
                            self.user_inputs.fingers.iter().position(|f| f.id == id);
                        if let Some(finger_id) = opt_finger_id {
                            self.on_finger_end(state, finger_id, pos);
                        }
                        self.user_inputs.fingers.retain(|f| f.id != id);
                    }
                }
            }
            // // egui::Event::PointerMoved(pos) => {}
            // egui::Event::PointerMoved(pos) => {
            //     println!("pos {}", pos);
            // }
            // egui::Event::Zoom(z) => {
            //     println!("zoom: {:?}", z);
            // }
            // egui::Event::MouseWheel {
            //     unit,
            //     delta,
            //     phase,
            //     modifiers,
            // } => {
            //     println!(
            //         "mousewheel: {:?} {} {:?} {:?}",
            //         unit, delta, phase, modifiers
            //     );
            // }
            _ => {
                // #[cfg(feature = "debug-input")]
                // println!("event {:?}", event);
            }
        }
    }

    pub fn nbr_finger(self: &mut Self) -> usize {
        self.user_inputs.fingers.len()
    }

    pub fn on_finger_start(self: &mut Self, _state: &mut State, _finger: &mut Finger) {}

    pub fn on_finger_move(
        self: &mut Self,
        state: &mut State,
        finger_id: usize,
        new_pos: Pos2,
        ppp: f32,
    ) {
        if !(state.app_have_focus) || !state.gpu_rect_egui.map_or(false, |r| r.contains(new_pos)) {
            return;
        }
        let nbr_finger = self.nbr_finger();
        {
            let last_finger = &mut self.user_inputs.fingers[finger_id];
            last_finger.tap = false;
        }
        if nbr_finger == 1 {
            // println!("delta: {}", new_pos - last_finger.pos);
            let last_finger = &mut self.user_inputs.fingers[finger_id];
            state
                .gpu_view
                .move_top_left(new_pos - last_finger.begin_pos, ppp);
        }

        if nbr_finger == 2 {
            let (last_finger, other) = (
                &self.user_inputs.fingers[finger_id],
                &self.user_inputs.fingers[1 - finger_id],
            );
            state
                .gpu_view
                .pinch(new_pos, last_finger.begin_pos, other.begin_pos);
        }
    }

    pub fn on_finger_end(self: &mut Self, state: &mut State, finger_id: usize, end_pos: Pos2) {
        if !(state.app_have_focus) || !state.gpu_rect_egui.map_or(false, |r| r.contains(end_pos)) {
            return;
        }
        let finger = &mut self.user_inputs.fingers[finger_id];
        if finger.tap {
            // println!("finger tap !");
            let Some(gpu_rect_pix) = state.gpu_rect_pix else {
                return;
            };
            //
            if let Some(loaded_page) = &mut state.opened_projects.loaded_page {
                loaded_page.tap(
                    state.gpu_view.top_left
                        + (finger.begin_pos * state.ppp - gpu_rect_pix.left_top())
                            / state.gpu_view.get_zoom(),
                );
            }
        }
    }
}
