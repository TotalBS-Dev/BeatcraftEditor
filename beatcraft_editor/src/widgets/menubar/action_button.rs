use egui::{Button, Response, Ui, Widget};
use keybinds::Mods;
use crate::editor::AppState;
use crate::editor::language::LANG;
use crate::keymaps::{KeymapSystem, seq_name};
use crate::keymaps::keybind::KeyAction;

/// A menu button that runs a key action and shows its shortcut.
pub struct ActionButton<'a, K> {
    action: K,
    name_override: Option<&'a str>,
    keymaps: &'a KeymapSystem,
    state: &'a AppState,
}

impl<'a, K: KeyAction> ActionButton<'a, K> {
    pub fn new(action: K, keymaps: &'a KeymapSystem, state: &'a AppState) -> Self {
        Self { action, name_override: None, keymaps, state }
    }
    
    pub fn with_name_key(mut self, key: &'a str) -> Self {
        self.name_override = Some(key);
        self
    }
}

impl<K: KeyAction> Widget for ActionButton<'_, K> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self { action, name_override, keymaps, state } = self;

        // Only the first binding, to keep menus narrow.
        let shortcut = keymaps
            .get_sequences(action.name())
            .and_then(|seqs| seqs.first())
            .map(seq_name)
            .unwrap_or_default();

        let label = match name_override {
            Some(s) => LANG.get(s),
            None => LANG.get(action.translation_key()),
        };
        let response = ui.add(Button::new(label).shortcut_text(shortcut));

        if response.clicked() {
            action.on_press(Mods::NONE, state);
            action.on_press_or_repeat(Mods::NONE, state);
            ui.close();
        }
        response
    }
}