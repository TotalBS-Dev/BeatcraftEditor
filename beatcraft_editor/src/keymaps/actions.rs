use keybinds::{KeySeq, Mods};
use beatcraft_editor_proc::new_key;
use crate::editor::{App, AppState};
use crate::keymaps::keybind::{keys, KeyAction, KeyRegistration};
use crate::keymaps::KeymapSystem;


impl App {
    /// Initializes a KeymapSystem with all keybinds registered.
    pub fn init_keymap_system() -> KeymapSystem {
        let mut system = KeymapSystem::default();

        system.exclusive(&["mesh", "beatmap"]);
        system.exclusive(&["part", "assembly", "view"]);
        system.exclusive(&[
            "hover-tool-panel",
            "hover-note-type",
            "hover-note-color",
            "hover-cut-dir",
            "hover-place-grid",
        ]);
        system.exclusive(&[
            "hover-tool-panel",
            "hover-note-type",
            "hover-note-color",
            "hover-cut-dir",
            "hover-3d-region",
        ]);

        for key in inventory::iter::<KeyRegistration> {
            (key.register)(&mut system);
        }

        system
    }
}


new_key! { Save("save") settings("general", "general", 0) }
impl KeyAction for Save {
    fn default_keys(&self) -> Vec<KeySeq> {
        keys!["Ctrl+s"]
    }
}

new_key! { Undo("undo") settings("general", "general", 1) }
impl KeyAction for Undo {
    fn default_keys(&self) -> Vec<KeySeq> {
        keys!["Ctrl+z"]
    }
}

new_key! { Redo("redo") settings("general", "general", 2) }
impl KeyAction for Redo {
    fn default_keys(&self) -> Vec<KeySeq> {
        keys!["Ctrl+Z", "Ctrl+y"]
    }
}

new_key! { Copy("copy") settings("general", "general", 3) }
impl KeyAction for Copy {
    fn default_keys(&self) -> Vec<KeySeq> {
        keys!["Ctrl+c"]
    }
}

new_key! { Cut("cut") settings("general", "general", 4) }
impl KeyAction for Cut {
    fn default_keys(&self) -> Vec<KeySeq> {
        keys!["Ctrl+x"]
    }
}

new_key! { Paste("paste") settings("general", "general", 5) }
impl KeyAction for Paste {
    fn default_keys(&self) -> Vec<KeySeq> {
        keys!["Ctrl+v"]
    }
}

new_key! { Delete("delete") }
impl KeyAction for Delete {
    fn is_hidden(&self) -> bool { true }
    fn default_keys(&self) -> Vec<KeySeq> {
        keys!["Delete", "Backspace"]
    }
}

new_key! { Deselect("deselect") }
impl KeyAction for Deselect {
    fn is_hidden(&self) -> bool { true }
    fn default_keys(&self) -> Vec<KeySeq> {
        keys!["Esc"]
    }
}

new_key! { SelectAll("select-all") settings("general", "general", 6) }
impl KeyAction for SelectAll {
    fn default_keys(&self) -> Vec<KeySeq> {
        keys!["Ctrl+a"]
    }
}

pub mod camera {

    pub mod fly {
        use keybinds::KeySeq;
        use beatcraft_editor_proc::{new_key, when};
        use crate::keymaps::ContextCondition;
        use crate::keymaps::keybind::{keys, KeyAction};

        new_key! { Forward("camera-fly-forward") settings("general", "camera", 0) }
        impl KeyAction for Forward {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["w"]
            }
            fn condition(&self) -> ContextCondition {
                when!["hover-3d-region"]
            }
        }

        new_key! { Backward("camera-fly-backward") settings("general", "camera", 1) }
        impl KeyAction for Backward {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["s"]
            }
            fn condition(&self) -> ContextCondition {
                when!["hover-3d-region"]
            }
        }

        new_key! { Left("camera-fly-left") settings("general", "camera", 2) }
        impl KeyAction for Left {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["a"]
            }
            fn condition(&self) -> ContextCondition {
                when!["hover-3d-region"]
            }
        }

        new_key! { Right("camera-fly-right") settings("general", "camera", 3) }
        impl KeyAction for Right {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["d"]
            }
            fn condition(&self) -> ContextCondition {
                when!["hover-3d-region"]
            }
        }

        new_key! { Up("camera-fly-up") settings("general", "camera", 4) }
        impl KeyAction for Up {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["e"]
            }
            fn condition(&self) -> ContextCondition {
                when!["hover-3d-region"]
            }
        }

        new_key! { Down("camera-fly-down") settings("general", "camera", 5) }
        impl KeyAction for Down {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["q"]
            }
            fn condition(&self) -> ContextCondition {
                when!["hover-3d-region"]
            }
        }

    }

}

