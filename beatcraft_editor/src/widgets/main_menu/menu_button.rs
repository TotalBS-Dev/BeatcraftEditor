use egui::{pos2, vec2, Align2, Color32, Image, ImageSource, Rect, Response, Role, Sense, Stroke, StrokeKind, TextStyle, Ui, Vec2, Widget, WidgetInfo, WidgetType};

/// A banner button: a cropped image with a label over it.
pub struct MenuButton<'a> {
    image: ImageSource<'a>,
    label: String,
    size: Vec2,
}

impl<'a> MenuButton<'a> {
    pub fn new(image: impl Into<ImageSource<'a>>, label: impl Into<String>) -> Self {
        Self { image: image.into(), label: label.into(), size: vec2(500.0, 100.0) }
    }

    pub fn size(mut self, size: Vec2) -> Self {
        self.size = size;
        self
    }
}

impl Widget for MenuButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, response) = ui.allocate_exact_size(self.size, Sense::click());
        response.widget_info(|| WidgetInfo::labeled(Role::Button, true, &self.label));
        let hover = ui.ctx().animate_bool_with_time(response.id, response.hovered(), 0.12);

        // Show the middle strip of the square texture without stretching it,
        // zooming in slightly on hover.
        let zoom = 1.0 + 0.08 * hover;
        let uv = Rect::from_center_size(
            pos2(0.5, 0.5),
            vec2(1.0, rect.height() / rect.width()) / zoom,
        );
        Image::new(self.image).uv(uv).corner_radius(8).paint_at(ui, rect);

        // Darken the image so the text stays readable.
        let shade = 150.0 - 70.0 * hover;
        ui.painter().rect_filled(rect, 8, Color32::from_black_alpha(shade as u8));
        ui.painter().rect_stroke(
            rect,
            8,
            Stroke::new(1.0 + hover, Color32::from_white_alpha(40 + (100.0 * hover) as u8)),
            StrokeKind::Inside,
        );

        let mut font = TextStyle::Heading.resolve(ui.style());
        font.size = (rect.height() * 0.26).max(16.0);
        ui.painter().text(
            rect.left_center() + vec2(24.0 + 6.0 * hover, 0.0),
            Align2::LEFT_CENTER,
            self.label,
            font,
            Color32::WHITE,
        );

        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}