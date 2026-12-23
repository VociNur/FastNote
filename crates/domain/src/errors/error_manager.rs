use std::time::Duration;

use crate::errors::errors::DisplayError;

pub struct ErrorManager {
    pub errors: Vec<DisplayError>,
}

impl ErrorManager {
    pub fn new() -> Self {
        ErrorManager { errors: Vec::new() }
    }
    pub fn push_error(&mut self, ui: &egui::Ui, message: impl Into<String>, seconds: f64) {
        self.errors
            .push(DisplayError::new(message, Duration::from_secs_f64(seconds)));
        ui.request_repaint_after_secs(seconds as f32);
    }

    pub fn push_instant_error(&mut self, message: impl Into<String>) {
        self.errors
            .push(DisplayError::new(message, Duration::from_secs_f64(0.)));
    }
    pub fn push_minute_error(&mut self, ui: &egui::Ui, message: impl Into<String>) {
        self.errors
            .push(DisplayError::new(message, Duration::from_secs_f64(60.)));
        ui.request_repaint_after_secs(60.);
    }

    pub fn push_unsafe_minute_error(&mut self, message: impl Into<String>) {
        self.errors
            .push(DisplayError::new(message, Duration::from_secs_f64(60.)));
    }
    pub fn cleanup_errors(&mut self) {
        self.errors.retain(|e| e.is_active());
    }
}
