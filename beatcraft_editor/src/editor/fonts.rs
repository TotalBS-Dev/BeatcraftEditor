use std::sync::Arc;
use egui::{Context, FontData, FontDefinitions, FontFamily, TextStyle};
use serde::{Deserialize, Serialize};
use crate::editor::language::LANG;
use crate::widgets::enum_selector::{EnumSelect, OptionContent};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum UiFont {
    Monocraft,
    SourceCodePro,
}

impl EnumSelect for UiFont {
    const VARIANTS: &'static [Self] = &[
        Self::Monocraft,
        Self::SourceCodePro,
    ];

    fn content(self) -> OptionContent {
        OptionContent::Text(match self {
            Self::Monocraft => "Monocraft".to_string(),
            Self::SourceCodePro => "SourceCodePro".to_string(),
        })
    }
}

impl UiFont {
    fn name(self) -> &'static str {
        match self {
            Self::Monocraft => "monocraft",
            Self::SourceCodePro => "source-code-pro",
        }
    }

    pub fn family(self) -> FontFamily {
        FontFamily::Name(self.name().into())
    }
}

/// Call once, in `App::new`.
pub fn install(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    // egui's built-in fonts, used for any missing glyphs.
    let fallbacks = fonts.families[&FontFamily::Proportional].clone();

    let files: [(UiFont, &'static [u8]); 2] = [
        (UiFont::Monocraft, include_bytes!("../assets/fonts/Monocraft-nerd-fonts-patched.ttc")),
        (UiFont::SourceCodePro, include_bytes!("../assets/fonts/SourceCodePro-Regular.ttf")),
    ];

    for (font, bytes) in files {
        // For a .ttc, `FontData::index` picks the face in the collection (default 0).
        fonts.font_data.insert(font.name().into(), Arc::new(FontData::from_static(bytes)));

        let mut list = vec![font.name().to_owned()];
        list.extend(fallbacks.iter().cloned());
        fonts.families.insert(font.family(), list);
    }

    // Code and keycaps always use Source Code Pro.
    fonts
        .families
        .entry(FontFamily::Monospace)
        .or_default()
        .insert(0, UiFont::SourceCodePro.name().into());

    ctx.set_fonts(fonts);
}

/// Cheap to call whenever the setting changes.
pub fn set_ui_font(ctx: &Context, font: UiFont) {
    ctx.all_styles_mut(|style| {
        for (text_style, font_id) in &mut style.text_styles {
            // if *text_style != TextStyle::Monospace {
                font_id.family = font.family();
            // }
        }
    });
}