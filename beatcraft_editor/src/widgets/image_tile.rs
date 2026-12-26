use egui::{Align2, ImageSource, Rect, Response, Sense, TextStyle, Ui, Vec2, Widget, vec2};
use crate::widgets::image_card::ImageCard;

const LABEL_HEIGHT: f32 = 24.0;

/// A clickable image with a caption under it.
pub struct ImageTile<'a> {
    image: ImageSource<'a>,
    label: String,
    size: f32,
}

impl<'a> ImageTile<'a> {
    pub fn new(image: impl Into<ImageSource<'a>>, label: impl Into<String>) -> Self {
        Self { image: image.into(), label: label.into(), size: 128.0 }
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }
}

impl Widget for ImageTile<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        // One allocation, so tiles wrap correctly.
        let (rect, _) = ui.allocate_exact_size(vec2(self.size, self.size + LABEL_HEIGHT), Sense::hover());
        let image_rect = Rect::from_min_size(rect.min, Vec2::splat(self.size));
        let response = ui.place(image_rect, ImageCard::new(self.image, image_rect.size()));

        ui.painter().text(
            rect.center_bottom(),
            Align2::CENTER_BOTTOM,
            self.label,
            TextStyle::Button.resolve(ui.style()),
            ui.visuals().text_color(),
        );
        response
    }
}