pub mod toggle {
    use keybinds::KeySeq;
    use beatcraft_editor_proc::{new_key, when};
    use crate::keymaps::ContextCondition;
    use crate::keymaps::keybind::{keys, KeyAction};

    new_key! { RenderStyle("toggle-render-style") settings("general", "visuals", 0) }
    impl KeyAction for RenderStyle {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["f"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor]
        }
    }

    new_key! { Grid("toggle-grid") settings("general", "visuals", 1) }
    impl KeyAction for Grid {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["g"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor]
        }
    }

    new_key! { Vertices("toggle-vertices") settings("mesh", "visuals", 0) }
    impl KeyAction for Vertices {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["v"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & mesh]
        }
    }

    new_key! { Wireframe("toggle-wireframe") settings("mesh", "visuals", 1) }
    impl KeyAction for Wireframe {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["l"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & mesh]
        }
    }

}

new_key! { Screenshot("screenshot") settings("general", "visuals", 2) }
impl KeyAction for Screenshot {
    fn default_keys(&self) -> Vec<KeySeq> {
        keys!["F2"]
    }

    fn on_press(&self, _mods: Mods, app_state: &AppState) {
        app_state.take_screenshot();
    }
}

pub mod mesh {
    use keybinds::KeySeq;
    use beatcraft_editor_proc::{new_key, when};
    use crate::keymaps::ContextCondition;
    use crate::keymaps::keybind::{keys, KeyAction};

    new_key! { CycleBackward("mesh-cycle-part-backward") settings("mesh", "parts", 0) }
    impl KeyAction for CycleBackward {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["Left"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & mesh & part]
        }
    }

    new_key! { CycleForward("mesh-cycle-part-forward") settings("mesh", "parts", 1) }
    impl KeyAction for CycleForward {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["Right"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & mesh & part]
        }
    }

    new_key! { ToggleEditComponent("mesh-toggle-edit-component") settings("mesh", "parts", 2) }
    impl KeyAction for ToggleEditComponent {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["Tab"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & mesh & (part | assembly)]
        }
    }

    new_key! { ToggleAssemblyView("mesh-toggle-assembly-view") settings("mesh", "parts", 3) }
    impl KeyAction for ToggleAssemblyView {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["i"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & mesh]
        }
    }

    new_key! { AddRemoveTriangles("mesh-add-remove-triangles") settings("mesh", "geometry", 0) }
    impl KeyAction for AddRemoveTriangles {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["n"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & mesh & part]
        }
    }

    new_key! { FlipTriangles("mesh-flip-triangles") settings("mesh", "geometry", 1) }
    impl KeyAction for FlipTriangles {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["r"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & mesh & part]
        }
    }

}

pub mod beatmap {
    use keybinds::KeySeq;
    use beatcraft_editor_proc::{new_key, when};
    use crate::keymaps::ContextCondition;
    use crate::keymaps::keybind::{keys, KeyAction};

