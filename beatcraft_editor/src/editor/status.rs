use std::sync::Arc;
use egui::{Align, Align2, Area, Button, ColorImage, Context, Frame, Id, ImageData, Layout, Order, ScrollArea, TextureHandle, TextureOptions, Ui, ViewportCommand};
use std::time::Duration;
use chrono::{DateTime, Local};
use egui::load::{SizedTexture};
use crate::data::DB_LOGIC;
use crate::editor::{copy_image_in_background, AppState};
use crate::editor::language::LANG;

/// Older notifications beyond this wait until there's room.
const MAX_VISIBLE: usize = 5;
const HEADER_HEIGHT: f32 = 30.0;

/// Counts down using wall time, so it stays correct when egui isn't repainting.
struct Countdown {
    remaining: f32,
    last_tick: Option<f64>,
}

impl Countdown {
    fn new(seconds: f32) -> Self {
        Self { remaining: seconds, last_tick: None }
    }

    fn tick(&mut self, now: f64, paused: bool) {
        if !paused {
            self.remaining -= (now - self.last_tick.unwrap_or(now)) as f32;
        }
        self.last_tick = Some(now);
    }

    fn done(&self) -> bool {
        self.remaining <= 0.0
    }
}


#[derive(Clone, Debug, PartialEq)]
pub struct StatusDetail {
    /// Overrides the App title to be `[AppName] - {title}`
    pub title: Option<String>,
    /// How long to show this status for
    pub display_time: f32,
    /// The notification title for the status.
    pub status_title: String,
    /// A message to show as a notification for `display_time`
    pub status_message: String,
}

#[derive(Copy, Clone, Debug, PartialEq)]
pub enum NotificationState {
    Expanded,
    Collapsed,
}

pub trait Notification: 'static + Send + Sync {
    /// Should render the notification header whether the notification
    /// is collapsed or expanded.
    fn title(&self, notif_state: NotificationState, ui: &mut Ui, state: &AppState);

    fn has_actions(&self) -> bool {
        false
    }
    fn actions(&self, ui: &mut Ui, state: &AppState) {
        let _ = (ui, state);
    }

    /// Should render the notification body when expanded.
    fn display(&self, ui: &mut Ui, state: &AppState);

    /// Get the ui height of the notification
    fn height(&self, notif_state: NotificationState) -> f32 {
        match notif_state {
            NotificationState::Collapsed => 30.,
            NotificationState::Expanded => 100.,
        }
    }
    /// can the notification be expanded
    /// if this returns false then you can ignore `notif_state` when overriding `height`
    fn expandable(&self) -> bool {
        true
    }
}

pub struct NotificationContainer {
    id: u64,
    notif: Box<dyn Notification>,
    time: Countdown,
    state: NotificationState,
}

pub struct Status {
    base_title: String,
    title: Option<String>,
    title_time: Countdown,
    /// The window title last sent to the OS.
    sent_title: Option<String>,
    notifications: Vec<NotificationContainer>,
    next_id: u64,
    notification_width: f32,
    /// Width shared by all cards, measured from their headers and actions.
    card_width: f32,
}

impl Status {
    pub fn new(base_title: String) -> Self {
        Self {
            base_title,
            title: None,
            title_time: Countdown::new(0.0),
            sent_title: None,
            notifications: Vec::new(),
            next_id: 0,
            notification_width: 300.,
            card_width: 0.,
        }
    }

    pub fn add_dyn_notification(&mut self, notification: Box<dyn Notification>, display_time: f32) {
        self.next_id += 1;
        self.notifications.push(NotificationContainer {
            id: self.next_id,
            notif: notification,
            time: Countdown::new(display_time),
            state: NotificationState::Collapsed,
        });
    }

    #[inline]
    pub fn add_notification<N: Notification>(&mut self, notification: N, display_time: f32) {
        self.add_dyn_notification(Box::new(notification), display_time)
    }

    pub fn set_status(&mut self, detail: StatusDetail) {
        let StatusDetail { title, display_time, status_title, status_message } = detail;
        self.title = title;
        self.title_time = Countdown::new(display_time);
        self.add_notification(
            StatusNotification { title: status_title, message: status_message },
            display_time,
        );
    }

