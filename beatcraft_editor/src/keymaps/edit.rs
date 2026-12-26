use egui::{Button, Id, Response, RichText, Sense, Ui, Widget};
use keybinds::{Key, KeyInput, KeySeq, Mods};
use std::fmt::Debug;
use std::hash::Hash;
use std::time::Duration;
use super::{mod_key, recorded_input, KeymapSystem, ModConv, MOD_KEYS};
use crate::widgets::keycap::{Keycap, KeycapChord, KeycapSeq};

#[derive(Clone, Default)]
struct Recording {
    target: Option<usize>,
    buf: Vec<KeyInput>,
    last: f64,
    area: Option<egui::Rect>,
    mods: Option<Mods>,
}

impl Recording {
    /// Writes the buffer into its slot and stops recording.
    fn commit(&mut self, seqs: &mut Vec<KeySeq>) -> bool {
        let rec = std::mem::take(self);
        let Some(idx) = rec.target else { return false };
        if rec.buf.is_empty() {
            return false;
        }
        let seq: KeySeq = rec.buf.into_iter().collect();
        if seqs.contains(&seq) {
            return false;
        }
        match seqs.get_mut(idx) {
            Some(slot) => *slot = seq,
            None => seqs.push(seq),
        }
        true
    }
}

/// One clickable binding.
struct Chip<'a> {
    inputs: &'a [KeyInput],
    recording: bool,
    conflicts: &'a [String],
    hint: &'a str,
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

impl From<&[KeyInput]> for KeycapSeq {
    fn from(inputs: &[KeyInput]) -> Self {
        KeycapSeq::new(inputs.iter().copied().map(KeycapChord::from))
    }
}

pub struct KeybindEdit<'a> {
    id: Id,
    seqs: &'a mut Vec<KeySeq>,
    conflicts: Vec<Vec<String>>,
    single: bool,
    idle: f64,
    hint: String,
}

impl<'a> KeybindEdit<'a> {
    pub fn new(id_salt: impl Hash + Debug, seqs: &'a mut Vec<KeySeq>) -> Self {
        Self {
            id: Id::unique(("keybind_edit", id_salt)),
            seqs,
            conflicts: Vec::new(),
            single: false,
            idle: 0.9,
            hint: String::new(),
        }
    }

    /// Bind single keys only, without modifiers or sequences.
    pub fn single(mut self) -> Self {
        self.single = true;
        self
    }

    pub fn conflicts(mut self, per_seq: Vec<Vec<String>>) -> Self {
        self.conflicts = per_seq;
        self
    }

    pub fn idle(mut self, seconds: f64) -> Self {
        self.idle = seconds;
        self
    }

    pub fn hint(mut self, hint: String) -> Self {
        self.hint = hint;
        self
    }
}

impl Widget for KeybindEdit<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self { id, seqs, conflicts, single, idle, hint } = self;
        let id = id.with(single);
        let ctx = ui.ctx().clone();
        let mut rec: Recording = ctx.data(|d| d.get_temp(id)).unwrap_or_default();
        let was_recording = rec.target.is_some();
        let (now, mods) = ui.input(|i| (i.time, i.modifiers.to_mods()));
        let mut changed = false;

        // Capture input
        if was_recording {
            KeymapSystem::mark_recording(&ctx);
            ctx.request_repaint_after(Duration::from_millis(250));

            let mut captured = Vec::new();
            ui.input_mut(|i| {
                i.events.retain(|ev| match recorded_input(ev, rec.area) {
                    Some(k) => {
                        captured.push(k);
                        false
                    }
                    None => true,
                })
            });

            // In single mode a bare modifier counts as a key.
            if single && captured.is_empty() {
                let prev = rec.mods.unwrap_or(Mods::NONE);
                captured.extend(
                    MOD_KEYS
                        .iter()
                        .find(|(m, _)| mods.contains(*m) && !prev.contains(*m))
                        .and_then(|(m, _)| mod_key(*m)),
                );
            }
            rec.mods = Some(mods);

            for k in captured {
                if k == KeyInput::new(Key::Esc, Mods::NONE) {
                    rec = Recording::default();
                    break;
                }
                rec.last = now;
                if single {
                    rec.buf.push(KeyInput::new(k.key(), Mods::NONE));
                    changed |= rec.commit(seqs);
                    break;
                }
                rec.buf.push(k);
            }
            if !rec.buf.is_empty() && now - rec.last > idle {
                changed |= rec.commit(seqs);
            }
        }

        // Draw
        let mut start = None;
        let mut remove = None;
        let mut area = None;
        let mut response = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                for (i, seq) in seqs.iter().enumerate() {
                    if single && seq.as_slice().len() != 1 {
                        continue;
                    }
                    let recording = rec.target == Some(i);
                    ui.horizontal(|ui| {
                        let layout = egui::Layout::right_to_left(egui::Align::Center);
                        ui.with_layout(layout, |ui| {
                            // Added first, so it sits at the far right.
                            let chip = ui.add(Chip {
                                inputs: if recording { &rec.buf } else { seq.as_slice() },
                                recording,
                                conflicts: conflicts.get(i).map_or(&[], Vec::as_slice),
                                hint: &hint,
                            });
                            if recording {
                                area = Some(chip.rect);
                                return;
                            }
                            if chip.clicked() {
                                start = Some(i);
                            }
                            if chip.secondary_clicked() {
                                remove = Some(i);
                            }
                            // Added second, so it's left of the keycaps.
                            let color = ui.visuals().error_fg_color;
                            let cross = RichText::new("\u{D7}").size(11.0).color(color);
                            let button = Button::new(cross).small().frame(false);
                            if ui.add(button).on_hover_text("Remove").clicked() {
                                remove = Some(i);
                            }
                        });
                    });
                }

                if rec.target == Some(seqs.len()) {
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let chip = ui.add(Chip { inputs: &rec.buf, recording: true, conflicts: &[], hint: &hint });
                            area = Some(chip.rect);
                        });
                    });
                } else {
                    let label = if seqs.is_empty() { "Unbound  \u{FF0B}" } else { "\u{FF0B}" };
                    let button = Button::new(RichText::new(label).size(12.0))
                        .frame_when_inactive(false);
                    let size = [ui.available_width(), 16.0];
                    if ui.add_sized(size, button).on_hover_text("Add binding").clicked() {
                        start = Some(seqs.len());
                    }
                }
            })
            .response;
        rec.area = area;

        // Apply clicks
        if let Some(i) = remove {
            seqs.remove(i);
            changed = true;
            rec = Recording::default();
        }
        if let Some(i) = start {
            rec = Recording {
                target: Some(i),
                last: now,
                mods: Some(mods),
                ..Recording::default()
            };
            KeymapSystem::mark_recording(&ctx);
        } else if was_recording
            && ui.input(|i| i.pointer.primary_pressed() || i.pointer.secondary_pressed())
            && !response.contains_pointer()
        {
            changed |= rec.commit(seqs);
        }

        ctx.data_mut(|d| d.insert_temp(id, rec));
        if changed {
            response.mark_changed();
        }
        response
    }
}