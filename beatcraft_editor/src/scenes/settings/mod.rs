use std::sync::Arc;
use eframe::Frame;
use egui::{Ui, vec2};
use crate::editor::AppState;
use crate::editor::language::LANG;
use crate::editor::scene::{Scene, SettingsScene};
use crate::keymaps::KeymapSystem;
use crate::scenes;
use crate::widgets::enum_selector::{EnumSelect, EnumSelector, Layout, OptionContent};

pub mod keybinds;
pub mod language;
pub mod about;

impl EnumSelect for SettingsScene {
    const VARIANTS: &'static [Self] = &[Self::Keybinds, Self::Language, Self::About];

    fn content(self) -> OptionContent {
        OptionContent::Text(LANG.get(match self {
            Self::Keybinds => "settings-keybinds",
            Self::Language => "settings-language",
            Self::About => "settings-about",
        }))
    }
}

fn side_menu(scene: SettingsScene, ui: &mut Ui, state: &AppState) {
    // A fifth of the screen, capped at 150 points.
    let width = (ui.ctx().content_rect().width() / 5.0).min(250.0);

    egui::Panel::left("settings_side_menu")
        .exact_size(width)
        .resizable(false)
        .show(ui, |ui| {
            ui.add_space(8.0);
            let mut selected = scene;
            let selector = EnumSelector::new(&mut selected, Layout::Columns(1))
                .cell_size(vec2(ui.available_width(), 32.0));

            if ui.add(selector).changed() {
                *state.scene.write() = Scene::Settings(selected);
            }
        });
}

pub fn draw(scene: SettingsScene, ui: &mut Ui, frame: &mut Frame, state: Arc<AppState>, keymaps: &mut KeymapSystem) {
    // Panels must be added before the central content.
    side_menu(scene, ui, &state);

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