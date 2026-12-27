use std::cell::{Cell, RefCell};
use std::ops::RangeInclusive;
use crate::data::math_interpreter::{self, MapIndexable};
use num_traits::Num;
use crate::data::BUTTON_ROW_HEIGHT;

/// The shared widget: a DragValue that evaluates typed text as math.
/// `None` is shown as an empty box, and entering nothing produces `None`.
struct MathDrag<'a, T> {
    vars: &'a mut T,
    speed: f64,
    decimals: usize,
    suffix: Option<&'a str>,
    degrees: bool,
    range: RangeInclusive<f64>,
}

impl<T: MapIndexable> MathDrag<'_, T> {
    fn show(self, ui: &mut egui::Ui, current: Option<f64>) -> (egui::Response, Option<f64>) {
        let Self { vars, speed, decimals, suffix, degrees, range } = self;
        let start = current.unwrap_or(0.0);
        let mut temp = start;
        let shown = current.map(|v| format!("{v:.decimals$}")).unwrap_or_default();

        // The parser is `Fn`, so it needs interior mutability.
        let vars = RefCell::new(vars);
        let typed: Cell<Option<Option<f64>>> = Cell::new(None);
        let (min, max) = (*range.start(), *range.end());

        let drag = egui::DragValue::new(&mut temp)
            .speed(speed)
            .range(range)
            .max_decimals(decimals)
            .suffix(current.and(suffix).unwrap_or_default())
            // Evaluate once editing finishes, not on every keystroke.
            .update_while_editing(false)
            .custom_formatter(move |v, _| {
                if current.is_none() && v == start {
                    String::new()
                } else {
                    format!("{v:.decimals$}")
                }
            })
            .custom_parser(|text| {
                // Untouched text must not round the stored value.
                if text == shown {
                    return None;
                }
                if text.trim().is_empty() {
                    typed.set(Some(None));
                    return None;
                }
                let result = math_interpreter::eval_inner(text, &mut **vars.borrow_mut(), degrees)?;
                let result = f64::from(result).clamp(min, max);
                typed.set(Some(Some(result)));
                Some(result)
            });

        let response = ui.add_sized([ui.available_width(), BUTTON_ROW_HEIGHT], drag);

        let new = match typed.get() {
            Some(value) => value,
            None if temp != start => Some(temp),
            None => current,
        };
        (response, new)
    }
}

pub struct MathDragValue<'a, T: MapIndexable> {
    value: &'a mut f32,
    vars: &'a mut T,
    speed: f64,
    max_decimals: usize,
    suffix: Option<&'a str>,
    degrees: bool,
}

impl<'a, T: MapIndexable> MathDragValue<'a, T> {
    pub fn new(value: &'a mut f32, vars: &'a mut T) -> Self {
        Self { value, vars, speed: 0.1, max_decimals: 3, suffix: None, degrees: false }
    }
    pub fn speed(mut self, speed: f64) -> Self {
        self.speed = speed;
        self
    }
    pub fn max_decimals(mut self, d: usize) -> Self {
        self.max_decimals = d;
        self
    }
    pub fn suffix(mut self, s: &'a str) -> Self {
        self.suffix = Some(s);
        self
    }
    pub fn degrees(mut self) -> Self {
        self.degrees = true;
        self
    }
}

impl<T: MapIndexable> egui::Widget for MathDragValue<'_, T> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let drag = MathDrag {
            vars: self.vars,
            speed: self.speed,
            decimals: self.max_decimals,
            suffix: self.suffix,
            degrees: self.degrees,
            range: f64::from(f32::MIN)..=f64::from(f32::MAX),
        };
        let (mut response, new) = drag.show(ui, Some(f64::from(*self.value)));
        // Not optional, so empty input keeps the old value.
        if let Some(new) = new.map(|v| v as f32)
            && new != *self.value
        {
            *self.value = new;
            response.mark_changed();
        }
        response
    }
}

pub struct MathDragValueOpt<'a, V: Num, T: MapIndexable> {
    value: &'a mut Option<V>,
    vars: &'a mut T,
    speed: V,
    max_decimals: usize,
    suffix: Option<&'a str>,
    degrees: bool,
}

