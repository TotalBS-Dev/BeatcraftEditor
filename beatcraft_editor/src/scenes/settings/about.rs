use std::sync::Arc;
use eframe::Frame;
use egui::{ScrollArea, Ui};
use egui_markdown::{LinkHandler, MarkdownLabel};
use crate::editor::AppState;
use std::sync::LazyLock;

const OFL: &str = "SIL Open Font License 1.1";

/// (name, url, license file) for fonts that cargo-about doesn't know about.
const FONTS: [(&str, &str, &str); 2] = [
    (
        "Monocraft",
        "https://github.com/IdreesInc/Monocraft",
        include_str!("../../../../third-party-notices/licenses/Fonts/Monocraft/LICENSE"),
    ),
    (
        "Source Code Pro",
        "https://github.com/adobe-fonts/source-code-pro",
        include_str!("../../../../third-party-notices/licenses/Fonts/SourceCodePro/LICENSE"),
    ),
];

// o7 binary size
static ABOUT: LazyLock<String> = LazyLock::new(build_about);

fn build_about() -> String {
    let mut about = include_str!("../../../../about.md").replace("\r\n", "\n");

    let sections: String = FONTS
        .iter()
        .map(|(name, url, license)| {
            format!("\n### {OFL}\n\nUsed by:\n\n- [{name}]({url})\n\n~~~~text\n{license}\n~~~~\n")
        })
        .collect();

    // Bump the count in the overview list.
    let prefix = format!("\n- {OFL} (");
    if let Some(start) = about.find(&prefix).map(|i| i + prefix.len())
        && let Some(len) = about[start..].find(')')
        && let Ok(count) = about[start..start + len].parse::<usize>()
    {
        about.replace_range(start..start + len, &(count + FONTS.len()).to_string());
    }

    // Place the fonts before the first OFL section, or at the end if there isn't one.
    let position = about.find(&format!("\n### {OFL}\n")).unwrap_or(about.len());
    about.insert_str(position, &sections);
    about
}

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
        .filter_map(|line| {
            let label = line.strip_prefix("- [")?.split_once("](")?.0;
            // Drop the version, if there is one. Font names can contain spaces.
            Some(match label.rsplit_once(' ') {
                Some((name, version)) if version.starts_with(|c: char| c.is_ascii_digit()) => name,
                _ => label,
            })
        })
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