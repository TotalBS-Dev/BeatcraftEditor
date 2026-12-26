use egui::{Response, Ui, Widget, vec2};
use crate::widgets::enum_selector::{EnumSelect, EnumSelector, Layout};

/// A sub-menu listing an enum's variants vertically.
pub struct EnumMenu<'a, T: EnumSelect> {
    label: String,
    value: &'a mut T,
}

impl<'a, T: EnumSelect> EnumMenu<'a, T> {
    pub fn new(label: impl Into<String>, value: &'a mut T) -> Self {
        Self { label: label.into(), value }
    }
}

impl<T: EnumSelect> Widget for EnumMenu<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self { label, value } = self;
        let mut changed = false;
        let mut response = ui
            .menu_button(label, |ui| {
                let selector = EnumSelector::new(value, Layout::Columns(1))
                    .cell_size(vec2(140.0, 22.0));
                if ui.add(selector).changed() {
                    changed = true;
                    ui.close();
                }
            })
            .response;
        if changed {
            response.mark_changed();
        }
        response
    }
}