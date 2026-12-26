use crate::widgets::keybinds::keycap::{Keycap, KeycapSeq};
use egui::{Response, Sense, Ui, Widget};
use keybinds::KeyInput;

/// One clickable binding.
pub struct Chip<'a> {
    pub inputs: &'a [KeyInput],
    pub recording: bool,
    pub conflicts: &'a [String],
    pub hint: &'a str,
}

impl Widget for Chip<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let v = ui.visuals();
        let stroke = if !self.conflicts.is_empty() {
            egui::Stroke::new(1.5f32, v.error_fg_color)
        } else if self.recording {
            egui::Stroke::new(1.5f32, v.selection.stroke.color)
        } else {
            v.widgets.inactive.bg_stroke
        };
        let response = egui::Frame::new()
            .stroke(stroke)
            .corner_radius(4)
            .inner_margin(egui::Margin::symmetric(6, 4))
            .show(ui, |ui| {
                if self.inputs.is_empty() {
                    ui.add(Keycap::new("press keys\u{2026}"));
                } else {
                    ui.add(KeycapSeq::from(self.inputs));
                }
            })
            .response
            .interact(Sense::click())
            .on_hover_cursor(egui::CursorIcon::PointingHand);

        if !self.conflicts.is_empty() {
            let conflicts = self.conflicts.join(", ");
            response.on_hover_text(format!("{}\n\nConflicts with: {conflicts}", self.hint))
        } else if !self.recording {
            response.on_hover_text("Click to rebind, right-click to remove")
        } else {
            response.on_hover_text(self.hint)
        }
    }
}