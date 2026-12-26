use egui::{Id, Modal, Ui};
use crate::data::DB_LOGIC;
use crate::editor::App;
use crate::editor::language::LANG;
use crate::editor::scene::{EditorScene, Scene, SettingsScene};
use crate::widgets::menubar::action_button::ActionButton;
use crate::keymaps::actions;
use crate::widgets::menubar::enum_menu::EnumMenu;

impl App {

    pub fn menubar_file(&mut self, ui: &mut Ui) {
        ui.set_width(220.);

        if !matches!(*self.state.scene.read(), Scene::Menu) {
            if ui.button(LANG.get("menu-file-menu")).clicked() {
                *self.state.scene.write() = Scene::Menu;
            }
            ui.separator(); // --------------------------------------
        }

        if ui.button(LANG.get("menu-file-new")).clicked() {
            tracing::debug!(target: DB_LOGIC, "File > New");
        }
        if ui.button(LANG.get("menu-file-open")).clicked() {
            tracing::debug!(target: DB_LOGIC, "File > Open...");
        }
        ui.menu_button(
            LANG.get("menu-file-recents"),
            |ui| {
                ui.label("coming soon");
            }
        );
        if ui.button(LANG.get("menu-file-close-project")).clicked() {
            tracing::debug!(target: DB_LOGIC, "File > Close Project");
        }
        ui.separator(); // ------------------------------------------

        if ui.button(LANG.get("menu-file-settings")).clicked() {
            *self.state.scene.write() = Scene::Settings(SettingsScene::Keybinds);
        }
        if ui.button(LANG.get("menu-file-save-all")).clicked() {
            tracing::debug!(target: DB_LOGIC, "File > Save All");
        }
        ui.separator(); // ------------------------------------------

        if ui.button(LANG.get("menu-file-export")).clicked() {
            tracing::debug!(target: DB_LOGIC, "File > Export");
        }
        ui.separator(); // ------------------------------------------

        if ui.button(LANG.get("menu-file-exit")).clicked() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }



    }

    pub fn menubar_edit(&mut self, ui: &mut Ui) {
        ui.set_width(220.);

        ui.add(ActionButton::new(actions::Undo, &self.keymaps, &self.state).with_name_key("menu-edit-undo"));
        ui.add(ActionButton::new(actions::Redo, &self.keymaps, &self.state).with_name_key("menu-edit-redo"));
        ui.separator(); // ------------------------------------------

        ui.add(ActionButton::new(actions::Copy, &self.keymaps, &self.state).with_name_key("menu-edit-copy"));
        ui.add(ActionButton::new(actions::Cut, &self.keymaps, &self.state).with_name_key("menu-edit-cut"));
        ui.add(ActionButton::new(actions::Paste, &self.keymaps, &self.state).with_name_key("menu-edit-paste"));
        ui.add(ActionButton::new(actions::Delete, &self.keymaps, &self.state).with_name_key("menu-edit-delete"));
        ui.add(ActionButton::new(actions::SelectAll, &self.keymaps, &self.state).with_name_key("menu-edit-select-all"));
        ui.separator(); // ------------------------------------------

        if ui.button(LANG.get("menu-edit-templates")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Edit > Templates");
        }
        if ui.button(LANG.get("menu-edit-bookmarks")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Edit > Bookmarks");
        }

    }

    pub fn menubar_view(&mut self, ui: &mut Ui) {
        ui.set_width(220.);

        if ui.button(LANG.get("menu-view-tool-windows")).clicked() {
            tracing::debug!(target: DB_LOGIC, "View > Tool Windows");
        }
        if ui.button(LANG.get("menu-view-appearance")).clicked() {
            tracing::debug!(target: DB_LOGIC, "View > Appearance");
        }

        ui.separator(); // ------------------------------------------

        // Only when in mesh editor
        if matches!(*self.state.scene.read(), Scene::Editor(EditorScene::Mesh(_))) {
            ui.add(ActionButton::new(actions::toggle::Vertices, &self.keymaps, &self.state).with_name_key("menu-view-vertices"));
            ui.add(ActionButton::new(actions::toggle::Wireframe, &self.keymaps, &self.state).with_name_key("menu-view-wireframe"));
            ui.add(ActionButton::new(actions::toggle::Grid, &self.keymaps, &self.state).with_name_key("menu-view-grid"));
            ui.add(ActionButton::new(actions::toggle::RenderStyle, &self.keymaps, &self.state).with_name_key("menu-view-render-style"));
            ui.separator(); // --------------------------------------
        }

        let mut font = *self.state.font.read();
        if ui.add(EnumMenu::new(LANG.get("menu-view-font"), &mut font)).changed() {
            self.state.set_font(ui.ctx(), font);
        }


    }

    pub fn menubar_git(&mut self, ui: &mut Ui) {
        ui.set_width(220.);

        if ui.button(LANG.get("menu-git-commit")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Git > Commit");
        }
        if ui.button(LANG.get("menu-git-push")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Git > Push");
        }
        if ui.button(LANG.get("menu-git-update")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Git > Update Project");
        }
        if ui.button(LANG.get("menu-git-pull")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Git > Pull");
        }
        ui.separator(); // ------------------------------------------

        if ui.button(LANG.get("menu-git-merge")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Git > Merge...");
        }
        if ui.button(LANG.get("menu-git-rebase")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Git > Rebase...");
        }
        ui.separator(); // ------------------------------------------

        if ui.button(LANG.get("menu-git-branches")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Git > Branches...");
        }
        if ui.button(LANG.get("menu-git-new-branch")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Git > New Branch...");
        }
        if ui.button(LANG.get("menu-git-new-tag")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Git > New Tag");
        }
        if ui.button(LANG.get("menu-git-reset-head")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Git > Reset HEAD");
        }
        ui.separator(); // ------------------------------------------

        if ui.button(LANG.get("menu-git-show-log")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Git > Show Git Log");
        }
        ui.separator(); // ------------------------------------------
        if ui.button(LANG.get("menu-git-github")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Git > GitHub");
        }
    }

    pub fn menubar_help(&mut self, ui: &mut Ui) {
        ui.set_width(220.);

        if ui.button(LANG.get("menu-help-help")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Help > Help");
        }
        if ui.button(LANG.get("menu-help-getting-started")).clicked() {
            tracing::debug!(target: DB_LOGIC, "Help > Getting Started");
        }
        ui.separator(); // ------------------------------------------

        if ui.button(LANG.get("menu-help-submit-bug-report")).clicked() {
            self.state.open_link("https://github.com/TotalBS-Dev/BeatcraftEditor/issues");
            ui.close();
        }
        ui.separator(); // ------------------------------------------

        if ui.button(LANG.get("menu-help-about")).clicked() {
            *self.state.scene.write() = Scene::Settings(SettingsScene::About);
        }

    }

}
