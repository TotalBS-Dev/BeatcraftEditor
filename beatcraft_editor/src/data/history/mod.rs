use crate::editor::AppState;

/// Defines how a type of history entry is handled.
pub trait HistoryEntry: 'static {
    /// Should capture the current state of the system,
    /// overwrite the current state to what self contains,
    /// and return the captured state.
    ///
    /// Used by undo/redo
    fn swap_state(self: Box<Self>, state: &AppState) -> Box<dyn HistoryEntry>;
}

pub struct History {
    past: Vec<Box<dyn HistoryEntry>>,
    future: Vec<Box<dyn HistoryEntry>>,
}

impl History {
    /// Pushes a new entry to `past` and clears `future`.
    pub fn push(&mut self, entry: impl HistoryEntry) {
        self.future.clear();
        self.past.push(Box::new(entry))
    }

    /// pops the value from `past`, swaps it with the system state,
    /// and pushes to `future`
    pub fn undo(&mut self, app_state: &AppState) {
        if let Some(value) = self.past.pop() {
            let value = value.swap_state(app_state);
            self.future.push(value);
        }
    }

    /// pops the value from `future`, swaps it with the system state,
    /// and pushes to `past`
    pub fn redo(&mut self, app_state: &AppState) {
        if let Some(value) = self.future.pop() {
            let value = value.swap_state(app_state);
            self.past.push(value);
        }
    }

    /// Clears all history
    pub fn clear(&mut self) {
        self.past.clear();
        self.future.clear();
    }

}


