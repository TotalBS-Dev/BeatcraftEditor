pub mod scene;
pub mod status;
pub mod language;

use std::path::PathBuf;
use std::sync::Arc;
use beatcraft_audiolib::{AudioSystem, NativeOpenAL};
use eframe::{CreationContext, Frame};
use egui::{Context, RawInput, Ui};
use parking_lot::RwLock;
use crate::data::config::{load_app_data, RecentProject};
use crate::editor::language::LANG;
use crate::editor::scene::Scene;
use crate::editor::status::Status;
use crate::keymaps::KeymapSystem;

#[derive(Default)]
pub struct DebugState {
    pub show_info: bool,
}

/// Holds all mutable state that the app uses.
/// individual fields have varying lock types
/// so that sharing the state is easier.
pub struct AppState {
    pub debug: RwLock<DebugState>,
    pub scene: RwLock<Scene>,
    pub status: Arc<RwLock<Status>>,
    pub audio_system: RwLock<AudioSystem<NativeOpenAL>>,
    pub recent_projects: RwLock<Vec<RecentProject>>,
}

impl AppState {
    fn new(title: String, recent_projects: Vec<RecentProject>) -> Self {
        Self {
            debug: Default::default(),
            scene: Default::default(),
            status: Arc::new(RwLock::new(Status::new(title))),
            audio_system: RwLock::new(AudioSystem::new().expect("Failed to initialize audio engine")),
            recent_projects: RwLock::new(recent_projects),
        }
    }
}

pub struct App {
    pub state: Arc<AppState>,
    pub keymaps: KeymapSystem,
}


impl App {
    pub fn new(cc: &CreationContext, file: Option<PathBuf>) -> Self {

        let app_data = load_app_data().unwrap_or_default();

        let mut keymaps = Self::init_keymap_system();

        keymaps.update_from_map(app_data.keymaps.maps);

        Self {
            state: Arc::new(AppState::new(LANG.get("app-name"), app_data.recent_projects)),
            keymaps,
        }
    }

    fn draw_top_bar(&mut self, ui: &mut Ui, frame: &mut Frame) {

        egui::Panel::top("top_bar")
            .exact_size(30.)
            .show(ui, |ui| {
                ui.add_space(2.);

                egui::MenuBar::new()
                    .ui(ui, |ui| {
                        ui.menu_button(LANG.get("label-file-menu"), |ui| {

                        });
                    });

            });

    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        self.keymaps.poll_held(ui.ctx());
        self.state.audio_system.write().update();

        self.draw_top_bar(ui, frame);

        {
            let scene = *self.state.scene.read();
            scene.draw(ui, frame, Arc::clone(&self.state));

            self.state.status.write().draw(ui, &self.state);
            let show_fps = self.state.debug.read().show_info;

            if show_fps {
                draw_fps(ui.ctx());
            }
        }

        self.keymaps.check_keys(&self.state);

        ui.ctx().request_repaint();
    }
    fn raw_input_hook(&mut self, ctx: &Context, raw_input: &mut RawInput) {
        self.keymaps.poll_events(ctx, raw_input);
    }
}

fn draw_fps(ctx: &Context) {
    let id = egui::Id::unique("debug_fps");
    let dt = ctx.input(|i| i.unstable_dt);
    // Smooth the frame time so the number is readable.
    let smoothed = ctx.data_mut(|d| {
        let average = d.get_temp_mut_or(id, dt);
        *average += (dt - *average) * 0.05;
        *average
    });

    egui::Area::new(id)
        .anchor(egui::Align2::RIGHT_TOP, [-8.0, 8.0])
        .order(egui::Order::Foreground)
        .interactable(false)
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                let text = format!("{:.0} FPS ({:.1} ms)", 1.0 / smoothed, smoothed * 1000.0);
                ui.add(egui::Label::new(egui::RichText::new(text).monospace()).extend());
            });
        });
}