    new_key! { TogglePlayback("beatmap-toggle-playback") settings("beatmap", "playback", 0) }
    impl KeyAction for TogglePlayback {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["Space"]
        }
        fn condition(&self) -> ContextCondition {
            when![beatmap]
        }
    }

    new_key! { RotateGridLeft("beatmap-rotate-grid-left") settings("beatmap", "placement", 0) }
    impl KeyAction for RotateGridLeft {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["Left"]
        }
        fn condition(&self) -> ContextCondition {
            when![beatmap]
        }
    }

    new_key! { RotateGridRight("beatmap-rotate-grid-right") settings("beatmap", "placement", 1) }
    impl KeyAction for RotateGridRight {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["Right"]
        }
        fn condition(&self) -> ContextCondition {
            when![beatmap]
        }
    }

    new_key! { PlaceObject("beatmap-place-object") settings("beatmap", "placement", 2) }
    impl KeyAction for PlaceObject {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["MouseLeft"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & beatmap & "hover-place-grid"]
        }
    }

    pub mod tool {
        use keybinds::KeySeq;
        use beatcraft_editor_proc::{new_key, when};
        use crate::keymaps::ContextCondition;
        use crate::keymaps::keybind::{keys, KeyAction};

        new_key! { Note("beatmap-tool-note") settings("beatmap", "tools", 0) }
        impl KeyAction for Note {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["q"]
            }
            fn condition(&self) -> ContextCondition {
                when![editor & beatmap & "hover-tool-panel"]
            }
        }

        new_key! { Bomb("beatmap-tool-bomb") settings("beatmap", "tools", 1) }
        impl KeyAction for Bomb {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["w"]
            }
            fn condition(&self) -> ContextCondition {
                when![editor & beatmap & "hover-tool-panel"]
            }
        }

        new_key! { Obstacle("beatmap-tool-obstacle") settings("beatmap", "tools", 2) }
        impl KeyAction for Obstacle {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["e"]
            }
            fn condition(&self) -> ContextCondition {
                when![editor & beatmap & "hover-tool-panel"]
            }
        }

        new_key! { Chain("beatmap-tool-chain") settings("beatmap", "tools", 3) }
        impl KeyAction for Chain {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["a"]
            }
            fn condition(&self) -> ContextCondition {
                when![editor & beatmap & "hover-tool-panel"]
            }
        }

        new_key! { Arc("beatmap-tool-arc") settings("beatmap", "tools", 4) }
        impl KeyAction for Arc {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["s"]
            }
            fn condition(&self) -> ContextCondition {
                when![editor & beatmap & "hover-tool-panel"]
            }
        }

        new_key! { Text("beatmap-tool-text") settings("beatmap", "tools", 5) }
        impl KeyAction for Text {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["d"]
            }
            fn condition(&self) -> ContextCondition {
                when![editor & beatmap & "hover-tool-panel"]
            }
        }

    }

    pub mod set {
        pub mod note_type {
            use keybinds::KeySeq;
            use beatcraft_editor_proc::{new_key, when};
            use crate::keymaps::ContextCondition;
            use crate::keymaps::keybind::{keys, KeyAction};

            new_key! { Left("beatmap-set-note-left") settings("beatmap", "note-type", 0) }
            impl KeyAction for Left {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["q"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-note-type"]
                }
            }

            new_key! { Right("beatmap-set-note-right") settings("beatmap", "note-type", 1) }
            impl KeyAction for Right {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["e"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-note-type"]
                }
            }
        }

        pub mod color {
            use keybinds::KeySeq;
            use beatcraft_editor_proc::{new_key, when};
            use crate::keymaps::ContextCondition;
            use crate::keymaps::keybind::{keys, KeyAction};

            new_key! { Default("beatmap-set-color-default") settings("beatmap", "note-color", 0) }
            impl KeyAction for Default {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["q"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-note-color"]
                }
            }

            new_key! { Rgba("beatmap-set-color-rgba") settings("beatmap", "note-color", 1) }
            impl KeyAction for Rgba {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["w"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-note-color"]
                }
            }

            new_key! { Gradient("beatmap-set-color-gradient") settings("beatmap", "note-color", 2) }
            impl KeyAction for Gradient {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["e"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-note-color"]
                }
            }
        }

        pub mod cut_dir {
            use keybinds::KeySeq;
            use beatcraft_editor_proc::{new_key, when};
            use crate::keymaps::ContextCondition;
            use crate::keymaps::keybind::{keys, KeyAction};

            new_key! { UpLeft("beatmap-set-cut-dir-ul") settings("beatmap", "cut-direction", 0) }
            impl KeyAction for UpLeft {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["q"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { Up("beatmap-set-cut-dir-u") settings("beatmap", "cut-direction", 1) }
            impl KeyAction for Up {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["w"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { UpRight("beatmap-set-cut-dir-ur") settings("beatmap", "cut-direction", 2) }
            impl KeyAction for UpRight {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["e"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { Left("beatmap-set-cut-dir-l") settings("beatmap", "cut-direction", 3) }
            impl KeyAction for Left {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["a"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { Dot("beatmap-set-cut-dir-dot") settings("beatmap", "cut-direction", 4) }
            impl KeyAction for Dot {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["s"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { Right("beatmap-set-cut-dir-r") settings("beatmap", "cut-direction", 5) }
            impl KeyAction for Right {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["d"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { DownLeft("beatmap-set-cut-dir-dl") settings("beatmap", "cut-direction", 6) }
            impl KeyAction for DownLeft {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["z"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { Down("beatmap-set-cut-dir-d") settings("beatmap", "cut-direction", 7) }
            impl KeyAction for Down {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["x"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { DownRight("beatmap-set-cut-dir-dr") settings("beatmap", "cut-direction", 8) }
            impl KeyAction for DownRight {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["c"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }
        }
    }

}

pub mod debug {
    use keybinds::{KeySeq, Mods};
    use beatcraft_editor_proc::new_key;
    use crate::editor::AppState;
    use crate::keymaps::keybind::{keys, KeyAction};

    new_key! { ReloadGraphics("debug-reload-graphics") settings("debug", "visuals", 0) }
    impl KeyAction for ReloadGraphics {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["Alt+r"]
        }
    }

    new_key! { ToggleDebugInfo("debug-toggle-info") settings("debug", "general", 0) }
    impl KeyAction for ToggleDebugInfo {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["F3"]
        }
        fn on_press(&self, _mods: Mods, app_state: &AppState) {
            let mut db = app_state.debug.write();
            db.show_info = !db.show_info;
        }
    }

}









