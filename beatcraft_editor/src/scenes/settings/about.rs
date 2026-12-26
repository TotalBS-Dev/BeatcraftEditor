use std::sync::Arc;
use eframe::Frame;
use egui::{ScrollArea, Ui};
use egui_markdown::{LinkHandler, MarkdownLabel};
use crate::editor::AppState;

const ABOUT: &str = concat!(
    include_str!("../../../../about.md"),
    "\n### OFL-1.1 License: Monocraft\n\n~~~~text\n",
    include_str!("../../../../third-party-notices/licenses/Fonts/Monocraft/LICENSE"),
    "\n~~~~\n",
    "\n### OFL-1.1 License: Source Code Pro\n\n~~~~text\n",
    include_str!("../../../../third-party-notices/licenses/Fonts/SourceCodePro/LICENSE"),
    "\n~~~~\n",
);

/// Sends Markdown link clicks to the link prompt.
struct PromptLinks<'a>(&'a AppState);

impl LinkHandler for PromptLinks<'_> {
    fn click(&self, _text: &str, href: &str, _ui: &mut Ui) -> bool {
        self.0.open_link(href);
        true
    }
}

/// "MIT: serde, egui, winit +12 more"
fn license_title(license: &str, body: &str) -> String {
    const SHOWN: usize = 3;

    // Only look above the license text, at lines like "- [serde 1.0.0](url)".
    let used_by = body.split("~~~~").next().unwrap_or_default();
    let crates: Vec<&str> = used_by
        .lines()
        .filter_map(|line| line.strip_prefix("- [")?.split_whitespace().next())
        .collect();

    if crates.is_empty() {
        // The font sections have no list.
        return license.to_owned();
    }

    let names = crates[..crates.len().min(SHOWN)].join(", ");
    match crates.len().saturating_sub(SHOWN) {
        0 => format!("{license}: {names}"),
        more => format!("{license}: {names} +{more} more"),
    }
}

pub fn draw(ui: &mut Ui, _frame: &mut Frame, state: Arc<AppState>) {
    let links = PromptLinks(&state);
    let markdown = |ui: &mut Ui, id: usize, text: &str| {
        MarkdownLabel::new(egui::Id::unique(("about", id)), text)
            .link_handler(&links)
            .show(ui);
    };

    // The intro, then one chunk per "###" license heading.
    let mut sections = ABOUT.split("\n### ");
    let intro = sections.next().unwrap_or_default();

    egui::CentralPanel::default().show(ui, |ui| {
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.style_mut().url_in_tooltip = true;
            markdown(ui, 0, intro);

            for (i, section) in sections.enumerate() {
                let (title, body) = section.split_once('\n').unwrap_or((section, ""));
                egui::CollapsingHeader::new(license_title(title, body))
                    .id_salt(i)
                    .show(ui, |ui| markdown(ui, i + 1, body));
            }
        });
    });
}