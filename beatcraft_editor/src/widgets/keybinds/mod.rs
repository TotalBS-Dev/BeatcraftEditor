use crate::keymaps::edit::Recording;
use crate::keymaps::{mod_key, recorded_input, KeymapSystem, ModConv, MOD_KEYS};
use crate::widgets::keybinds::chip::Chip;
use egui::{Button, Color32, Id, Response, ScrollArea, Ui, Widget};
use keybinds::{Key, KeyInput, KeySeq, Mods};
use std::fmt::Debug;
use std::hash::Hash;
use std::time::Duration;
use crate::data::CLOSE_X;
use crate::widgets::keybinds::keycap::{Keycap, DEPTH};

pub mod chip;
pub mod keycap;

const X_SIZE: f32 = 14.0;

pub struct KeybindEdit<'a> {
    pub id: Id,
    pub seqs: &'a mut Vec<KeySeq>,
    pub conflicts: Vec<Vec<String>>,
    pub single: bool,
    pub idle: f64,
    pub hint: String,
}

fn scrolling_chip(ui: &mut Ui, id: Id, chip: Chip) -> Response {
    let recording = chip.recording;
    let visible = ui.available_width();
    let width_id = id.with("chip_width");
    let last: Option<f32> = ui.data(|d| d.get_temp(width_id));

    ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
    ui.spacing_mut().scroll.bar_width = 4.0;

    ScrollArea::horizontal()
        .id_salt((id, recording))
        .max_width(visible)
        .auto_shrink([false, true])
        .stick_to_right(recording)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_space((visible - last.unwrap_or(visible)).max(0.0));
                let response = ui.add(chip);
                if last != Some(response.rect.width()) {
                    ui.data_mut(|d| d.insert_temp(width_id, response.rect.width()));
                    ui.ctx().request_discard("keybind chip width");
                }
                response
            })
                .inner
        })
        .inner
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
                    ui.horizontal_top(|ui| {
                        let (x_slot, _) = ui.allocate_exact_size(egui::Vec2::splat(X_SIZE), egui::Sense::hover());

                        let chip = scrolling_chip(ui, id.with(i), Chip {
                            inputs: if recording { &rec.buf } else { seq.as_slice() },
                            recording,
                            conflicts: conflicts.get(i).map_or(&[], Vec::as_slice),
                            hint: &hint,
                        });
                        if recording {
                            area = Some(chip.rect.intersect(ui.clip_rect()));
                            return;
                        }
                        if chip.clicked() {
                            start = Some(i);
                        }
                        if chip.secondary_clicked() {
                            remove = Some(i);
                        }

                        let center = egui::pos2(x_slot.center().x, chip.rect.center().y - DEPTH / 2.0);
                        let x_rect = egui::Rect::from_center_size(center, egui::Vec2::splat(X_SIZE));
                        let button = Button::new(CLOSE_X).small().frame(false);
                        if ui.place(x_rect, button).on_hover_text("Remove").clicked() {
                            remove = Some(i);
                        }
                    });
                }
                if !seqs.is_empty() {
                    ui.add_space(6.0);
                }
                if rec.target == Some(seqs.len()) {
                    ui.horizontal(|ui| {
                        ui.add_space(X_SIZE + ui.spacing().item_spacing.x);
                        let chip = scrolling_chip(ui, id.with(seqs.len()), Chip {
                            inputs: &rec.buf,
                            recording: true,
                            conflicts: &[],
                            hint: &hint,
                        });
                        area = Some(chip.rect.intersect(ui.clip_rect()));
                    });
                } else {
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (fill, text, hover) = if seqs.is_empty() {
                                (Color32::from_rgb(214, 170, 40), Color32::BLACK, "Unbound. Click to add a binding")
                            } else {
                                (Color32::from_rgb(52, 135, 70), Color32::WHITE, "Add binding")
                            };
                            let cap = Keycap::new("+").colors(fill, text).clickable();
                            ui.add_space(6.);
                            if ui.add(cap).on_hover_text(hover).clicked() {
                                start = Some(seqs.len());
                            }
                        });
                    });
                }
            })
            .response;
        rec.area = area;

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