    pub fn draw(&mut self, ui: &mut Ui, state: &AppState) {
        let now = ui.input(|i| i.time);
        self.update_title(ui, now);

        if self.notifications.is_empty() {
            return;
        }

        const CLOSE_WIDTH: f32 = 16.0;

        let width = self.card_width.max(self.notification_width);
        let mut widest = self.notification_width;
        let first = self.notifications.len().saturating_sub(MAX_VISIBLE);
        let visible = &mut self.notifications[first..];

        Area::new(Id::unique("notifications"))
            .anchor(Align2::RIGHT_BOTTOM, [-12.0, -12.0])
            .order(Order::Foreground)
            .show(ui.ctx(), |ui| {
                for n in visible {
                    let expandable = n.notif.expandable();
                    let expanded = n.state == NotificationState::Expanded;

                    let response = Frame::popup(ui.style())
                        .show(ui, |ui| {
                            ui.set_width(width);

                            // Title row
                            ui.horizontal(|ui| {
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                                let arrow = if expanded { "\u{23F7}" } else { "\u{23F5}" };
                                if expandable && ui.add(Button::new(arrow).frame(false)).clicked() {
                                    n.state = if expanded {
                                        NotificationState::Collapsed
                                    } else {
                                        NotificationState::Expanded
                                    };
                                }
                                n.notif.title(n.state, ui, state);

                                let needed = ui.min_rect().width() + ui.spacing().item_spacing.x + CLOSE_WIDTH;
                                widest = widest.max(needed);

                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.add(Button::new("\u{D7}").frame(false)).clicked() {
                                        n.time.remaining = 0.0;
                                    }
                                });
                            });

                            if n.notif.has_actions() {
                                let row = ui.horizontal(|ui| n.notif.actions(ui, state));
                                widest = widest.max(row.response.rect.width());
                            }

                            if expanded || !expandable {
                                ui.separator();
                                let body_height = n.notif.height(n.state) - HEADER_HEIGHT;
                                ScrollArea::vertical()
                                    .id_salt(n.id)
                                    .max_height(body_height)
                                    .min_scrolled_height(body_height)
                                    .auto_shrink([false, true])
                                    .show(ui, |ui| n.notif.display(ui, state));
                            }
                        })
                        .response;

                    let hovered = ui.rect_contains_pointer(response.rect);
                    n.time.tick(now, hovered);
                }
            });

        if widest != self.card_width {
            self.card_width = widest;
            ui.ctx().request_discard("notification width");
        }

        self.notifications.retain(|n| !n.time.done());

        // Wake up when the next visible notification expires.
        let next = self
            .notifications
            .iter()
            .rev()
            .take(MAX_VISIBLE)
            .map(|n| n.time.remaining)
            .filter(|t| t.is_finite())
            .min_by(f32::total_cmp);
        if let Some(seconds) = next {
            ui.ctx().request_repaint_after(Duration::from_secs_f32(seconds.max(0.0)));
        }
    }

    fn update_title(&mut self, ui: &Ui, now: f64) {
        if self.title.is_some() {
            self.title_time.tick(now, false);
            if self.title_time.done() {
                self.title = None;
            } else if self.title_time.remaining.is_finite() {
                ui.ctx()
                    .request_repaint_after(Duration::from_secs_f32(self.title_time.remaining));
            }
        }

        let wanted = match &self.title {
            Some(title) => format!("{} - {title}", self.base_title),
            None => self.base_title.clone(),
        };
        if self.sent_title.as_ref() != Some(&wanted) {
            ui.ctx().send_viewport_cmd(ViewportCommand::Title(wanted.clone()));
            self.sent_title = Some(wanted);
        }
    }
}

pub struct StatusNotification {
    title: String,
    message: String,
}
impl Notification for StatusNotification {
    fn title(&self, _notif_state: NotificationState, ui: &mut Ui, _state: &AppState) {
        ui.label(&self.title);
    }
    fn display(&self, ui: &mut Ui, _state: &AppState) {
        ui.label(&self.message);
    }
}

pub struct ScreenshotNotification {
    time: DateTime<Local>,
    image: Arc<ColorImage>,
    texture: TextureHandle,
}

impl ScreenshotNotification {
    pub fn new(ctx: &Context, image: Arc<ColorImage>) -> Self {
        let time = Local::now();
        let texture = ctx.load_texture(
            format!("BeatcraftEditor-Screenshot-{}", time),
            ImageData::Color(Arc::clone(&image)),
            TextureOptions::LINEAR,
        );
        Self { time, image, texture }
    }
}

impl Notification for ScreenshotNotification {
    fn title(&self, _notif_state: NotificationState, ui: &mut Ui, _state: &AppState) {
        ui.label(LANG.get("notification-screenshot"));
    }

    fn has_actions(&self) -> bool {
        true
    }

    fn actions(&self, ui: &mut Ui, _state: &AppState) {
        if ui.small_button(LANG.get("notification-screenshot-save")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Save screenshot to file");
        }
        if ui.small_button(LANG.get("notification-screenshot-copy")).clicked() {
            copy_image_in_background(Arc::clone(&self.image));
        }
    }

    fn display(&self, ui: &mut Ui, _state: &AppState) {
        ui.vertical_centered(|ui| {
            let source = SizedTexture::from_handle(&self.texture);
            let size = egui::vec2(ui.available_width(), 160.0);
            ui.add(egui::Image::new(source).max_size(size));
        });
    }

    fn height(&self, _notif_state: NotificationState) -> f32 {
        240.0
    }

    fn expandable(&self) -> bool {
        false
    }
}


