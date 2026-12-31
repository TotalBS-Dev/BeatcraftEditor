use egui::text::{CCursor, CCursorRange};
use egui::{
    Color32, CursorIcon, Id, Key, PointerButton, Response, Sense, TextEdit, TextStyle, Ui, Widget,
    WidgetText, vec2,
};

use crate::data::math_interpreter::{MathNumber, MathUnit, MathValue, NamingScheme};

/// State kept in egui's temp memory while an edit is in progress.
#[derive(Clone)]
struct ValueState<U> {
    original: U,
    mode: Mode,
}

#[derive(Clone)]
enum Mode {
    Drag {
        delta: f64,
    },
    Text {
        buffer: String,
        initial: String,
        valid: bool,
        select_all: bool,
    },
}

enum Outcome {
    Continue,
    Commit,
    Cancel,
}

pub struct FloatDragWidget<'a, U: MathUnit + Clone, H: FnOnce(U)> {
    values: &'a mut U,
    submit_history: H,
    id: Id,
    drag_step: f32,
    names: NamingScheme<'a>,
    component: usize,
    decimals: usize,
}

impl<'a, U, H> FloatDragWidget<'a, U, H>
where
    U: MathUnit + Clone,
    H: FnOnce(U),
{
    pub fn new(values: &'a mut U, submit_history: H, id: Id) -> Self {
        Self {
            values,
            submit_history,
            id,
            drag_step: 0.01,
            names: NamingScheme::Vector,
            component: 0,
            decimals: 2,
        }
    }

    pub fn step(mut self, step: f32) -> Self {
        self.drag_step = step;
        self
    }

    pub fn names(mut self, names: NamingScheme<'a>) -> Self {
        self.names = names;
        self
    }

    pub fn component(mut self, component: usize) -> Self {
        self.component = component;
        self
    }

    pub fn decimals(mut self, decimals: usize) -> Self {
        self.decimals = decimals;
        self
    }

    /// The edited component of every element, as bits so NaN compares equal to itself.
    fn component_bits(&self, values: &U) -> Vec<u64> {
        values
            .iter()
            .filter_map(|v| v.iter_components().nth(self.component))
            .map(|n| n.to_f64().to_bits())
            .collect()
    }

    /// Initial text: the shared value if all elements match, otherwise the variable name.
    fn initial_text(&self) -> String {
        let bits = self.component_bits(self.values);
        match self.values.iter().next() {
            Some(first) if bits.iter().all(|b| *b == bits[0]) => {
                first.display(self.names, self.component, self.decimals, usize::MAX)
            }
            _ => self.names.name(self.component).into_owned(),
        }
    }

    /// Sets the values to `original` offset by `delta`.
    fn apply_drag(&mut self, original: &U, delta: f64) {
        self.values.clone_from(original);
        for value in self.values.iter_mut() {
            if let Some(n) = value.iter_components_mut().nth(self.component) {
                *n = MathNumber::from_f64(n.to_f64() + delta);
            }
        }
    }

    /// Sets the values to `expr` evaluated against `original`. Restores `original` on failure.
    fn apply_expr(&mut self, original: &U, expr: &str) -> bool {
        self.values.clone_from(original);
        let ok = self.values.set_from_expr(expr, self.names, self.component);
        if !ok {
            self.values.clone_from(original);
        }
        ok
    }

    fn drag_button(&self, ui: &mut Ui, size: egui::Vec2) -> Response {
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let response = ui
            .interact(rect, self.id, Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::ResizeHorizontal);

        if ui.is_rect_visible(rect) {
            let visuals = ui.style().interact(&response);
            ui.painter().rect(
                rect.expand(visuals.expansion),
                visuals.corner_radius,
                visuals.weak_bg_fill,
                visuals.bg_stroke,
                egui::StrokeKind::Inside,
            );

            let font = TextStyle::Button.resolve(ui.style());
            let max_chars = (rect.width() / (font.size * 0.5)) as usize;
            let text = self
                .values
                .display(self.names, self.component, self.decimals, max_chars);
            let galley = WidgetText::from(text).into_galley(
                ui,
                Some(egui::TextWrapMode::Truncate),
                rect.width() - 4.0,
                font,
            );
            let pos = rect.center() - galley.size() / 2.0;
            ui.painter().galley(pos, galley, visuals.text_color());
        }
        response
    }
}

