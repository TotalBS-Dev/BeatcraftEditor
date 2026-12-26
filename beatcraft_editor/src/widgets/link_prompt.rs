use egui::{Id, Label, Modal, OpenUrl, Response, RichText, Ui, Widget};
use crate::editor::language::LANG;

/// Asks before opening a link. Draws nothing while `link` is `None`.
pub struct LinkPrompt<'a> {
    link: &'a mut Option<String>,
}

impl<'a> LinkPrompt<'a> {
    pub fn new(link: &'a mut Option<String>) -> Self {
        Self { link }
    }
}

impl Widget for LinkPrompt<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Some(url) = self.link.clone() else {
            return ui.response();
        };
        let mut close = false;

        let modal = Modal::new(Id::unique("link_prompt"))
            .show(ui.ctx(), |ui| {
                ui.set_min_width(330.0);
                ui.set_max_width(700.);
                ui.heading(LANG.get("link-prompt-title"));
                ui.add_space(8.0);
                ui.add(Label::new(RichText::new(&url).monospace()).wrap());
                ui.add_space(12.0);

                // The width of the popup's content so far (heading and link).
                let content_width = ui.min_rect().width();
                let id = ui.id().with("button_row_width");
                let row_width: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.0);

                ui.horizontal(|ui| {
                    ui.add_space(((content_width - row_width) / 2.0).max(0.0));

                    // Group the buttons so their width can be measured without the padding.
                    let buttons = ui.horizontal(|ui| {
                        if ui.button(LANG.get("open")).clicked() {
                            ui.ctx().open_url(OpenUrl::new_tab(&url));
                            close = true;
                        }
                        if ui.button(LANG.get("link-prompt-copy")).clicked() {
                            ui.ctx().copy_text(url.clone());
                            close = true;
                        }
                        if ui.button(LANG.get("cancel")).clicked() {
                            close = true;
                        }
                    });

                    let width = buttons.response.rect.width();
                    if width != row_width {
                        ui.data_mut(|d| d.insert_temp(id, width));
                        ui.ctx().request_discard("center link prompt buttons");
                    }
                });
            });

        // Clicking outside the popup also cancels.
        if close || modal.should_close() {
            *self.link = None;
        }
        modal.response
    }
}