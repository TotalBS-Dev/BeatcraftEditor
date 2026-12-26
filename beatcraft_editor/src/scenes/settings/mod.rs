use std::sync::Arc;
use eframe::Frame;
use egui::Ui;
use crate::editor::AppState;
use crate::editor::scene::SettingsScene;
use crate::keymaps::KeymapSystem;
use crate::scenes;

pub mod keybinds;
pub mod language;
pub mod about;

pub fn draw(scene: SettingsScene, ui: &mut Ui, frame: &mut Frame, state: Arc<AppState>, keymaps: &mut KeymapSystem) {
    match scene {
        SettingsScene::Keybinds => {
            state.push_key_ctx("keybinds");
            scenes::settings::keybinds::draw(ui, frame, state, keymaps)
        }
        SettingsScene::Language => {
            state.push_key_ctx("language");
            scenes::settings::language::draw(ui, frame, state)
        }
        SettingsScene::About => {
            state.push_key_ctx("about");
            scenes::settings::about::draw(ui, frame, state)
        }
    }
}