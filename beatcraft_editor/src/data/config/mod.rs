use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::str::FromStr;
use beatsaver_api::BeatSaverAPI;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::data::DB_MAIN;
use crate::editor::fonts::UiFont;
use crate::editor::language::Language;

#[derive(thiserror::Error, Debug)]
pub enum AppDataError {
    #[error("Missing Data Directory")]
    MissingDataDirectory,
    #[error("IO Error: {0}")]
    IOError(#[from] std::io::Error),
    #[error("serde Error: {0}")]
    SerdeError(#[from] serde_json::Error),
}

pub fn get_old_data_folder() -> Option<PathBuf> {
    dirs::data_local_dir().map(|dir| dir.join("beatcraftmesheditor"))
}

pub fn get_data_folder() -> Option<PathBuf> {
    dirs::data_local_dir().map(|dir| dir.join("beatcrafteditor"))
}

pub fn get_data_file() -> Option<PathBuf> {
    get_data_folder().map(|dir| dir.join("data.json"))
}


pub fn load_app_data() -> Result<AppData, AppDataError> {
    if let Some(old) = get_old_data_folder()
        && old.exists()
    {
        let new = get_data_folder().ok_or(AppDataError::MissingDataDirectory)?;
        fs::rename(old, new)?;
    }

    let path = get_data_file().ok_or(AppDataError::MissingDataDirectory)?;
    if path.exists() {
        let json = fs::read_to_string(&path)?;
        let data: AppData = serde_json::from_str(&json)?;
        Ok(data)
    } else {
        Ok(Default::default())
    }
}

pub fn save_app_data(data: &AppData) -> Result<(), AppDataError> {
    let path = get_data_file().ok_or(AppDataError::MissingDataDirectory)?;
    let s = serde_json::to_string(data)?;
    let _ = fs::create_dir_all(path.parent().unwrap());
    fs::write(path, &s)?;
    Ok(())
}


#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub enum YtDlpCommand {
    #[default]
    Unset,
    Python {
        python: String,
        yt_dlp: PathBuf,
    },
    Exe(PathBuf),
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct YtDlpBackendData {
    // python ./yt-dlp "<url>" -f 'ba[acodec*=vorbis]/ba/b' -x --audio-format ogg
    command: YtDlpCommand,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct AudioDownloaderBackendData {
    pub yt_dlp: YtDlpBackendData,
}

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize)]
pub enum AudioDownloaderBackend {
    #[default]
    YtDlp,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct KeymapData {
    pub maps: HashMap<String, Vec<String>>,
    pub timeout: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ProjectKind {
    EnvironmentMesh,
    SaberMesh,
    NoteMesh,
    Beatmap,
    Lightshow,
}

impl FromStr for ProjectKind {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "EnvironmentMesh" => Self::EnvironmentMesh,
            "SaberMesh" => Self::SaberMesh,
            "NoteMesh" => Self::NoteMesh,
            "Beatmap" => Self::Beatmap,
            "Lightshow" => Self::Lightshow,
            _ => return Err(())
        })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecentProject {
    pub modified: DateTime<Utc>,
    pub path: PathBuf,
    pub kind: ProjectKind,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct AppData {
    pub recent_projects: Vec<RecentProject>,
    pub audio_volume: f32,
    pub keymaps: KeymapData,
    pub locale: Language,
    pub audio_download_backend_data: AudioDownloaderBackendData,
    pub selected_audio_download_backend: AudioDownloaderBackend,

    pub beatsaver_api: BeatSaverAPI,
    pub font: UiFont,
    pub menu_backdrop: bool,

    #[serde(flatten)]
    pub catch_all: Option<serde_json::Map<String, Value>>,
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            recent_projects: Vec::new(),
            audio_volume: 0.5,
            keymaps: Default::default(),
            locale: Language::EnUS,
            audio_download_backend_data: Default::default(),
            selected_audio_download_backend: Default::default(),
            beatsaver_api: Default::default(),
            font: UiFont::Monocraft,
            menu_backdrop: true,
            catch_all: None,
        }
    }
}

impl AppData {
    /// Converts the old `recents` array into the new `recent_projects` array
    pub fn update(&mut self) {
        if let Some(old) = &mut self.catch_all {
            if let Some(Value::Array(recents)) = old.get("recents") {
                tracing::debug!(target: DB_MAIN, "Updating old recents list to new format");
                for val in recents {
                    let Some(Value::Number(modified)) = val.get("modified") else {
                        continue;
                    };
                    let Some(Value::String(path)) = val.get("path") else {
                        continue;
                    };
                    let Some(Value::String(kind)) = val.get("kind") else {
                        continue;
                    };
                    let Some(timestamp) = modified.as_i64() else {
                        continue;
                    };
                    let Some(modified) = DateTime::from_timestamp(timestamp, 0) else {
                        continue;
                    };
                    let Ok(kind) = kind.parse() else {
                        tracing::debug!(target: DB_MAIN, "Failed to parse project kind");
                        continue;
                    };
                    let path = PathBuf::from(path);

                    tracing::debug!(target: DB_MAIN, ?modified, ?path, ?kind, "Updated project");
                    self.recent_projects.push(RecentProject {
                        modified,
                        path,
                        kind,
                    })
                }

                old.remove("recents");
            }
        }
    }
}
