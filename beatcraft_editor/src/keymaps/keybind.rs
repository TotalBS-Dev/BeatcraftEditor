use std::fmt::Formatter;
use keybinds::KeySeq;
use beatcraft_editor_proc::when;
use crate::editor::AppState;
use crate::keymaps::{ContextCondition, KeymapSystem};

pub trait NamedKey: 'static {
    /// The key's ID.
    /// this is also used in the fluent translation key as `key-{name}`
    fn name(&self) -> &'static str;

    fn translation_key(&self) -> &'static str;
}

/// All methods take self in order for the trait to be
/// dyn-compatible, not so that methods can change behavior
/// based on values in self.
pub trait KeyAction: NamedKey {

    /// Whether this keybind shows up in the settings menu and config file.
    /// Defaults to false
    fn is_hidden(&self) -> bool {
        false
    }

    /// The default keybinds for this action.
    fn default_keys(&self) -> Vec<KeySeq>;

    /// When is the keybind valid?
    /// This is called when registered and then cached.
    /// Defaults to `always`
    fn condition(&self) -> ContextCondition {
        ContextCondition::Always
    }

    /// When the key is first pressed.
    fn on_press(&self, mods: keybinds::Mods, app_state: &AppState) {
        let mut status = app_state.status.write();
        status.set_status(StatusDetail {
            title: None,
            display_time: 2.0,
            status_title: "Key pressed!".to_string(),
            status_message: format!("{:?}", std::any::TypeId::of::<Self>()),
        });

        let _ = (mods, app_state);
    }
    /// When the key is first pressed, or when the OS fires a repeat press.
    /// This is called on the same frame as on_press, but also on all repeat events after.
    fn on_press_or_repeat(&self, mods: keybinds::Mods, app_state: &AppState) {
        let _ = (mods, app_state);
    }
    /// When the key is physically down.
    fn on_held(&self, mods: keybinds::Mods, app_state: &AppState) {
        let _ = (mods, app_state);
    }
    /// When the key stops being held.
    fn on_release(&self, mods: keybinds::Mods, app_state: &AppState) {
        let _ = (mods, app_state);
    }

}

pub struct KeyRegistration {
    pub register: fn(&mut KeymapSystem),
}

inventory::collect!(KeyRegistration);

impl std::fmt::Debug for Box<dyn KeyAction> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Box<dyn KeyAction>")
            .field("name", &self.name())
            .field("hidden", &self.is_hidden())
            .field("condition", &self.condition())
            .finish_non_exhaustive()
    }
}

pub fn parse_keys(s: &str) -> KeySeq {
    let mut encoded = s.to_string();
    for (name, c) in [
        ("MouseLeft", "\u{E011}"),
        ("MouseRight", "\u{E012}"),
        ("MouseMiddle", "\u{E013}"),
        ("Mouse4", "\u{E014}"),
        ("Mouse5", "\u{E015}"),
    ] {
        encoded = encoded.replace(name, c);
    }
    encoded
        .parse()
        .unwrap_or_else(|e| panic!("invalid keybind {s:?}: {e}"))
}

/// Usage:
/// ```ignore
/// keys!["Ctrl+Z", "Ctrl+y", "MouseLeft", "Mouse4", "MouseMiddle"]
/// ```
#[rust_analyzer::macro_style(brackets)]
macro_rules! keys {
    [
        $($keys:literal),*$(,)?
    ] => {
        vec![
            $($crate::keymaps::parse_keys($keys)),*
        ]
    };
}
pub(crate) use keys;
use crate::editor::status::StatusDetail;


impl NamedKey for () {
    fn name(&self) -> &'static str {
        ""
    }
    fn translation_key(&self) -> &'static str {
        ""
    }
}

impl KeyAction for () {
    fn is_hidden(&self) -> bool {
        true
    }
    fn default_keys(&self) -> Vec<KeySeq> {
        vec![]
    }
    fn condition(&self) -> ContextCondition {
        when![a & !a] // can never fire
    }
}

