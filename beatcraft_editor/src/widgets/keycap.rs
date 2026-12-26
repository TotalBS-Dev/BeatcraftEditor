use egui::{Label, Response, RichText, Ui, Widget};

/// One key: `[Ctrl]`
pub struct Keycap {
    text: String,
}

impl Keycap {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into() }
    }
}

impl Widget for Keycap {
    fn ui(self, ui: &mut Ui) -> Response {
        let v = ui.visuals();
        egui::Frame::new()
            .fill(v.widgets.inactive.weak_bg_fill)
            .stroke(v.widgets.noninteractive.bg_stroke)
            .corner_radius(4)
            .inner_margin(egui::Margin::symmetric(6, 2))
            .show(ui, |ui| {
                ui.add(Label::new(RichText::new(self.text).monospace()).selectable(false))
            })
            .response
    }
}

/// Keys pressed together: `[Ctrl] + [C]`
pub struct KeycapChord {
    caps: Vec<Keycap>,
    separator: Option<&'static str>,
}

impl KeycapChord {
    pub fn new(caps: impl IntoIterator<Item = Keycap>) -> Self {
        Self {
            caps: caps.into_iter().collect(),
            separator: Some("+"),
        }
    }

    pub fn separator(mut self, separator: Option<&'static str>) -> Self {
        self.separator = separator;
        self
    }
}

impl Widget for KeycapChord {
    fn ui(self, ui: &mut Ui) -> Response {
        joined(ui, self.caps, self.separator, 3.0)
    }
}

/// Chords pressed in order: `[Ctrl] + [K] > [C]`
pub struct KeycapSeq {
    chords: Vec<KeycapChord>,
    separator: Option<&'static str>,
}

impl KeycapSeq {
    pub fn new(chords: impl IntoIterator<Item = KeycapChord>) -> Self {
        Self {
            chords: chords.into_iter().collect(),
            separator: Some("\u{203A}"),
        }
    }

    pub fn separator(mut self, separator: Option<&'static str>) -> Self {
        self.separator = separator;
        self
    }
}

impl Widget for KeycapSeq {
    fn ui(self, ui: &mut Ui) -> Response {
        joined(ui, self.chords, self.separator, 6.0)
    }
}

/// Shared layout for both rows.
fn joined(ui: &mut Ui, mut items: Vec<impl Widget>, separator: Option<&str>, spacing: f32) -> Response {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = spacing;
        // `horizontal` inherits right-to-left from its parent.
        if ui.layout().prefer_right_to_left() {
            items.reverse();
        }
        for (i, item) in items.into_iter().enumerate() {
            if i > 0 && let Some(separator) = separator {
                ui.weak(separator);
            }
            ui.add(item);
        }
    })
        .response
}