impl<'a, V: Num, T: MapIndexable> MathDragValueOpt<'a, V, T> {
    pub fn speed(mut self, speed: V) -> Self {
        self.speed = speed;
        self
    }
    pub fn max_decimals(mut self, d: usize) -> Self {
        self.max_decimals = d;
        self
    }
    pub fn suffix(mut self, s: &'a str) -> Self {
        self.suffix = Some(s);
        self
    }
    pub fn degrees(mut self) -> Self {
        self.degrees = true;
        self
    }
}

impl<'a, T: MapIndexable> MathDragValueOpt<'a, f32, T> {
    pub fn new(value: &'a mut Option<f32>, vars: &'a mut T) -> Self {
        Self { value, vars, speed: 0.1, max_decimals: 3, suffix: None, degrees: false }
    }
}

impl<'a, T: MapIndexable> MathDragValueOpt<'a, u32, T> {
    pub fn new(value: &'a mut Option<u32>, vars: &'a mut T) -> Self {
        Self { value, vars, speed: 1, max_decimals: 0, suffix: None, degrees: false }
    }
}

impl<T: MapIndexable> egui::Widget for MathDragValueOpt<'_, f32, T> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let drag = MathDrag {
            vars: self.vars,
            speed: f64::from(self.speed),
            decimals: self.max_decimals,
            suffix: self.suffix,
            degrees: self.degrees,
            range: f64::from(f32::MIN)..=f64::from(f32::MAX),
        };
        let (mut response, new) = drag.show(ui, self.value.map(f64::from));
        let new = new.map(|v| v as f32);
        if new != *self.value {
            *self.value = new;
            response.mark_changed();
        }
        response
    }
}

impl<T: MapIndexable> egui::Widget for MathDragValueOpt<'_, u32, T> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let drag = MathDrag {
            vars: self.vars,
            speed: f64::from(self.speed),
            decimals: 0,
            suffix: self.suffix,
            degrees: self.degrees,
            range: 0.0..=f64::from(u32::MAX),
        };
        let (mut response, new) = drag.show(ui, self.value.map(f64::from));
        let new = new.map(|v| v.round() as u32);
        if new != *self.value {
            *self.value = new;
            response.mark_changed();
        }
        response
    }
}

pub struct MultiMathValue<'a, 'b, 'c, 'd, T: MapIndexable> {
    hint_text: &'static str,
    values: &'b mut Option<Vec<f32>>,
    vars: &'c mut [&'d mut T],
    max_decimals: usize,
    suffix: Option<&'a str>,
    degrees: bool,
}

impl<'a, 'b, 'c, 'd, T: MapIndexable> MultiMathValue<'a, 'b, 'c, 'd, T> {
    pub fn new(
        hint_text: &'static str,
        values: &'b mut Option<Vec<f32>>,
        vars: &'c mut [&'d mut T],
    ) -> Self {
        Self {
            hint_text,
            values,
            vars,
            max_decimals: 3,
            suffix: None,
            degrees: false,
        }
    }

    pub fn max_decimals(mut self, d: usize) -> Self {
        self.max_decimals = d;
        self
    }

    pub fn suffix(mut self, s: &'a str) -> Self {
        self.suffix = Some(s);
        self
    }

    pub fn degrees(mut self) -> Self {
        self.degrees = true;
        self
    }
}

impl<'a, 'b, 'c, 'd, T: MapIndexable> egui::Widget for MultiMathValue<'a, 'b, 'c, 'd, T> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let id = ui.next_auto_id();

        let mut text = ui.memory_mut(|m| m.data.get_temp::<String>(id).unwrap_or_else(String::new));

        let edit_response = ui.add(
            egui::TextEdit::singleline(&mut text)
                .desired_width(ui.available_width())
                .clip_text(true)
                .font(egui::TextStyle::Monospace)
                .hint_text(self.hint_text),
        );

        let cancel = ui.input(|i| i.key_pressed(egui::Key::Escape));
        let commit = !cancel
            && (edit_response.lost_focus() || ui.input(|i| i.key_pressed(egui::Key::Enter)));

        if commit && !text.trim().is_empty() {
            let evaluated: Option<Vec<f32>> = self
                .vars
                .iter_mut()
                .map(|vars| math_interpreter::eval_inner(&text, *vars, self.degrees).map(|f| f as f32))
                .collect();

            if let Some(results) = evaluated {
                text.clear();
                *self.values = Some(results);
            }
        } else if cancel {
            text = String::new();
            *self.values = None;
        }

        ui.memory_mut(|m| {
            m.data.insert_temp(id, text);
        });

        edit_response
    }
}
