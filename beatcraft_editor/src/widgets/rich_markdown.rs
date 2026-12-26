use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId, Stroke, TextStyle, Ui};

// Longer markers come first, so "**" isn't read as two "*".
const MARKERS: [&str; 4] = ["**", "~~", "*", "`"];

#[derive(Default, Clone, Copy)]
struct Flags {
    bold: bool,
    strike: bool,
    italic: bool,
    code: bool,
}

impl Flags {
    fn get_mut(&mut self, marker: &str) -> &mut bool {
        match marker {
            "**" => &mut self.bold,
            "~~" => &mut self.strike,
            "*" => &mut self.italic,
            _ => &mut self.code,
        }
    }

    fn format(self, ui: &Ui, font: &FontId) -> TextFormat {
        let visuals = ui.visuals();
        let mut format = TextFormat {
            font_id: font.clone(),
            // Replaced by the widget's own text color, so hover colors still work.
            color: Color32::PLACEHOLDER,
            italics: self.italic,
            ..Default::default()
        };
        if self.bold {
            format.color = visuals.strong_text_color();
        }
        if self.strike {
            format.strikethrough = Stroke::new(1.0f32, visuals.text_color());
        }
        if self.code {
            format.font_id = TextStyle::Monospace.resolve(ui.style());
            format.background = visuals.code.bg_color;
        }
        format
    }
}

/// Supports **bold**, *italic*, ~~strikethrough~~, `code`, "# " headings and backslash escapes.
pub fn rich_md(ui: &Ui, text: &str) -> LayoutJob {
    let mut job = LayoutJob::default();

    for (number, line) in text.split('\n').enumerate() {
        let (line, style) = match line.strip_prefix("# ") {
            Some(title) => (title, TextStyle::Heading),
            None => (line, TextStyle::Body),
        };
        let font = style.resolve(ui.style());
        if number > 0 {
            job.append("\n", 0.0, Flags::default().format(ui, &font));
        }
        parse_line(ui, &mut job, line, &font);
    }
    job
}

fn parse_line(ui: &Ui, job: &mut LayoutJob, line: &str, font: &FontId) {
    let mut flags = Flags::default();
    let mut pending = String::new();
    let mut rest = line;

    while let Some(c) = rest.chars().next() {
        if c == '\\'
            && !flags.code
            && let Some(next) = rest[1..].chars().next()
            && next.is_ascii_punctuation()
        {
            pending.push(next);
            rest = &rest[2..];
            continue;
        }

        // Inside code, only the closing backtick counts.
        let marker = MARKERS
            .into_iter()
            .find(|m| rest.starts_with(m) && (!flags.code || *m == "`"));

        let Some(marker) = marker else {
            pending.push(c);
            rest = &rest[c.len_utf8()..];
            continue;
        };

        let before = &line[..line.len() - rest.len()];
        let after = &rest[marker.len()..];
        // Unmatched markers and things like "2 * 3" stay as typed.
        let valid = if *flags.get_mut(marker) {
            marker == "`" || !before.ends_with(char::is_whitespace)
        } else {
            (marker == "`" || !after.starts_with(char::is_whitespace))
                && after.match_indices(marker).any(|(i, _)| i > 0)
        };

        if valid {
            job.append(&std::mem::take(&mut pending), 0.0, flags.format(ui, font));
            let flag = flags.get_mut(marker);
            *flag = !*flag;
        } else {
            pending.push_str(marker);
        }
        rest = after;
    }
    job.append(&pending, 0.0, flags.format(ui, font));
}