use std::path::PathBuf;
use std::sync::Arc;
use eframe::{CreationContext, Frame};
use egui::Ui;


/// Holds all mutable state that the app uses.
/// individual fields have varying lock types
/// so that sharing the state is easier.
pub struct AppState {

}

impl Default for AppState {
    fn default() -> Self {
        Self {

        }
    }
}

pub struct App {
    pub state: Arc<AppState>,
}


impl App {
    pub fn new(cc: &CreationContext, file: Option<PathBuf>) -> Self {

        Self {
            state: Default::default(),
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        todo!()
    }
}
