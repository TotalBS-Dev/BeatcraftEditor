use egui::{Response, Ui, Widget};

/// A heading with a rule under it.
pub struct SectionHeading(String);

impl SectionHeading {
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }
}

impl Widget for SectionHeading {
    fn ui(self, ui: &mut Ui) -> Response {
        let response = ui.heading(self.0);
        ui.separator();
        ui.add_space(4.0);
        response
    }
}