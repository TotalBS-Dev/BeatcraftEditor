use egui::{Id, Response, TextEdit, Ui, Widget};
use std::hash::Hash;
use std::fmt::Debug;
use crate::data::history::{History, HistoryEntry};
use crate::editor::AppState;

/// Restores a value by swapping it with the live one, so it works for undo and redo.
pub struct SwapValue<T, S> {
    pub value: T,
    pub swap: S,
}

impl<T: 'static, S: Fn(&AppState, &mut T) + 'static> HistoryEntry for SwapValue<T, S> {
    fn swap_state(mut self: Box<Self>, state: &AppState) -> Box<dyn HistoryEntry> {
        (self.swap)(state, &mut self.value);
        self
    }
}

/// An edit in progress.
#[derive(Clone)]
struct Session<T> {
    before: T,
    last_change: f64,
}

trait Value: Clone + PartialEq + Send + Sync + 'static {}
impl<T: Clone + PartialEq + Send + Sync + 'static> Value for T {}

fn record<T: Value>(ui: &Ui, id: Id, previous: T, changed: bool) {
    let now = ui.input(|i| i.time);
    ui.data_mut(|d| {
        let session = d.get_temp_mut_or_insert_with(id, || Session { before: previous, last_change: now });
        if changed {
            session.last_change = now;
        }
    });
}

fn session<T: Value>(ui: &Ui, id: Id) -> Option<Session<T>> {
    ui.data(|d| d.get_temp(id))
}

fn commit<T: Value>(
    ui: &Ui,
    id: Id,
    current: &T,
    history: &mut History,
    swap: impl Fn(&AppState, &mut T) + 'static,
) {
    let Some(session) = session::<T>(ui, id) else { return };
    ui.data_mut(|d| d.remove::<Session<T>>(id));
    if session.before != *current {
        history.push(SwapValue { value: session.before, swap });
    }
}

/// Wraps any widget, pushing one history entry per finished interaction.
pub struct Tracked<'a, T, S, W> {
    id: Id,
    value: &'a mut T,
    history: &'a mut History,
    swap: S,
    add: W,
    settle: f64,
}

impl<'a, T, S, W> Tracked<'a, T, S, W>
where
    S: Fn(&AppState, &mut T) + 'static,
    W: FnOnce(&mut Ui, &mut T) -> Response,
{
    /// `id_salt` must identify the thing being edited, not just the field.
    pub fn new(id_salt: impl Hash + Debug, value: &'a mut T, history: &'a mut History, swap: S, add: W) -> Self {
        Self { id: Id::unique(("tracked", id_salt)), value, history, swap, add, settle: 0.0 }
    }

    /// Wait this long after the last change before committing.
    pub fn settle(mut self, seconds: f64) -> Self {
        self.settle = seconds;
        self
    }
}

impl<T, S, W> Widget for Tracked<'_, T, S, W>
where
    T: Clone + PartialEq + Send + Sync + 'static,
    S: Fn(&AppState, &mut T) + 'static,
    W: FnOnce(&mut Ui, &mut T) -> Response,
{
    fn ui(self, ui: &mut Ui) -> Response {
        let Self { id, value, history, swap, add, settle } = self;
        let previous = value.clone();
        let response = ui.push_id(id, |ui| add(ui, value)).inner;

        // BarSlider's text box has its own focus, so check its edit buffer too.
        let typing_in_slider = ui
            .data(|d| d.get_temp::<String>(response.id.with("bar_slider_edit")))
            .is_some();
        let active = response.dragged()
            || response.is_pointer_button_down_on()
            || response.has_focus()
            || typing_in_slider;

        let changed = *value != previous;
        if active || changed {
            record(ui, id, previous, changed);
        }
        if !active && let Some(s) = session::<T>(ui, id) {
            if ui.input(|i| i.time) - s.last_change >= settle {
                commit(ui, id, value, history, swap);
            } else {
                ui.ctx().request_repaint();
            }
        }
        response
    }
}

/// Commits on a typing pause, a new line, or focus loss.
pub struct TrackedMultiline<'a, S> {
    id: Id,
    value: &'a mut String,
    history: &'a mut History,
    swap: S,
    pause: f64,
}

impl<'a, S: Fn(&AppState, &mut String) + Clone + 'static> TrackedMultiline<'a, S> {
    pub fn new(id_salt: impl Hash + Debug, value: &'a mut String, history: &'a mut History, swap: S) -> Self {
        Self { id: Id::unique(("tracked_multiline", id_salt)), value, history, swap, pause: 0.75 }
    }
}

impl<S: Fn(&AppState, &mut String) + Clone + 'static> Widget for TrackedMultiline<'_, S> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self { id, value, history, swap, pause } = self;
        let now = ui.input(|i| i.time);

        // Checked before the edit, so new typing starts a new entry.
        if session::<String>(ui, id).is_some_and(|s| now - s.last_change >= pause) {
            commit(ui, id, value, history, swap.clone());
        }

        let previous = value.clone();
        let response = ui.add(TextEdit::multiline(value).id_salt(id));

        let mut new_line = false;
        if response.changed() {
            new_line = value.matches('\n').count() > previous.matches('\n').count();
            record(ui, id, previous, true);
            ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(pause));
        }
        if new_line || !response.has_focus() {
            commit(ui, id, value, history, swap);
        }
        response
    }
}