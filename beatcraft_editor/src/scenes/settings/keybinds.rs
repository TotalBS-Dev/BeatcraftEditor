use std::sync::Arc;
use eframe::Frame;
use egui::{ScrollArea, Ui};
use crate::editor::AppState;
use crate::editor::language::LANG;
use crate::keymaps::KeymapSystem;
use crate::keymaps::keybind::KeyAction;
use egui::Id;
use egui_extras::{Column, TableBuilder};

use KeybindGroupPosition::{Full, Left, NewLeft, Right};
use crate::widgets::bar_slider::BarSlider;
use crate::widgets::rich_markdown::rich_md;

struct SectionDef {
    id: &'static str,
    title_key: &'static str,
    groups: &'static [GroupDef],
}

struct GroupDef {
    id: &'static str,
    title_key: &'static str,
    position: KeybindGroupPosition,
}

/// Every section and group, in display order.
const SECTIONS: &[SectionDef] = &[
    SectionDef {
        id: "general",
        title_key: "keygroup-general",
        groups: &[
            GroupDef { id: "general", title_key: "keygroup-general.general", position: Left },
            GroupDef { id: "camera", title_key: "keygroup-general.camera", position: Right },
            GroupDef { id: "visuals", title_key: "keygroup-general.visuals", position: Right },
        ],
    },
    SectionDef {
        id: "mesh",
        title_key: "keygroup-mesh",
        groups: &[
            GroupDef { id: "parts", title_key: "keygroup-mesh.parts", position: Left },
            GroupDef { id: "visuals", title_key: "keygroup-mesh.visuals", position: Right },
            GroupDef { id: "geometry", title_key: "keygroup-mesh.geometry", position: Right },
        ],
    },
    SectionDef {
        id: "beatmap",
        title_key: "keygroup-beatmap",
        groups: &[
            GroupDef { id: "tools", title_key: "keygroup-beatmap.tools", position: Left },
            GroupDef { id: "cut-direction", title_key: "keygroup-beatmap.cut-direction", position: Right },
            GroupDef { id: "note-type", title_key: "keygroup-beatmap.note-type", position: NewLeft },
            GroupDef { id: "note-color", title_key: "keygroup-beatmap.note-color", position: Right },
            GroupDef { id: "placement", title_key: "keygroup-beatmap.placement", position: Left },
            GroupDef { id: "playback", title_key: "keygroup-beatmap.playback", position: Right },
        ],
    },
    SectionDef {
        id: "debug",
        title_key: "keygroup-debug",
        groups: &[
            GroupDef { id: "general", title_key: "keygroup-debug.general", position: Left },
            GroupDef { id: "visuals", title_key: "keygroup-debug.visuals", position: Right },
        ],
    },
];

pub trait SettingsEntry: KeyAction {
    const SECTION: &'static str;
    const GROUP: &'static str;
    const ORDER: u32;
    /// Use the single-key editor.
    const SINGLE: bool;
}

pub struct KeybindSettingsLayout {
    sections: Vec<KeybindSection>,
}


#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum KeybindGroupPosition {
    Left,
    Right,
    /// Start a new pair of columns, with this group on the left.
    NewLeft,
    /// Start a new pair of columns, with this group on the right.
    NewRight,
    Full,
}

impl KeybindGroupPosition {
    fn is_right(self) -> bool {
        matches!(self, Self::Right | Self::NewRight)
    }

    /// Whether a group here can share a column block with the groups before it.
    fn joins_previous(self) -> bool {
        matches!(self, Self::Left | Self::Right)
    }
}

struct KeybindSection {
    def: &'static SectionDef,
    groups: Vec<KeybindGroup>,
}

struct KeybindGroup {
    def: &'static GroupDef,
    keys: Vec<Entry>,
}

struct Entry {
    order: u32,
    single: bool,
    action: Box<dyn KeyAction>,
}

pub struct ModifiableKeybind {
    pub register: fn(&mut KeybindSettingsLayout),
}

inventory::collect!(ModifiableKeybind);

impl Default for KeybindSettingsLayout {
    fn default() -> Self {
        Self::new()
    }
}

impl KeybindSettingsLayout {
    pub fn new() -> Self {
        let sections = SECTIONS
            .iter()
            .map(|def| KeybindSection {
                def,
                groups: def
                    .groups
                    .iter()
                    .map(|def| KeybindGroup { def, keys: Vec::new() })
                    .collect(),
            })
            .collect();
        let mut layout = Self { sections };

        for key in inventory::iter::<ModifiableKeybind> {
            (key.register)(&mut layout);
        }
        for group in layout.sections.iter_mut().flat_map(|s| &mut s.groups) {
            group.keys.sort_by_key(|e| (e.order, e.action.name()));
        }
        layout
    }

