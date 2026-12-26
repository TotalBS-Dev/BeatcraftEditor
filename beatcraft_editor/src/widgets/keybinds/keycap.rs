use egui::{
    vec2, Color32, CursorIcon, ImageSource, Response, Sense, Stroke,
    StrokeKind, TextStyle, Ui, Vec2, Widget, WidgetInfo, include_image,
    Image, Rect, Role
};
use keybinds::KeyInput;

/// How far the face sits above the base.
pub const DEPTH: f32 = 3.0;
const PADDING: Vec2 = vec2(6.0, 2.0);

/// One key: `[Ctrl]`
pub struct Keycap {
    text: String,
    fill: Option<Color32>,
    text_color: Option<Color32>,
    sense: Sense,
}

/// The icon and readable name for a mouse button's code point.
fn mouse_icon(text: &str) -> Option<(ImageSource<'static>, &'static str)> {
    Some(match text {
        "\u{E011}" => (include_image!("../../assets/textures/svg/mouse_left.svg"), "Mouse Left"),
        "\u{E012}" => (include_image!("../../assets/textures/svg/mouse_right.svg"), "Mouse Right"),
        "\u{E013}" => (include_image!("../../assets/textures/svg/mouse_middle.svg"), "Mouse Middle"),
        "\u{E014}" => (include_image!("../../assets/textures/svg/mouse_4.svg"), "Mouse 4"),
        "\u{E015}" => (include_image!("../../assets/textures/svg/mouse_5.svg"), "Mouse 5"),
        _ => return None,
    })
}

/// Default (face, side) colors, chosen to stand out from the panel background.
fn default_colors(dark_mode: bool) -> (Color32, Color32) {
    if dark_mode {
        (Color32::from_gray(88), Color32::from_gray(56))
    } else {
        (Color32::from_gray(235), Color32::from_gray(160))
    }
}

impl Keycap {
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), fill: None, text_color: None, sense: Sense::hover() }
    }

    pub fn colors(mut self, fill: Color32, text: Color32) -> Self {
        self.fill = Some(fill);
        self.text_color = Some(text);
        self
    }

    /// Makes the key pressable.
    pub fn clickable(mut self) -> Self {
        self.sense = Sense::click();
        self
    }

    pub fn height(ui: &Ui) -> f32 {
        let font = TextStyle::Monospace.resolve(ui.style());
        ui.fonts_mut(|f| f.row_height(&font)) + 2.0 * PADDING.y + DEPTH
    }
}

impl Widget for Keycap {
    fn ui(self, ui: &mut Ui) -> Response {
        if let Some((icon, name)) = mouse_icon(&self.text) {
            // Match a normal keycap's height, so rows stay aligned.
            let font = TextStyle::Monospace.resolve(ui.style());
            let height = ui.fonts_mut(|f| f.row_height(&font)) + 2.0 * PADDING.y + DEPTH;
            let size = vec2(height * 32.0 / 44.0, height);
            let (rect, response) = ui.allocate_exact_size(size, self.sense);
            response.widget_info(|| WidgetInfo::labeled(Role::Label, true, name));
            let (face_color, side_color) = default_colors(ui.visuals().dark_mode);
            let icon_rect = Rect::from_min_size(rect.min, size);
            let base = include_image!("../../assets/textures/svg/mouse_base.svg");

            Image::new(base).tint(side_color).paint_at(ui, icon_rect);
            Image::new(icon).tint(face_color).paint_at(ui, icon_rect);
            return response.on_hover_text(name);
        }
        let clickable = self.sense.senses_click();
        let font = TextStyle::Monospace.resolve(ui.style());
        let galley = ui.painter().layout_no_wrap(self.text.clone(), font, Color32::PLACEHOLDER);

        let mut face_size = galley.size() + 2.0 * PADDING;
        // Single characters get a square key.
        face_size.x = face_size.x.max(face_size.y);
        let (rect, response) = ui.allocate_exact_size(face_size + vec2(0.0, DEPTH), self.sense);
        let kind = if clickable { Role::Button } else { Role::Label };
        response.widget_info(|| WidgetInfo::labeled(kind, true, &self.text));

        if ui.is_rect_visible(rect) {
            let v = ui.visuals();
            let (face_color, side_color) = default_colors(v.dark_mode);
            let mut fill = self.fill.unwrap_or(face_color);
            let side = match self.fill {
                Some(custom) => custom.lerp_to_gamma(Color32::BLACK, 0.3),
                None => side_color,
            };
            if clickable && response.hovered() {
                fill = fill.lerp_to_gamma(Color32::WHITE, 0.15);
            }
            // The face moves down while pressed.
            let sink = if response.is_pointer_button_down_on() { DEPTH - 1.0 } else { 0.0 };

            let base = egui::Rect::from_min_size(rect.min + vec2(0.0, DEPTH), face_size);
            let face = egui::Rect::from_min_size(rect.min + vec2(0.0, sink), face_size);
            let painter = ui.painter();
            painter.rect_filled(base, 4, side);
            painter.rect(
                face,
                4,
                fill,
                Stroke::new(1.0f32, v.widgets.noninteractive.bg_stroke.color),
                StrokeKind::Inside,
            );
            painter.galley(
                face.center() - galley.size() / 2.0,
                galley,
                self.text_color.unwrap_or(v.text_color()),
            );
        }

        if clickable {
            response.on_hover_cursor(CursorIcon::PointingHand)
        } else {
            response
        }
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

impl From<&[KeyInput]> for KeycapSeq {
    fn from(inputs: &[KeyInput]) -> Self {
        KeycapSeq::new(inputs.iter().copied().map(KeycapChord::from))
    }
}

impl Widget for KeycapSeq {
    fn ui(self, ui: &mut Ui) -> Response {
        joined(ui, self.chords, self.separator, 6.0)
    }
}

/// Shared layout for both rows.
fn joined(ui: &mut Ui, mut items: Vec<impl Widget>, separator: Option<&str>, spacing: f32) -> Response {
    // New horizontal rows start at `interact_size.y`, so make that a full keycap.
    let old_height = ui.spacing().interact_size.y;
    ui.spacing_mut().interact_size.y = Keycap::height(ui);

    let response = ui
        .horizontal(|ui| {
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
        .response;

    ui.spacing_mut().interact_size.y = old_height;
    response
}