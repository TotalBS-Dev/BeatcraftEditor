use egui::{Color32, Image, Rect, Response, Sense, Ui, Vec2, Widget, include_image, pos2};

/// Slowly rising, spinning notes. Add it before anything that goes on top.
pub struct Backdrop {
    count: u32,
}

impl Default for Backdrop {
    fn default() -> Self {
        Self { count: 28 }
    }
}

impl Widget for Backdrop {
    fn ui(self, ui: &mut Ui) -> Response {
        let rect = ui.clip_rect();
        let time = ui.input(|i| i.time);

        for i in 0..self.count {
            let random = |n: u32| {
                ((i as f32 * 12.9898 + n as f32 * 78.233).sin() * 43758.547).fract().abs()
            };
            let size = 24.0 + random(0) * 48.0;
            let speed = 0.01 + f64::from(random(1)) * 0.03;
            let rise = (f64::from(random(2)) + time * speed).rem_euclid(1.0) as f32;
            let center = pos2(
                rect.left() + random(3) * rect.width(),
                rect.bottom() + size - rise * (rect.height() + 2.0 * size),
            );
            let angle = (time as f32) * (random(4) - 0.5) + random(5) * 6.3;

            let image = if i % 2 == 0 {
                include_image!("../../assets/textures/svg/note_red.svg")
            } else {
                include_image!("../../assets/textures/svg/note_blue.svg")
            };

            Image::new(image)
                .rotate(angle, Vec2::splat(0.5))
                .tint(Color32::WHITE.gamma_multiply(0.3 + random(6) * 0.4))
                .paint_at(ui, Rect::from_center_size(center, Vec2::splat(size)));
        }

        ui.ctx().request_repaint();
        ui.interact(rect, ui.scope_id().with("backdrop"), Sense::hover())
    }
}