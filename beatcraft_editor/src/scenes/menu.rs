use std::sync::Arc;
use chrono::Local;
use eframe::Frame;
use egui::{ScrollArea, Ui, include_image, vec2};
use crate::data::config::{ProjectKind, RecentProject};
use crate::editor::AppState;
use crate::editor::language::LANG;
use crate::editor::scene::{BeatmapEditorScene, EditorScene, MeshEditorScene, Scene};
use crate::widgets::image_tile::ImageTile;
use crate::widgets::list_row::ListRow;
use crate::widgets::section_heading::SectionHeading;

/// Room for five tiles and the gaps between them.
const CONTENT_WIDTH: f32 = 5.0 * 128.0 + 4.0 * 12.0;

pub fn draw(ui: &mut Ui, _frame: &mut Frame, state: Arc<AppState>) {
    egui::CentralPanel::default().show(ui, |ui| {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let width = ui.available_width().min(CONTENT_WIDTH);
            let margin = (ui.available_width() - width) / 2.0;

            ui.horizontal(|ui| {
                ui.add_space(margin);
                ui.vertical(|ui| {
                    ui.set_width(width);
                    ui.add_space(24.0);
                    editors(ui, &state);
                    ui.add_space(24.0);
                    recent_projects(ui, &state);
                });
            });
        });
    });
}

fn editors(ui: &mut Ui, state: &AppState) {
    ui.add(SectionHeading::new(LANG.get("editors")));

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(12.0, 12.0);

        let tile = |ui: &mut Ui, image, key| ui.add(ImageTile::new(image, LANG.get(key))).clicked();

        if tile(ui, include_image!("../assets/textures/environment_editor.png"), "environment-editor") {
            *state.scene.write() = Scene::Editor(EditorScene::Mesh(MeshEditorScene::Overview));
        }
        if tile(ui, include_image!("../assets/textures/beatmap_editor.png"), "beatmap-editor") {
            *state.scene.write() = Scene::Editor(EditorScene::Beatmap(BeatmapEditorScene::Menu));
        }
        if tile(ui, include_image!("../assets/textures/note_editor.png"), "note-editor") {
            // TODO: open the note editor
        }
        if tile(ui, include_image!("../assets/textures/saber_editor.png"), "saber-editor") {
            // TODO: open the saber editor
        }
        // TODO: replace with lightshow_editor.png once it exists
        if tile(ui, include_image!("../assets/textures/svg/missing_editor.svg"), "lightshow-editor") {
            // TODO: open the lightshow editor
        }
    });
}
fn recent_projects(ui: &mut Ui, state: &AppState) {
    ui.add(SectionHeading::new(LANG.get("main-menu-recent-projects")));

    let recent = state.recent_projects.read();
    if recent.is_empty() {
        ui.weak(LANG.get("main-menu-recent-projects.none"));
    }

    let mut projects: Vec<&RecentProject> = recent.iter().collect();
    projects.sort_by_key(|p| std::cmp::Reverse(p.modified));

    for project in projects {
        let title = project
            .path
            .file_name()
            .unwrap_or(project.path.as_os_str())
            .to_string_lossy();
        let kind = LANG.get(match project.kind {
            ProjectKind::EnvironmentMesh => "environment-editor",
            ProjectKind::SaberMesh => "saber-editor",
            ProjectKind::NoteMesh => "note-editor",
            ProjectKind::Beatmap => "beatmap-editor",
            ProjectKind::Lightshow => "lightshow-editor",
        });
        let modified = project.modified.with_timezone(&Local).format("%Y-%m-%d %H:%M");
        let subtitle = format!("{kind} · {modified} · {}", project.path.display());

        if ui.add(ListRow::new(title, subtitle, LANG.get("open"))).clicked() {
            // TODO: open the project
        }
    }
}