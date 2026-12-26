use egui::{Frame, Label, Response, RichText, Sides, Ui, Widget};

/// A framed row with a title, subtitle and action button.
/// The returned response is the button's.
pub struct ListRow {
    title: String,
    subtitle: String,
    action: String,
}

impl ListRow {
    pub fn new(title: impl Into<String>, subtitle: impl Into<String>, action: impl Into<String>) -> Self {
        Self { title: title.into(), subtitle: subtitle.into(), action: action.into() }
    }
}

impl Widget for ListRow {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self { title, subtitle, action } = self;
        Frame::group(ui.style())
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let (_, button) = Sides::new().shrink_left().truncate().show(
                    ui,
                    |ui| {
                        ui.vertical(|ui| {
                            ui.add(Label::new(RichText::new(title).strong()).truncate());
                            ui.add(Label::new(RichText::new(subtitle).weak()).truncate());
                        });
                    },
                    |ui| ui.button(action),
                );
                button
            })
            .inner
    }
}