    pub fn register<K: SettingsEntry>(&mut self, key: K) {
        if key.is_hidden() {
            return;
        }
        let group = self
            .sections
            .iter_mut()
            .find(|s| s.def.id == K::SECTION)
            .and_then(|s| s.groups.iter_mut().find(|g| g.def.id == K::GROUP))
            .unwrap_or_else(|| panic!("no keybind settings group {}/{}", K::SECTION, K::GROUP));
        group.keys.push(Entry { order: K::ORDER, single: K::SINGLE, action: Box::new(key) });
    }

    fn show(&self, ui: &mut Ui, keymaps: &mut KeymapSystem) {
        for section in &self.sections {
            ui.vertical_centered(|ui| ui.heading(LANG.get(section.def.title_key)));
            ui.separator();

            for chunk in section
                .groups
                .chunk_by(|a, b| a.def.position != Full && b.def.position.joins_previous())
            {
                if chunk[0].def.position == Full {
                    let group = &chunk[0];
                    ui.vertical_centered(|ui| ui.strong(LANG.get(group.def.title_key)));
                    ui.columns(2, |columns| {
                        for (i, ui) in columns.iter_mut().enumerate() {
                            let entries: Vec<&Entry> = group.keys.iter().skip(i).step_by(2).collect();
                            key_table(ui, (group.def.title_key, i), &entries, keymaps);
                        }
                    });
                } else {
                    ui.columns(2, |columns| {
                        for group in chunk {
                            let ui = &mut columns[usize::from(group.def.position.is_right())];
                            ui.vertical_centered(|ui| ui.strong(LANG.get(group.def.title_key)));
                            let entries: Vec<&Entry> = group.keys.iter().collect();
                            key_table(ui, (group.def.title_key, 0), &entries, keymaps);
                            ui.add_space(8.0);
                        }
                    });
                }
            }
            ui.add_space(16.0);
        }
    }
}
fn key_table(ui: &mut Ui, salt: (&str, usize), entries: &[&Entry], keymaps: &mut KeymapSystem) {
    let height_id = |entry: &Entry| Id::unique(("key_row_height", entry.action.name()));
    let heights: Vec<f32> = entries
        .iter()
        .map(|e| ui.data(|d| d.get_temp(height_id(e))).unwrap_or(48.0))
        .collect();
    let font = egui::TextStyle::Body.resolve(ui.style());
    let widest = entries
        .iter()
        .map(|e| {
            let label = LANG.get(e.action.translation_key());
            let color = ui.visuals().text_color();
            ui.painter().layout_no_wrap(label, font.clone(), color).size().x
        })
        .fold(0.0, f32::max);
    let name_width = (widest + 8.0).min(ui.available_width() * 0.65);
    TableBuilder::new(ui)
        .id_salt(salt)
        .striped(true)
        .vscroll(false)
        .column(Column::exact(name_width))
        .column(Column::remainder().clip(true))
        .body(|mut body| {
            for (entry, height) in entries.iter().zip(heights) {
                body.row(height, |mut row| {
                    row.col(|ui| {
                        ui.add_space(6.0);
                        let key = entry.action.translation_key();
                        ui.add(egui::Label::new(LANG.get(key)).truncate())
                            .on_hover_text(rich_md(ui, &LANG.get(&format!("{key}.description"))));
                    });
                    row.col(|ui| {
                        let name = entry.action.name();
                        let response = if entry.single {
                            keymaps.single_edit(ui, name)
                        } else {
                            keymaps.seq_edit(ui, name)
                        };
                        let measured = response.rect.height() + 8.0;
                        if measured != height {
                            ui.data_mut(|d| d.insert_temp(height_id(entry), measured));
                            ui.ctx().request_discard("keybind row height");
                        }
                    });
                });
            }
        });
}

thread_local! {
    static LAYOUT: KeybindSettingsLayout = KeybindSettingsLayout::new();
}

pub fn draw(ui: &mut Ui, _frame: &mut Frame, _state: Arc<AppState>, keymaps: &mut KeymapSystem) {
    egui::CentralPanel::default().show(ui, |ui| {

        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let full_width = ui.available_width();
            ui.horizontal_top(|ui| {
                const MARGIN: f32 = 0.15;
                ui.add_space(full_width * MARGIN);
                ui.vertical(|ui| {
                    ui.set_width(full_width * (1. - (2. * MARGIN)));
                    ui.vertical_centered(|ui| {
                        ui.heading(LANG.get("keybinds"));
                    });
                    ui.horizontal(|ui| {
                        ui.label(LANG.get("keybinds-sequence-timeout"))
                            .on_hover_text(rich_md(ui, &LANG.get("keybinds-sequence-timeout.description")));
                        ui.add(
                            BarSlider::new(&mut keymaps.timeout, 0.1..=2.0)
                                .step_by(0.05)
                                .show_value(true)
                                .decimals(2)
                                .suffix(" s"),
                        );
                    });
                    ui.add_space(12.);
                    LAYOUT.with(|layout| layout.show(ui, keymaps));
                });
            });
        });
    });
}
