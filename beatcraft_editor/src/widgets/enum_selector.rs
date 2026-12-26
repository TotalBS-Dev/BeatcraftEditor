use egui::{Button, Grid, Image, ImageSource, Response, Ui, Vec2, Widget, vec2};

/// What a variant's button shows.
pub enum OptionContent {
    Text(String),
    Image(ImageSource<'static>),
}

pub trait EnumSelect: Copy + PartialEq + 'static {
    /// Every selectable variant, in display order.
    const VARIANTS: &'static [Self];

    fn content(self) -> OptionContent;

    /// Hover text, mostly useful for image buttons.
    fn tooltip(self) -> Option<String> {
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layout {
    Rows(usize),
    Columns(usize),
}

pub struct EnumSelector<'a, T: EnumSelect> {
    value: &'a mut T,
    layout: Layout,
    cell_size: Vec2,
}

impl<'a, T: EnumSelect> EnumSelector<'a, T> {
    pub fn new(value: &'a mut T, layout: Layout) -> Self {
        Self { value, layout, cell_size: vec2(32.0, 32.0) }
    }

    /// Minimum size of each button. Images are fitted inside it.
    pub fn cell_size(mut self, size: impl Into<Vec2>) -> Self {
        self.cell_size = size.into();
        self
    }
}

impl<T: EnumSelect> Widget for EnumSelector<'_, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self { value, layout, cell_size } = self;
        let count = T::VARIANTS.len();
        let (rows, columns) = match layout {
            Layout::Rows(n) => (n.max(1), count.div_ceil(n.max(1))),
            Layout::Columns(n) => (count.div_ceil(n.max(1)), n.max(1)),
        };

        let mut changed = false;
        let mut response = Grid::new(ui.next_auto_id())
            .spacing(vec2(4.0, 4.0))
            .min_col_width(0.0)
            .show(ui, |ui| {
                for row in 0..rows {
                    for column in 0..columns {
                        let index = match layout {
                            Layout::Rows(_) => column * rows + row,
                            Layout::Columns(_) => row * columns + column,
                        };
                        let Some(&variant) = T::VARIANTS.get(index) else {
                            continue;
                        };

                        let selected = *value == variant;
                        let button = match variant.content() {
                            OptionContent::Text(text) => Button::selectable(selected, text),
                            OptionContent::Image(source) => {
                                let icon = (cell_size - vec2(8.0, 8.0)).max(Vec2::ZERO);
                                let image = Image::new(source).fit_to_exact_size(icon);
                                Button::selectable(selected, image)
                            }
                        };
                        let mut cell = ui.add(
                            button.frame_when_inactive(true).min_size(cell_size),
                        );
                        if let Some(tooltip) = variant.tooltip() {
                            cell = cell.on_hover_text(tooltip);
                        }
                        if cell.clicked() && !selected {
                            *value = variant;
                            changed = true;
                        }
                    }
                    ui.end_row();
                }
            })
            .response;

        if changed {
            response.mark_changed();
        }
        response
    }
}