impl<'a, U, H> Widget for FloatDragWidget<'a, U, H>
where
    U: MathUnit + Clone + Send + Sync + 'static,
    H: FnOnce(U),
{
    fn ui(mut self, ui: &mut Ui) -> Response {
        let session_id = self.id.with("session");
        let edit_id = self.id.with("edit");
        let size = vec2(ui.spacing().interact_size.x.max(80.0), ui.spacing().interact_size.y);

        let mut session: Option<ValueState<U>> = ui.data_mut(|d| d.get_temp(session_id));
        let before = self.component_bits(self.values);
        let mut outcome = Outcome::Continue;

        let mut response = match &mut session {
            Some(ValueState {
                     original,
                     mode:
                     Mode::Text {
                         buffer,
                         initial,
                         valid,
                         select_all,
                     },
                 }) => {
                let mut edit = TextEdit::singleline(buffer)
                    .id(edit_id)
                    .desired_width(size.x - 8.0);
                if !*valid {
                    edit = edit.text_color(Color32::LIGHT_RED);
                }
                let mut output = edit.show(ui);

                if std::mem::take(select_all) {
                    let end = CCursor::new(buffer.chars().count());
                    let range = CCursorRange::two(CCursor::new(0), end);
                    output.state.cursor.set_char_range(Some(range));
                    output.state.store(ui.ctx(), edit_id);
                    ui.request_repaint();
                }

                if output.response.changed() {
                    if buffer == initial {
                        self.values.clone_from(original);
                        *valid = true;
                    } else {
                        *valid = self.apply_expr(original, buffer);
                    }
                }

                if ui.input(|i| i.key_pressed(Key::Escape)) {
                    outcome = Outcome::Cancel;
                } else if !ui.memory(|m| m.has_focus(edit_id)) {
                    outcome = Outcome::Commit;
                }
                output.response.response
            }
            _ => {
                let response = self.drag_button(ui, size);

                if response.drag_started_by(PointerButton::Primary) {
                    session = Some(ValueState {
                        original: self.values.clone(),
                        mode: Mode::Drag { delta: 0.0 },
                    });
                }

                if let Some(ValueState {
                                original,
                                mode: Mode::Drag { delta },
                            }) = &mut session
                {
                    if ui.input(|i| i.key_pressed(Key::Escape)) {
                        outcome = Outcome::Cancel;
                    } else if response.dragged_by(PointerButton::Primary) {
                        let slow = if ui.input(|i| i.modifiers.shift) { 0.1 } else { 1.0 };
                        let moved = response.drag_delta().x;
                        if moved != 0.0 {
                            *delta += f64::from(moved) * f64::from(self.drag_step) * slow;
                            self.apply_drag(original, *delta);
                        }
                    } else {
                        outcome = Outcome::Commit;
                    }
                } else if response.clicked() {
                    let initial = self.initial_text();
                    session = Some(ValueState {
                        original: self.values.clone(),
                        mode: Mode::Text {
                            buffer: initial.clone(),
                            initial,
                            valid: true,
                            select_all: true,
                        },
                    });
                    ui.memory_mut(|m| m.request_focus(edit_id));
                    ui.request_repaint();
                }
                response
            }
        };

        if matches!(outcome, Outcome::Cancel)
            && let Some(session) = &session
        {
            self.values.clone_from(&session.original);
        }

        if self.component_bits(self.values) != before {
            response.mark_changed();
        }

        match outcome {
            Outcome::Continue => {
                if let Some(session) = session {
                    ui.data_mut(|d| d.insert_temp(session_id, session));
                }
            }
            Outcome::Commit | Outcome::Cancel => {
                ui.data_mut(|d| d.remove::<ValueState<U>>(session_id));
                if let Some(ValueState { original, .. }) = session
                    && self.component_bits(&original) != self.component_bits(self.values)
                {
                    (self.submit_history)(original);
                }
            }
        }

        response
    }
}
