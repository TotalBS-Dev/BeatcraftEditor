use egui::{Align, Align2, Area, Button, Frame, Id, Layout, Order, ScrollArea, Ui, ViewportCommand};
use std::time::Duration;
use crate::editor::AppState;

/// Older notifications beyond this wait until there's room.
const MAX_VISIBLE: usize = 5;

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

pub trait Notification: 'static {
    /// Should render the notification header whether the notification
    /// is collapsed or expanded.
    fn title(&self, notif_state: NotificationState, ui: &mut Ui, state: &AppState);
    /// Should render the notification body when expanded.
    fn display(&self, ui: &mut Ui, state: &AppState);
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
    /// (width, collapsed-height, expanded-height)
    notification_size: (f32, f32, f32),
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
            notification_size: (300., 30., 100.),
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

        let (width, collapsed_height, expanded_height) = self.notification_size;
        let first = self.notifications.len().saturating_sub(MAX_VISIBLE);
        let visible = &mut self.notifications[first..];

        Area::new(Id::unique("notifications"))
            .anchor(Align2::RIGHT_BOTTOM, [-12.0, -12.0])
            .order(Order::Foreground)
            .show(ui.ctx(), |ui| {
                // Oldest first, so the newest ends up at the bottom.
                for n in visible {
                    let response = Frame::popup(ui.style())
                        .show(ui, |ui| {
                            ui.set_width(width);
                            ui.horizontal(|ui| {
                                ui.set_min_height(collapsed_height);
                                let expanded = n.state == NotificationState::Expanded;
                                let arrow = if expanded { "\u{23F7}" } else { "\u{23F5}" };
                                if ui.add(Button::new(arrow).frame(false)).clicked() {
                                    n.state = if expanded {
                                        NotificationState::Collapsed
                                    } else {
                                        NotificationState::Expanded
                                    };
                                }
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.add(Button::new("\u{D7}").frame(false)).clicked() {
                                        n.time.remaining = 0.0;
                                    }
                                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                        n.notif.title(n.state, ui, state);
                                    });
                                });
                            });

                            if n.state == NotificationState::Expanded {
                                ui.separator();
                                ScrollArea::vertical()
                                    .id_salt(n.id)
                                    .max_height(expanded_height - collapsed_height)
                                    .show(ui, |ui| n.notif.display(ui, state));
                            }
                        })
                        .response;

                    let hovered = ui.rect_contains_pointer(response.rect);
                    n.time.tick(now, hovered);
                }
            });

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

