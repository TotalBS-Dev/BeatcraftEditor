pub mod scene;
pub mod status;
pub mod language;
pub mod menubar;
pub mod fonts;

use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::{Arc, LazyLock};
use std::sync::mpsc::{channel, Receiver, Sender};
use beatcraft_audiolib::{AudioSystem, NativeOpenAL};
use beatsaver_api::BeatSaverAPI;
use eframe::{CreationContext, Frame};
use egui::{Align2, ColorImage, Context, RawInput, Ui};
use parking_lot::RwLock;
use crate::beatmap::AudioDownloadData;
use crate::data::config::{load_app_data, RecentProject, AppData, KeymapData, save_app_data, AppDataError};
use crate::data::{DB_LOGIC, DB_MAIN};
use crate::editor::fonts::UiFont;
use crate::editor::language::LANG;
use crate::editor::scene::Scene;
use crate::editor::status::{ScreenshotNotification, Status};
use crate::keymaps::{KeymapContext, KeymapSystem};
use crate::scenes::settings::keybinds::KeybindSettingsLayout;
use crate::widgets::link_prompt::LinkPrompt;

#[derive(Default)]
pub struct DebugState {
    pub show_info: bool,
}

thread_local! {
    pub static AUDIO_SYSTEM: LazyLock<RwLock<AudioSystem<NativeOpenAL>>> = LazyLock::new(|| RwLock::new(AudioSystem::new().expect("Failed to initialize audio engine")));
}

/// Holds all mutable state that the app uses.
/// individual fields have varying lock types
/// so that sharing the state is easier.
pub struct AppState {
    pub debug: RwLock<DebugState>,
    pub scene: RwLock<Scene>,
    pub status: Arc<RwLock<Status>>,
    pub audio_volume: RwLock<f32>,
    pub recent_projects: RwLock<Vec<RecentProject>>,
    pub beatsaver_api: RwLock<BeatSaverAPI>,
    pub audio_download_data: RwLock<AudioDownloadData>,
    pub keymaps_context: Arc<RwLock<KeymapContext>>,
    pub keybind_settings_layout: KeybindSettingsLayout,
    pub menu_backdrop: RwLock<bool>,

    pending_link: RwLock<Option<String>>,
    font: RwLock<UiFont>,
    pending_screenshot: RwLock<bool>,
    pub config_extras: Option<serde_json::Map<String, serde_json::Value>>,
}

const _: () = const {
    const fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<DebugState>();
    assert_send_sync::<Scene>();
    assert_send_sync::<Status>();
    assert_send_sync::<KeybindSettingsLayout>();
};

impl AppState {
    #[allow(clippy::too_many_arguments)]
    fn new(
        title: String,
        recent_projects: Vec<RecentProject>,
        audio_volume: f32,
        beatsaver_api: BeatSaverAPI,
        audio_download_data: AudioDownloadData,
        config_extras: Option<serde_json::Map<String, serde_json::Value>>,
        keymaps_context: Arc<RwLock<KeymapContext>>,
        font: UiFont,
        menu_backdrop: bool,
    ) -> Self {
        Self {
            debug: Default::default(),
            scene: Default::default(),
            status: Arc::new(RwLock::new(Status::new(title))),
            audio_volume: RwLock::new(audio_volume),
            recent_projects: RwLock::new(recent_projects),
            beatsaver_api: RwLock::new(beatsaver_api),
            audio_download_data: RwLock::new(audio_download_data),
            keymaps_context,
            keybind_settings_layout: KeybindSettingsLayout::new(),
            menu_backdrop: RwLock::new(menu_backdrop),
            pending_link: Default::default(),
            font: RwLock::new(font),
            pending_screenshot: RwLock::new(false),
            config_extras
        }
    }

    pub fn push_key_ctx(&self, ctx: &'static str) {
        self.keymaps_context.write().push(ctx);
    }

