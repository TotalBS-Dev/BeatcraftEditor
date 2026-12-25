use keybinds::KeySeq;
use beatcraft_editor_proc::new_key;
use crate::editor::App;
use crate::keymaps::keybind::{keys, KeyAction};
use crate::keymaps::KeymapSystem;



impl App {
    /// Initializes a KeymapSystem with all keybinds registered.
    pub fn init_keymap_system() -> KeymapSystem {
        let mut system = KeymapSystem::default();

        macro_rules! register {
            ( $($key:path),*$(,)? ) => {
                $(system.register_keybind($key);)*
            };
        }

        register![
            Save,
            Undo, Redo,
            Cut, Copy, Paste,
            Delete, Deselect,


            camera::fly::Forward, camera::fly::Backward, camera::fly::Left,
            camera::fly::Right, camera::fly::Up, camera::fly::Down,


            toggle::RenderStyle, toggle::Grid,
            toggle::Vertices, toggle::Wireframe,


            mesh::CycleBackward, mesh::CycleForward, mesh::ToggleEditComponent,
            mesh::ToggleAssemblyView, mesh::AddRemoveTriangles, mesh::FlipTriangles,


            beatmap::TogglePlayback, beatmap::RotateGridLeft,
            beatmap::RotateGridRight, beatmap::PlaceObject,

            beatmap::tool::Note, beatmap::tool::Bomb, beatmap::tool::Obstacle,
            beatmap::tool::Chain, beatmap::tool::Arc, beatmap::tool::Text,

            beatmap::set::note_type::Left, beatmap::set::note_type::Right,
            beatmap::set::color::Default, beatmap::set::color::Rgba, beatmap::set::color::Gradient,

            beatmap::set::cut_dir::UpLeft,   beatmap::set::cut_dir::Up,   beatmap::set::cut_dir::UpRight,
            beatmap::set::cut_dir::Left,     beatmap::set::cut_dir::Dot,  beatmap::set::cut_dir::Right,
            beatmap::set::cut_dir::DownLeft, beatmap::set::cut_dir::Down, beatmap::set::cut_dir::DownRight,


            debug::ReloadGraphics, debug::ToggleDebugInfo,
        ];

        system
    }
}


new_key! { Save("save") }
impl KeyAction for Save {
    fn default_keys(&self) -> Vec<KeySeq> {
        keys!["Ctrl+s"]
    }
}

new_key! { Undo("undo") }
impl KeyAction for Undo {
    fn default_keys(&self) -> Vec<KeySeq> {
        keys!["Ctrl+z"]
    }
}

new_key! { Redo("redo") }
impl KeyAction for Redo {
    fn default_keys(&self) -> Vec<KeySeq> {
        keys!["Ctrl+Z", "Ctrl+y"]
    }
}

new_key! {
    /// Copies the selection into the clipboard.
    Copy("copy")
}
impl KeyAction for Copy {
    fn default_keys(&self) -> Vec<KeySeq> {
        keys!["Ctrl+c"]
    }
}

new_key! {
    /// Cuts the selection into the clipboard.
    Cut("cut")
}
impl KeyAction for Cut {
    fn default_keys(&self) -> Vec<KeySeq> {
        keys!["Ctrl+x"]
    }
}

new_key! {
    /// Pastes from the clipboard, overwriting any selection.
    Paste("paste")
}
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

pub mod camera {

    pub mod fly {
        use keybinds::KeySeq;
        use beatcraft_editor_proc::{new_key, when};
        use crate::keymaps::ContextCondition;
        use crate::keymaps::keybind::{keys, KeyAction};

        new_key! { Forward("camera-fly-forward") }
        impl KeyAction for Forward {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["w"]
            }
            fn condition(&self) -> ContextCondition {
                when!["hover-3d-region"]
            }
        }

        new_key! { Backward("camera-fly-backward") }
        impl KeyAction for Backward {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["s"]
            }
            fn condition(&self) -> ContextCondition {
                when!["hover-3d-region"]
            }
        }

        new_key! { Left("camera-fly-left") }
        impl KeyAction for Left {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["a"]
            }
            fn condition(&self) -> ContextCondition {
                when!["hover-3d-region"]
            }
        }

        new_key! { Right("camera-fly-right") }
        impl KeyAction for Right {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["d"]
            }
            fn condition(&self) -> ContextCondition {
                when!["hover-3d-region"]
            }
        }

        new_key! { Up("camera-fly-up") }
        impl KeyAction for Up {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["e"]
            }
            fn condition(&self) -> ContextCondition {
                when!["hover-3d-region"]
            }
        }

        new_key! { Down("camera-fly-down") }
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

    new_key! { RenderStyle("toggle-render-style") }
    impl KeyAction for RenderStyle {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["f"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor]
        }
    }

    new_key! { Grid("toggle-grid") }
    impl KeyAction for Grid {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["g"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor]
        }
    }

    new_key! { Vertices("toggle-vertices") }
    impl KeyAction for Vertices {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["v"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & mesh]
        }
    }

    new_key! { Wireframe("toggle-wireframe") }
    impl KeyAction for Wireframe {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["l"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & mesh]
        }
    }

}

