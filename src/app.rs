use chrono::Local;
use eframe::egui::{self, Pos2};
use fastnote_domain::{
    geometry::rect_points_to_pixels,
    icons::Icons,
    storage::{SharedStorage, Storage},
};
use fastnote_input::{
    event_managers::finger_manager::FingerManager,
    stylet::{stylet_inputs::spawn_pen_thread, stylet_manager::StyletManager},
};
use fastnote_io::{
    disk_storage::DiskStorage,
    persist::{create_backup_notes_directory, get_last_save},
};
use fastnote_state::state::{State, WindowState};
use fastnote_ui::{
    edition::open_edition_mode,
    ui::{draw_error_banner, draw_gui},
};
use std::{
    path::PathBuf,
    rc::Rc,
    sync::{Arc, Mutex},
    time::Duration,
};

/// We derive Deserialize/Serialize so we can persist app state on shutdown.
pub struct App {
    pub storage: SharedStorage,
    pub state: State,
    pub input_manager: FingerManager,
    pub stylet_manager: StyletManager,
    pub window_state: Arc<Mutex<WindowState>>,
    // pub last_pen_state: Option<PenState>,
}

#[derive(Default, Clone)]
pub struct PenState {
    pub pos: egui::Pos2,
    pub pressed: bool,
    pub pressure: f64,
}

impl App {
    fn default(icons: Icons) -> Self {
        let storage = Rc::new(DiskStorage::new());
        Self {
            storage: storage.clone(),
            state: State::load(storage.clone(), icons),
            window_state: Arc::new(Mutex::new(WindowState::default())),
            stylet_manager: StyletManager::default(),
            input_manager: FingerManager::default(),
        }
    }
    // Called once before the first frame.
    pub fn new(cc: &eframe::CreationContext<'_>, icons: Icons, width: u32, height: u32) -> Self {
        let mut app = App::default(icons);
        let wgpu_state = cc.wgpu_render_state.as_ref().unwrap();
        println!("msaa samples: {:?}", wgpu_state.target_format);
        app.state.x_screen_size = width;
        app.state.y_screen_size = height;
        spawn_pen_thread(
            Arc::clone(&app.window_state),
            Arc::clone(&app.stylet_manager.events),
            width,
            height,
            cc.egui_ctx.clone(),
        );
        Self::try_local_save(&app);
        app
    }

    fn should_backup_today(_app: &App) -> bool {
        let today = Local::now().date_naive();
        let last_save = get_last_save();

        println!("Last save {:?}\n Today {:?} ", last_save, today);

        match last_save {
            Some(last) => last != today,
            None => true, // aucune sauvegarde → on sauvegarde
        }
    }
    pub fn try_local_save(app: &App) {
        let should_save = Self::should_backup_today(app);
        println!("Should save: {}", should_save);
        if should_save {
            let res = create_backup_notes_directory();
            if let Err(err) = res {
                println!("{:?}", err);
            }
        }
    }

    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        let has_focus = ctx.input(|i| i.focused);
        self.state.app_have_focus = has_focus;
        #[cfg(feature = "debug-input")]
        println!("have focus: {}", has_focus);
        self.stylet_manager
            .manage_events(ctx, &mut self.state, &has_focus);
        // println!("has focus{}", has_focus);
        // if ctx.input(|i| i.key_pressed(egui::Key::S) && i.modifiers.ctrl) {
        //     println!("Save state");
        // }/
        // if ctx.input(|i| i.key_pressed(egui::Key::L) && i.modifiers.ctrl) {
        //     println!("Load state");
        // }
        // if ctx.input(|i| i.key_pressed(egui::Key::P) && i.modifiers.ctrl) {}
        // let window_pos = ctx
        //     .input(|i| i.viewport().outer_rect)
        //     .map(|r| r.min)
        //     .unwrap_or_else(|| {
        //         println!("zero");
        //         egui::Pos2::ZERO
        //     });
        //
        //
        #[cfg(feature = "debug-input")]
        {
            let left_down = ctx.input(|i| i.pointer.primary_down());
            let right_down = ctx.input(|i| i.pointer.secondary_down());
            let left_clicked = ctx.input(|i| i.pointer.primary_clicked());
            let right_clicked = ctx.input(|i| i.pointer.secondary_clicked());

            println!(
                "{} {} {} {}",
                left_down, right_down, left_clicked, right_clicked
            );
        }

