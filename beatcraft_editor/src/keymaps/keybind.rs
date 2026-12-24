use crate::app::AppState;
use crate::keymaps::ContextCondition;

/// All methods take self in order for the trait to be
/// dyn-compatible, not so that methods can change behavior
/// based on values in self.
pub trait KeyAction: 'static {
    /// The fluent translation key
    fn translation_key(&self) -> &'static str;

    /// Whether this keybind shows up in the settings menu.
    fn is_hidden(&self) -> bool {
        false
    }

    /// When is the keybind valid
    fn condition(&self) -> &'static ContextCondition {
        &ContextCondition::Always
    }

    /// When the key is first pressed
    fn on_press(&self, app_state: &AppState) {}
    /// When the key is first pressed, or when the OS fires a repeat press
    fn on_press_or_repeat(&self, app_state: &AppState) {}
    /// When the key is physically down
    fn on_held(&self, app_state: &AppState) {}
    /// When the key stops being held
    fn on_release(&self, app_state: &AppState) {}

}