pub mod mesh {
    use keybinds::KeySeq;
    use beatcraft_editor_proc::{new_key, when};
    use crate::keymaps::ContextCondition;
    use crate::keymaps::keybind::{keys, KeyAction};

    new_key! { CycleBackward("mesh-cycle-part-backward") }
    impl KeyAction for CycleBackward {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["Left"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & mesh & part]
        }
    }

    new_key! { CycleForward("mesh-cycle-part-forward") }
    impl KeyAction for CycleForward {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["Right"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & mesh & part]
        }
    }

    new_key! { ToggleEditComponent("mesh-toggle-edit-component") }
    impl KeyAction for ToggleEditComponent {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["Tab"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & mesh & (part | assembly)]
        }
    }

    new_key! { ToggleAssemblyView("mesh-toggle-assembly-view") }
    impl KeyAction for ToggleAssemblyView {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["i"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & mesh]
        }
    }

    new_key! { AddRemoveTriangles("mesh-add-remove-triangles") }
    impl KeyAction for AddRemoveTriangles {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["n"]
        }
        fn condition(&self) -> ContextCondition {
            when![editor & mesh & part]
        }
    }

    new_key! { FlipTriangles("mesh-flip-triangles") }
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

    new_key! { TogglePlayback("beatmap-toggle-playback") }
    impl KeyAction for TogglePlayback {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["Space"]
        }
        fn condition(&self) -> ContextCondition {
            when![beatmap]
        }
    }

    new_key! { RotateGridLeft("beatmap-rotate-grid-left") }
    impl KeyAction for RotateGridLeft {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["Left"]
        }
        fn condition(&self) -> ContextCondition {
            when![beatmap]
        }
    }

    new_key! { RotateGridRight("beatmap-rotate-grid-right") }
    impl KeyAction for RotateGridRight {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["Right"]
        }
        fn condition(&self) -> ContextCondition {
            when![beatmap]
        }
    }

    new_key! { PlaceObject("beatmap-place-object") }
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

        new_key! { Note("beatmap-tool-note") }
        impl KeyAction for Note {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["q"]
            }
            fn condition(&self) -> ContextCondition {
                when![editor & beatmap & "hover-tool-panel"]
            }
        }

        new_key! { Bomb("beatmap-tool-bomb") }
        impl KeyAction for Bomb {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["w"]
            }
            fn condition(&self) -> ContextCondition {
                when![editor & beatmap & "hover-tool-panel"]
            }
        }

        new_key! { Obstacle("beatmap-tool-obstacle") }
        impl KeyAction for Obstacle {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["e"]
            }
            fn condition(&self) -> ContextCondition {
                when![editor & beatmap & "hover-tool-panel"]
            }
        }

        new_key! { Chain("beatmap-tool-chain") }
        impl KeyAction for Chain {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["a"]
            }
            fn condition(&self) -> ContextCondition {
                when![editor & beatmap & "hover-tool-panel"]
            }
        }

        new_key! { Arc("beatmap-tool-arc") }
        impl KeyAction for Arc {
            fn default_keys(&self) -> Vec<KeySeq> {
                keys!["s"]
            }
            fn condition(&self) -> ContextCondition {
                when![editor & beatmap & "hover-tool-panel"]
            }
        }

        new_key! { Text("beatmap-tool-text") }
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

            new_key! { Left("beatmap-set-note-left") }
            impl KeyAction for Left {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["q"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-note-type"]
                }
            }

            new_key! { Right("beatmap-set-note-right") }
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

            new_key! { Default("beatmap-set-color-default") }
            impl KeyAction for Default {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["q"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-note-color"]
                }
            }

            new_key! { Rgba("beatmap-set-color-rgba") }
            impl KeyAction for Rgba {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["w"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-note-color"]
                }
            }

            new_key! { Gradient("beatmap-set-color-gradient") }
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

            new_key! { UpLeft("beatmap-set-cut-dir-ul") }
            impl KeyAction for UpLeft {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["q"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { Up("beatmap-set-cut-dir-u") }
            impl KeyAction for Up {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["w"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { UpRight("beatmap-set-cut-dir-ur") }
            impl KeyAction for UpRight {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["e"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { Left("beatmap-set-cut-dir-l") }
            impl KeyAction for Left {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["a"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { Dot("beatmap-set-cut-dir-dot") }
            impl KeyAction for Dot {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["s"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { Right("beatmap-set-cut-dir-r") }
            impl KeyAction for Right {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["d"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { DownLeft("beatmap-set-cut-dir-dl") }
            impl KeyAction for DownLeft {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["z"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { Down("beatmap-set-cut-dir-d") }
            impl KeyAction for Down {
                fn default_keys(&self) -> Vec<KeySeq> {
                    keys!["x"]
                }
                fn condition(&self) -> ContextCondition {
                    when![editor & beatmap & "hover-cut-dir"]
                }
            }

            new_key! { DownRight("beatmap-set-cut-dir-dr") }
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

    new_key! { ReloadGraphics("debug-reload-graphics") }
    impl KeyAction for ReloadGraphics {
        fn default_keys(&self) -> Vec<KeySeq> {
            keys!["Alt+r"]
        }
    }

    new_key! { ToggleDebugInfo("debug-toggle-info") }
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









