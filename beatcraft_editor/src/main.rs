use std::path::PathBuf;
use clap::Parser;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::{fmt, EnvFilter, Layer};
use tracing_subscriber::prelude::*;
use crate::editor::App;
use crate::data::{APP_NAME, DB_MAIN, DEBUG_TARGETS};

pub mod editor;
pub mod data;
pub mod keymaps;
pub mod render;
pub mod widgets;
pub mod scenes;
pub mod beatmap;

#[derive(clap::Parser)]
#[command(name = "Beatcraft Editor", version)]
/// The Beatcraft general mesh editor and Beat Saber mapping tool
///
/// This tool is for editing all Beatcraft mesh types.
/// It additionally has tools for general Beat Saber
/// mapping.
/// Will eventually also have support for Noodle and Chroma
struct Cli {
    path: Option<PathBuf>,
    #[arg(short, long)]
    debug: bool,
    #[arg(name = "log-file")]
    log_file: Option<PathBuf>,
}

fn build_env_filter(debug: bool) -> EnvFilter {
    let mut filter = if debug {
        let mut filter = EnvFilter::new("off")
            .add_directive("egui_glow=warn".parse().unwrap())
            .add_directive("egui=warn".parse().unwrap())
            .add_directive("beatcraft_editor=debug".parse().unwrap());
        for target in DEBUG_TARGETS {
            filter = filter.add_directive(format!("{target}=debug").parse().unwrap());
        }

        filter
    } else {
        EnvFilter::new("info")
    };

    if let Ok(env_value) = std::env::var("BEATCRAFT_LOG") {
        for directive in env_value.split(',').filter(|s| !s.trim().is_empty()) {
            match directive.parse() {
                Ok(d) => filter = filter.add_directive(d),
                Err(e) => eprintln!("Ignoring invalid BEATCRAFT_LOG directive '{directive}': {e}"),
            }
        }
    }

    filter
}

pub fn init_logger(debug: bool, log_file: Option<PathBuf>) -> Option<WorkerGuard> {
    let stdout_layer = fmt::layer().with_filter(build_env_filter(debug));

    let (file_layer, guard) = match log_file {
        Some(path) => match std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
        {
            Ok(file) => {
                let (non_blocking, guard) = tracing_appender::non_blocking(file);
                let layer = fmt::layer()
                    .with_ansi(false) // no color codes in the file
                    .with_writer(non_blocking)
                    .with_filter(build_env_filter(debug));
                (Some(layer), Some(guard))
            }
            Err(e) => {
                eprintln!("Failed to open log file {}: {e}", path.display());
                (None, None)
            }
        },
        None => (None, None),
    };

    tracing_subscriber::registry()
        .with(stdout_layer)
        .with(file_layer)
        .init();

    if debug {
        tracing::debug!(target: DB_MAIN, "Enabled debug logging");
    }

    guard
}

pub fn main() -> Result<(), eframe::Error> {
    let Cli {
        path,
        debug,
        log_file,
    } = Cli::parse();

    let _guard = init_logger(debug, log_file);

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id(APP_NAME)
            .with_title(APP_NAME)
            .with_inner_size([1440., 860.]),
        multisampling: 4,
        depth_buffer: 24,
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, path)))),
    )
}
