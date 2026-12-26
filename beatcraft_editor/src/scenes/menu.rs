use crate::data::config::{ProjectKind, RecentProject};
use crate::editor::AppState;
use crate::editor::language::LANG;
use crate::editor::scene::{BeatmapEditorScene, EditorScene, MeshEditorScene, Scene};
use crate::widgets::main_menu::backdrop::Backdrop;
use crate::widgets::main_menu::list_row::ListRow;
use crate::widgets::main_menu::menu_button::MenuButton;
use crate::widgets::section_heading::SectionHeading;
use chrono::Local;
use eframe::Frame;
use egui::{Id, ImageSource, Rect, ScrollArea, Ui, UiBuilder, include_image, pos2, vec2};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Default)]
enum Layout {
    #[default]
    Tiles,
    Sidebar,
}

/// Image, translation key, and the scene it opens.
fn editor_entries() -> [(ImageSource<'static>, &'static str, Option<Scene>); 5] {
    let mesh = Scene::Editor(EditorScene::Mesh(MeshEditorScene::Overview));
    let beatmap = Scene::Editor(EditorScene::Beatmap(BeatmapEditorScene::Menu));
    [
        (include_image!("../assets/textures/environment_editor.png"), "environment-editor", Some(mesh)),
        (include_image!("../assets/textures/beatmap_editor.png"), "beatmap-editor", Some(beatmap)),
        // TODO: scenes for the editors below
        (include_image!("../assets/textures/note_editor.png"), "note-editor", None),
        (include_image!("../assets/textures/saber_editor.png"), "saber-editor", None),
        // TODO: replace with lightshow_editor.png once it exists
        (include_image!("../assets/textures/svg/missing_editor.svg"), "lightshow-editor", None),
    ]
}

pub fn draw(ui: &mut Ui, _frame: &mut Frame, state: Arc<AppState>) {
    egui::CentralPanel::default().show(ui, |ui| {
        // Copy it out so the lock isn't held while drawing.
        let show_backdrop = *state.menu_backdrop.read();
        if show_backdrop {
            ui.add(Backdrop::default());
        }
        sidebar_layout(ui, &state);
        backdrop_toggle(ui.ctx(), &state);
    });
}

fn backdrop_toggle(ctx: &egui::Context, state: &AppState) {
    egui::Area::new(egui::Id::unique("backdrop_toggle"))
        .anchor(egui::Align2::LEFT_BOTTOM, [8.0, -8.0])
        .show(ctx, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            let mut enabled = *state.menu_backdrop.read();
            if ui.checkbox(&mut enabled, LANG.get("main-menu-backdrop")).changed() {
                *state.menu_backdrop.write() = enabled;
            }
        });
}

fn sidebar_layout(ui: &mut Ui, state: &AppState) {
    const GAP: f32 = 12.0;
    let entries = editor_entries();
    let count = entries.len() as f32;

    let space = ui.available_rect_before_wrap().shrink(32.0);
    // Shrink the buttons if the window is small.
    let width = (space.width() * 0.55).min(500.0);
    let height = ((space.height() - GAP * (count - 1.0)) / count).clamp(48.0, 100.0);
    let column_height = height * count + GAP * (count - 1.0);

    let left = Rect::from_min_size(space.min, vec2(width, column_height));
    let right = Rect::from_min_max(pos2(left.right() + 32.0, space.top()), space.max);

    ui.scope_builder(UiBuilder::new().max_rect(left), |ui| {
        ui.spacing_mut().item_spacing.y = GAP;
        for (image, key, scene) in entries {
            let button = MenuButton::new(image, LANG.get(key)).size(vec2(width, height));
            if ui.add(button).clicked()
                && let Some(scene) = scene
            {
                *state.scene.write() = scene;
            }
        }
    });

    ui.scope_builder(UiBuilder::new().max_rect(right), |ui| {
        recent_projects(ui, state);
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

    ScrollArea::vertical()
        .auto_shrink(false)
        .show(ui, |ui| {
            for project in projects {
                let title = project
                    .path
                    .file_name()
                    .unwrap_or(project.path.as_os_str())
                    .to_string_lossy();
                let kind = LANG.get(match project.kind {
                    ProjectKind::EnvironmentMesh => "environment",
                    ProjectKind::SaberMesh => "saber",
                    ProjectKind::NoteMesh => "note",
                    ProjectKind::Beatmap => "beatmap",
                    ProjectKind::Lightshow => "lightshow",
                });
                let modified = project.modified.with_timezone(&Local).format("%Y-%m-%d %H:%M");
                let subtitle = format!("{kind} · {modified} · {}", project.path.display());

                if ui.add(ListRow::new(title, subtitle, LANG.get("open"))).clicked() {
                    // TODO: open the project
                }
            }
        });
}