pub mod scanner;
pub mod thread_vec;

use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AutoSyncBehavior {
    #[default]
    Off,
    Beatmaps,
    WipBeatmaps,
    Both,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct BeatmapLocations {
    /// The 'primary' beatmaps folder.
    /// 'primary' as in your preferred Beat Saber installation
    /// location's beatmaps folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beatmaps_folder: Option<PathBuf>,
    /// the 'primary' WIP beatmaps folder.
    /// 'primary' as in your preferred Beat Saber installation
    /// location's WIP beatmaps folder.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wip_beatmaps_folder: Option<PathBuf>,
    /// The path for the beatcraft editor's beatmaps folder.
    /// This is separate from beatmaps/WIP beatmaps since
    /// updates/re-installing the game can
    /// sometimes clear their beatmaps folders.
    ///
    /// BeatcraftEditor will never delete this folder, but will
    /// allow the user to delete maps
    /// inside it from the app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub editor_projects_folder: Option<PathBuf>,
    /// Where to store beatmaps downloaded from beatsaver.
    /// the path used is selected in priority:
    /// 1. This variable if set
    /// 2. `{editor_projects_folder}/beatsaver/` if set
    /// 3. your OS's user Downloads folder (will also give the
    /// user warnings since using Downloads
    ///     as storage can be at risk of accidental deletions.)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub beatsaver_downloads_folder: Option<PathBuf>,
    /// If the beatsaver cache resolves to your Downloads folder,
    /// this silences associated warnings.
    pub silence_downloads_folder_warning: bool,
    /// Extra folders to recursively scan for beatmaps.
    /// By default, the app scans only in:
    /// - The default Steam installation location
    /// - where BSManager stores beatmaps by default.
    /// - The user Desktop
    pub beatmap_scan_locations: Vec<PathBuf>,
    /// On save, when editing a project that exists as an actual
    /// beatcraft project, copy the current project to the
    /// Beatmaps/WIP Beatmaps folder for faster testing in-game.
    /// Exports the map using the most recent configuration used
    /// for the project.
    pub auto_sync: AutoSyncBehavior,
}




