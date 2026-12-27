use std::sync::Arc;
use eframe::Frame;
use egui::Ui;
use crate::editor::AppState;
use crate::editor::language::LANG;
use crate::widgets::enum_selector::{EnumSelector, Layout};





pub fn draw(ui: &mut Ui, _frame: &mut Frame, _state: Arc<AppState>) {

    egui::CentralPanel::default().show(ui, |ui| {
        let mut lang = LANG.get_locale();
        let old = lang;
        ui.add(
            EnumSelector::new(&mut lang, Layout::Columns(3))
                .cell_size([ui.available_width() / 3., 100.])
        );

        if old != lang {
            LANG.set_locale(lang);
        }
    });

}