    pub fn set_font(&self, ctx: &Context, font: UiFont) {
        fonts::set_ui_font(ctx, font);
        *self.font.write() = font;
    }

    pub fn open_link(&self, url: impl Into<String>) {
        *self.pending_link.write() = Some(url.into());
    }

    pub fn take_screenshot(&self) {
        *self.pending_screenshot.write() = true;
    }

}

pub struct App {
    pub state: Arc<AppState>,
    pub keymaps: KeymapSystem,
    screenshots: (Sender<Arc<ColorImage>>, Receiver<Arc<ColorImage>>)
}


impl App {
    pub fn new(cc: &CreationContext, _file: Option<PathBuf>) -> Self {

        egui_extras::install_image_loaders(&cc.egui_ctx);
        fonts::install(&cc.egui_ctx);

        let mut app_data = load_app_data().unwrap_or_default();
        app_data.update();

        let mut keymaps = Self::init_keymap_system();

        keymaps.update_from_map(app_data.keymaps.maps);
        keymaps.timeout = app_data.keymaps.timeout;
        let keymaps_context = keymaps.clone_context_ref();
        let font = app_data.font;

        let s = Self {
            state: Arc::new(AppState::new(
                LANG.get("app-name"),
                app_data.recent_projects,
                app_data.audio_volume,
                app_data.beatsaver_api,
                AudioDownloadData {
                    backend: app_data.selected_audio_download_backend,
                    data: app_data.audio_download_backend_data,
                },
                app_data.catch_all,
                keymaps_context,
                font,
                app_data.menu_backdrop,
            )),
            keymaps,
            screenshots: channel(),
        };

        s.state.set_font(&cc.egui_ctx, font);
        let _ = s.save_config();

        s
    }

    pub fn save_config(&self) -> Result<(), AppDataError> {

        let maps = self.keymaps.get_map();
        let keymaps = KeymapData {
            maps,
            timeout: self.keymaps.timeout,
        };

        let (audio_backend_data, audio_backend) = {
            let audio_backend = self.state.audio_download_data.read();
            (audio_backend.data.clone(), audio_backend.backend)
        };

        let config = AppData {
            recent_projects: self.state.recent_projects.read().clone(),
            audio_volume: *self.state.audio_volume.read(),
            keymaps,
            locale: LANG.get_locale(),
            audio_download_backend_data: audio_backend_data,
            selected_audio_download_backend: audio_backend,
            beatsaver_api: self.state.beatsaver_api.read().clone(),
            font: *self.state.font.read(),
            menu_backdrop: *self.state.menu_backdrop.read(),
            catch_all: self.state.config_extras.clone(),
        };

        save_app_data(&config)
    }

    fn draw_top_bar(&mut self, ui: &mut Ui, _frame: &mut Frame) {

        egui::Panel::top("top_bar")
            .exact_size(30.)
            .show(ui, |ui| {
                ui.add_space(2.);
                egui::MenuBar::new()
                    .ui(ui, |ui| {
                        ui.menu_button(
                            LANG.get("label-menubar-file"),
                            |ui| self.menubar_file(ui),
                        );
                        ui.menu_button(
                            LANG.get("label-menubar-edit"),
                            |ui| self.menubar_edit(ui),
                        );
                        ui.menu_button(
                            LANG.get("label-menubar-view"),
                            |ui| self.menubar_view(ui),
                        );
                        ui.menu_button(
                            LANG.get("label-menubar-git"),
                            |ui| self.menubar_git(ui),
                        );
                        ui.menu_button(
                            LANG.get("label-menubar-help"),
                            |ui| self.menubar_help(ui),
                        );
                    });

            });

    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, frame: &mut Frame) {
        self.keymaps.poll_held(ui.ctx());
        AUDIO_SYSTEM.with(|audio_sys| {
            audio_sys.write().update();
        });

        while let Ok(image) = self.screenshots.1.try_recv() {
            let notification = ScreenshotNotification::new(ui.ctx(), image);
            self.state.status.write().add_notification(notification, 8.0);
        }

        self.draw_top_bar(ui, frame);

        {
            let scene = *self.state.scene.read();
            scene.draw(ui, frame, Arc::clone(&self.state), &mut self.keymaps);

            self.state.status.write().draw(ui, &self.state);
            let show_debug_info = self.state.debug.read().show_info;

            if show_debug_info {
                draw_debug(ui.ctx(), &self.state);
            }
        }
        
        ui.add(LinkPrompt::new(&mut self.state.pending_link.write()));


        self.keymaps.check_keys(&self.state);

        if std::mem::take(&mut *self.state.pending_screenshot.write()) {
            let sender = self.screenshots.0.clone();
            ui.request_screenshot(move |image| {
                let _ = sender.send(image);
            });
        }

        ui.ctx().request_repaint();
    }

