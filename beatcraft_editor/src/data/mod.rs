use egui::{include_image, ImageSource};

pub mod history;
pub mod clipboard;
pub mod math_interpreter;
pub mod config;

/// The display name of the app
pub const APP_NAME: &str = "Beatcraft Editor";
/// The name of the package
pub const PKG_NAME: &str = env!("CARGO_PKG_NAME");
/// The App version as declared in Cargo.toml
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// The repository this code is in
pub const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

/// Main setup contexts
pub const DB_MAIN: &str = "main";
/// Data loading/saving, serde, configs, etc
pub const DB_DATA: &str = "data";
/// interpreter, math, etc
pub const DB_LOGIC: &str = "logic";
pub const DB_RENDER: &str = "render";
pub const DB_AUDIO: &str = "audio";
pub const DB_KEYMAP: &str = "keymap";
/// Undo/Redo
pub const DB_HISTORY: &str = "history";

pub const DEBUG_TARGETS: &[&str] = &[
    DB_MAIN,
    DB_DATA,
    DB_LOGIC,
    DB_RENDER,
    DB_AUDIO,
    DB_KEYMAP,
    DB_HISTORY,
];

pub const BUTTON_ROW_HEIGHT: f32 = 25.;


pub const CLOSE_X: ImageSource = include_image!("../assets/textures/svg/close_x.svg");