        let window2 = frame.winit_window().unwrap().inner_position().unwrap();
        // println!("window_pos2: {:?}", window2);

        {
            let mut w = self.window_state.lock().unwrap();
            w.pos = Pos2::new(window2.x as f32, window2.y as f32);
            // w.ppp = ppp;
        };

        // le code appelle des ctx.input, on ne peut pas appeler des ctx.input dans un ctx.input, donc on est obligé de copier avant.
        let events = ctx.input(|i| i.events.clone());

        for event in events {
            // println!("Event : {:?}", event);
            let ppp = self.state.ppp;
            self.input_manager
                .manage_events(&mut self.state, event, ppp, &ctx);
        }
    }

    // / Ajoute une erreur qui dure X secondes
}

impl eframe::App for App {
    /// Called by the framework to save state before shutdown.
    fn save(&mut self, _storage: &mut dyn eframe::Storage) {
        // eframe::set_value(storage, eframe::APP_KEY, self);.clone()
    }

    /// Called each time the UI needs repainting, which may be many times per second.
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        self.update(ui.ctx(), frame);

        let rect = ui.available_rect_before_wrap();
        let pixel_rect = rect_points_to_pixels(rect, ui.pixels_per_point());
        self.state.top_level_rect_egui = Some(rect);
        // self.state.top_level_rect_pix = Some(pixel_rect);

        // println!("viewport {}", ViewportId::ROOT);
        self.state.debug_info.lines = vec![];
        // ui.ctx().set_cursor_icon(self.state.cursor_icon);
        // println!("{}", self.stylet_manager.stylet.pressed);

        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = egui::Color32::from_rgb(77, 79, 83);
        ui.ctx().set_visuals(visuals);
        draw_gui(ui, &mut self.state);
        if self.state.edition_open {
            open_edition_mode(
                &mut self.state.theme,
                ui.ctx(),
                &mut self.state.edition_open,
            );
        }

        //Error
        // I’m not sure about how timed errors would act.
        let cpy = std::mem::take(&mut self.state.error_manager.errors);
        for (j, error) in cpy.into_iter().enumerate() {
            draw_error_banner(ui, &error.message, j);
            if error.is_active() {
                self.state.error_manager.errors.push(error);
            }
        }

        //Debug
        self.state.ppp = ui.pixels_per_point();
        egui::Window::new("Debug Panel")
            .anchor(egui::Align2::RIGHT_TOP, egui::vec2(-10.0, 10.0))
            .collapsible(false)
            .resizable(true)
            .default_width(250.0)
            .default_height(200.0)
            .show(ui.ctx(), |ui| {
                ui.visuals_mut().override_text_color = Some(egui::Color32::WHITE);
                ui.visuals_mut().panel_fill = egui::Color32::from_black_alpha(180);

                ui.vertical(|ui| {
                    for line in &self.state.debug_info.lines {
                        ui.label(line);
                    }
                });
            });

        // if self.stylet_manager.stylet.pressed {
        //     ui.ctx().input_mut(|i| {
        //         i.pointer = egui::PointerState::default(); // efface le pointer souris
        //     });

        //     ui.ctx().set_cursor_icon(egui::CursorIcon::None);
        // }
    }

    fn logic(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        _ = (ctx, frame);
    }

    fn on_exit(&mut self) {}

    fn auto_save_interval(&self) -> std::time::Duration {
        std::time::Duration::from_secs(30)
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // NOTE: a bright gray makes the shadows of the windows look weird.
        // We use a bit of transparency so that if the user switches on the
        // `transparent()` option they get immediate results.
        egui::Color32::from_rgba_unmultiplied(12, 12, 12, 180).to_normalized_gamma_f32()

        // _visuals.window_fill() would also be a natural choice
    }

    fn persist_egui_memory(&self) -> bool {
        true
    }

    fn raw_input_hook(&mut self, _ctx: &egui::Context, _raw_input: &mut egui::RawInput) {}
}