    fn on_exit(&mut self) {
        if let Err(err) = self.save_config() {
            tracing::error!(target: DB_MAIN, ?err, "Failed to save config");
        }
    }

    fn raw_input_hook(&mut self, ctx: &Context, raw_input: &mut RawInput) {
        self.keymaps.poll_events(ctx, raw_input);
    }
}

fn draw_debug(ctx: &Context, state: &AppState) {
    let id = egui::Id::unique("debug_info");
    let dt = ctx.input(|i| i.unstable_dt);
    let smoothed = ctx.data_mut(|d| {
        let average = d.get_temp_mut_or(id, dt);
        *average += (dt - *average) * 0.05;
        *average
    });

    let home = egui::pos2(ctx.viewport_rect().right() - 8.0, 8.0);
    let reset_id = id.with("reset");
    let reset = ctx.data_mut(|d| d.remove_temp::<bool>(reset_id)).unwrap_or(false);

    let mut area = egui::Area::new(id)
        .default_pos(home)
        .pivot(Align2::RIGHT_TOP)
        .movable(true)
        .order(egui::Order::Foreground);
    if reset {
        area = area.current_pos(home);
    }
    area
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.set_min_width(200.);
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);

                let text = format!("{:.0} FPS ({:.1} ms)", 1.0 / smoothed, smoothed * 1000.0);
                ui.horizontal(|ui| {
                    ui.monospace(text);
                    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(14.0), egui::Sense::click());
                    let color = if response.hovered() {
                        ui.visuals().strong_text_color()
                    } else {
                        ui.visuals().weak_text_color()
                    };
                    egui::Image::new(egui::include_image!("../assets/textures/svg/reset_position.svg"))
                        .tint(color)
                        .paint_at(ui, rect);

                    if response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text("Reset position")
                        .clicked()
                    {
                        ui.data_mut(|d| d.insert_temp(reset_id, true));
                    }
                });

                let contexts = state.keymaps_context.read();
                egui::CollapsingHeader::new(format!("Keymap Contexts ({})", contexts.len()))
                    // Keeps it open when the count in the title changes.
                    .id_salt("debug_contexts")
                    .show(ui, |ui| {
                        for context in contexts.iter() {
                            ui.monospace(*context);
                        }
                    });
            });
        });
}

fn copy_image_in_background(image: Arc<ColorImage>) {
    std::thread::spawn(move || {
        let [width, height] = image.resolution();
        let data = arboard::ImageData {
            width,
            height,
            bytes: Cow::Borrowed(image.as_raw()),
        };

        let result = arboard::Clipboard::new().and_then(|mut clipboard| {
            let set = clipboard.set();
            // On Linux the copying app serves the data, so keep this thread
            // alive until something else replaces the clipboard.
            #[cfg(target_os = "linux")]
            let set = {
                use arboard::SetExtLinux;
                set.wait()
            };
            set.image(data)
        });

        if let Err(err) = result {
            tracing::error!(target: DB_LOGIC, ?err, "Failed to copy image");
        }
    });
}
