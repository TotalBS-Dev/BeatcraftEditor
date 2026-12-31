pub mod math_values;
pub mod float;
use egui::{FontId, Ui};

/// Roughly how many characters fit in a button `width` points wide.
/// Exact only for monospace fonts.
pub fn max_chars(ui: &Ui, font: &FontId, width: f32) -> usize {
    let char_width = ui.fonts_mut(|f| f.glyph_width(font, '0'));
    let text_width = width - 2.0 * ui.spacing().button_padding.x;
    (text_width / char_width).max(0.0) as usize
}