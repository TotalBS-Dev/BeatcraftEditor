use std::sync::Arc;
use eframe::Frame;
use egui::Ui;
use crate::editor::AppState;
use crate::scenes;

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
        match self {
            Self::Menu => {
                state.push_key_ctx("main-menu");
                scenes::menu::draw(ui, frame, state)
            }
            Self::Editor(e) => {
                state.push_key_ctx("editor");
                match e {
                    EditorScene::Mesh(m) => {
                        state.push_key_ctx("mesh");
                        match m {
                            MeshEditorScene::Overview => {
                                state.push_key_ctx("overview");
                                scenes::mesh::overview::draw(ui, frame, state)
                            }
                            MeshEditorScene::Assembly => {
                                state.push_key_ctx("assembly");
                                scenes::mesh::assembly::draw(ui, frame, state)
                            }
                            MeshEditorScene::Part => {
                                state.push_key_ctx("part");
                                scenes::mesh::part::draw(ui, frame, state)
                            }
                        }
                    }
                    EditorScene::Beatmap(b) => {
                        match b {
                            BeatmapEditorScene::Menu => {
                                state.push_key_ctx("beatmap-menu");
                                scenes::beatmap::menu::draw(ui, frame, state)
                            }
                            BeatmapEditorScene::MapInfo => {
                                state.push_key_ctx("map-info");
                                scenes::beatmap::info::draw(ui, frame, state)
                            }
                            BeatmapEditorScene::Beatmap => {
                                state.push_key_ctx("beatmap");
                                scenes::beatmap::draw(ui, frame, state)
                            }
                        }
                    }
                }
            }
            Self::Settings(s) => {
                state.push_key_ctx("settings");
                match s {
                    SettingsScene::Keybinds => {
                        state.push_key_ctx("keybinds");
                        scenes::settings::keybinds::draw(ui, frame, state)
                    }
                    SettingsScene::Language => {
                        state.push_key_ctx("language");
                        scenes::settings::language::draw(ui, frame, state)
                    }
                }
            }
        }
    }
}









