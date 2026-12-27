use std::cell::RefCell;
use std::sync::Arc;
use eframe::Frame;
use egui::{Id, Ui, WidgetText};
use egui_dock::{DockArea, DockState, NodeIndex, Style, TabViewer};
use crate::editor::AppState;
use crate::editor::language::LANG;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Section {
    Viewport,
    Meshes,
    Mirror,
    Placements,
    SpectrogramAndFog,
    CameraControls,
}

struct SectionPanel {
    section: Section,
    tab_hidden: bool,
}

struct Viewer {
    state: Arc<AppState>,
}

impl TabViewer for Viewer {
    type Tab = SectionPanel;

    fn id(&mut self, tab: &mut SectionPanel) -> Id {
        Id::unique(tab.section)
    }

    fn title(&mut self, tab: &mut SectionPanel) -> WidgetText {
        LANG.get(match tab.section {
            Section::Viewport => "mesh-overview-section-viewport",
            Section::Meshes => "mesh-overview-section-meshes",
            Section::Mirror => "mesh-overview-section-mirror",
            Section::Placements => "mesh-overview-section-placements",
            Section::SpectrogramAndFog => "mesh-overview-section-spectrogram-and-fog",
            Section::CameraControls => "section-camera-controls",
        })
            .into()
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut SectionPanel) {
        match tab.section {
            Section::Viewport => {
                if ui.rect_contains_pointer(ui.max_rect()) {
                    self.state.push_key_ctx("hover-3d-region");
                }
            }
            Section::Meshes => {
                if tab.tab_hidden {
                    ui.label(LANG.get("mesh-overview-section-meshes"));
                }

            }
            Section::Mirror => {
                if tab.tab_hidden {
                    ui.label(LANG.get("mesh-overview-section-mirror"));
                }

            }
            Section::Placements => {
                if tab.tab_hidden {
                    ui.label(LANG.get("mesh-overview-section-placements"));
                }

            }
            Section::SpectrogramAndFog => {
                if tab.tab_hidden {
                    ui.label(LANG.get("mesh-overview-section-spectrogram-and-fog"));
                }

            }
            Section::CameraControls => {
                if tab.tab_hidden {
                    ui.label(LANG.get("section-camera-controls"));
                }

            }
        }
    }

    fn is_closeable(&self, _tab: &SectionPanel) -> bool {
        false
    }

    fn allowed_in_windows(&self, tab: &mut SectionPanel) -> bool {
        tab.section != Section::Viewport
    }

    fn clear_background(&self, tab: &SectionPanel) -> bool {
        tab.section != Section::Viewport
    }

    fn scroll_bars(&self, _tab: &SectionPanel) -> [bool; 2] {
        let scroll = false;
        [scroll, scroll]
    }
}

impl SectionPanel {
    pub fn new(section: Section) -> Self {
        Self {
            section,
            tab_hidden: false,
        }
    }
}

fn default_layout() -> DockState<SectionPanel> {
    use Section::*;

    let mut dock = DockState::new(vec![
        SectionPanel::new(Viewport)
    ]);
    let tree = dock.main_surface_mut();

    let [center, left] = tree.split_left(
        NodeIndex::root(),
        0.2,
        vec![SectionPanel::new(Meshes)]
    );
    let [_, mirror] = tree.split_below(
        left,
        0.75,
        vec![SectionPanel::new(Mirror)]
    );
    tree.split_below(
        mirror,
        0.8,
        vec![SectionPanel::new(CameraControls)]
    );

    let [_, right] = tree.split_right(
        center,
        0.8,
        vec![SectionPanel::new(Placements)]
    );
    tree.split_below(
        right,
        0.75,
        vec![SectionPanel::new(SpectrogramAndFog)]
    );


    dock
}

thread_local! {
    static VIEW: RefCell<DockState<SectionPanel>> =
        RefCell::new(default_layout());
}

pub fn draw(ui: &mut Ui, _frame: &mut Frame, state: Arc<AppState>) {
    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            VIEW.with_borrow_mut(|dock| {
                for (_, leaf) in dock.iter_leaves_mut() {
                    let hidden = leaf.len() == 1;
                    leaf.tab_bar_hidden = hidden;
                    for panel in leaf.tabs.iter_mut() {
                        panel.tab_hidden = hidden;
                    }
                }

                let mut style = Style::from_egui(ui.style());
                style.tab.tab_body.hidden_tab_bar_drag_height = Some(10.0);
                style.buttons.show_tab_bar_size = 0.0;
                style.buttons.show_tab_bar_hover_expand = 0.0;

                DockArea::new(dock)
                    .style(style)
                    .hidable_tab_bars(true)
                    .tab_context_menus(false)
                    .show_inside(ui, &mut Viewer { state });
            });
        });
}