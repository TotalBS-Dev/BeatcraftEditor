use std::sync::Arc;
use eframe::Frame;
use egui::Ui;
use crate::editor::AppState;

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum SettingsScene {
    Keybinds,
    Language,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum MeshEditorScene {
    Overview,
    Assembly,
    Part,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum BeatmapEditorScene {
    Menu,
    MapInfo,
    Beatmap,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum EditorScene {
    Mesh(MeshEditorScene),
    Beatmap(BeatmapEditorScene),
}

#[derive(Debug, Copy, Clone, PartialEq, Default)]
pub enum Scene {
    #[default]
    Menu,
    Settings(SettingsScene),
    Editor(EditorScene),
}

impl Scene {
    pub fn draw(&self, ui: &mut Ui, frame: &mut Frame, state: Arc<AppState>) {

    }
}









