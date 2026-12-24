use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{fs, thread};
use std::fs::File;
use bs_mapping_data::{InfoFile, InfoVersion, MapCharacteristic, MapDifficulty};
use dua_core::{Entry, MultiWalk, Options, Order};
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::TrackType;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use crate::beatmap::manager::thread_vec::{PushVec, ThreadVec};

pub const DB_SCAN: &str = "Data";

pub struct BeatmapScanData {
    /// The map's folder path
    pub folder: PathBuf,
    /// Can technically be an empty string in the json
    pub cover_image: Option<PathBuf>,
    /// The name of the map
    pub info_version: InfoVersion,
    pub title: String,
    pub subtitle: String,
    pub author: String,
    pub mappers: Vec<String>,
    pub lighters: Vec<String>,
    pub song_duration_seconds: f32,
    pub bpm: f32,
    pub sets: Vec<BeatmapSetScanData>,
}

pub struct BeatmapSetScanData {
    pub set: MapCharacteristic,
    pub diffs: Vec<MapDifficulty>,
}

pub struct Scanner {
    scan_locations: Vec<PathBuf>,
    results: Arc<ThreadVec<BeatmapScanData, PushVec>>,
    errors: Arc<ThreadVec<ScanError, PushVec>>,
}

#[derive(thiserror::Error, Debug)]
pub enum ScanError {
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Dua(#[from] dua_core::Error),
    #[error(transparent)]
    Serde(#[from] serde_json::Error),
    #[error("Symlink found ({symlink_path}), consider adding it's target to the scan list: '{target_path}'")]
    Symlink {
        symlink_path: PathBuf,
        target_path: PathBuf,
    },
    #[error(transparent)]
    Audio(#[from] symphonia::core::errors::Error),
    #[error("Scan Error: {0}")]
    Str(&'static str),
}

impl From<&'static str> for ScanError {
    fn from(value: &'static str) -> Self {
        Self::Str(value)
    }
}

impl Scanner {
    pub fn new(scan_locations: Vec<PathBuf>) -> Self {
        Self {
            scan_locations,
            results: Default::default(),
            errors: Default::default(),
        }
    }

    /// canonicalizes and dedupes the scan locations so no duplicate entries
    /// can appear, and then starts scanning in parallel.
    /// This function returns after the scan threads have just started.
    pub fn start_scan(&self) {

        let mut resolved = self.scan_locations
            .iter()
            .filter_map(|root| {
                match root.canonicalize() {
                    Ok(path) => Some(path),
                    Err(e) => {
                        self.errors.insert_next(e.into());
                        None
                    }
                }
            })
            .collect::<Vec<_>>();

        resolved.sort();
        let mut roots = Vec::new();
        for path in resolved {
            if !roots.iter().any(|r| path.starts_with(r)) {
                roots.push(path);
            }
        }
        let results = Arc::clone(&self.results);
        let errors = Arc::clone(&self.errors);

        thread::spawn(move || {
            let threads = thread::available_parallelism()
                .map_or(3, |n| (n.get()-1).max(1));


            let mut walk = MultiWalk::prepare(
                threads,
                Order::Completion,
                Options::default().skip_metadata(),
            )
                .visit_batches(move |_worker, _root, batch| {
                    for entry in batch {
                        match entry {
                            Ok(entry) => Self::collect(&entry, &*results, &*errors),
                            Err(err) => {
                                tracing::error!(target: DB_SCAN, ?err, "Walk error");
                                errors.insert_next(ScanError::Dua(err));
                            }
                        }
                    }
                })
                .start_paths(
                    roots.into_iter().enumerate(),
                    |_, _| true
                );
        });

    }

    fn collect(
        entry: &Entry,
        results: &ThreadVec<BeatmapScanData, PushVec>,
        errors: &ThreadVec<ScanError, PushVec>,
    ) {
        if entry.file_type.is_symlink() {
            let symlink_path = entry.path();
            let target_path = match symlink_path.canonicalize() {
                Ok(p) => p,
                Err(err) => {
                    errors.insert_next(err.into());
                    return;
                }
            };
            errors.insert_next(ScanError::Symlink {
                symlink_path,
                target_path,
            });
        } else if entry.file_type.is_file()
            && entry.file_name.eq_ignore_ascii_case("info.dat")
        {
            let path = entry.path();
            let Some(map_folder) = path.parent() else {
                tracing::warn!(target: DB_SCAN, "If you reach this then things on your pc are probably very broken");
                return;
            };
            let Ok(contents) = fs::read_to_string(&path) else {
                return;
            };
            let scan = match serde_json::from_str::<InfoFile>(&contents) {
                Err(err) => {
                    errors.insert_next(err.into());
                    return;
                },
                Ok(info) => match info {
                    InfoFile::V2(v2) => {

                        let cover_image = if v2.cover_image_filename.is_empty() {
                            None
                        } else {
                            Some(map_folder.join(v2.cover_image_filename))
                        };

                        let audio_file = match map_folder.join(v2.song_filename).canonicalize() {
                            Err(err) => {
                                errors.insert_next(err.into());
                                return;
                            }
                            Ok(f) => {
                                if f.starts_with(map_folder) {
                                    f
                                } else {
                                    return;
                                }
                            }
                        };

                        let song_duration_seconds = match Self::get_audio_length(&audio_file) {
                            Err(err) => {
                                errors.insert_next(err);
                                return;
                            }
                            Ok(d) => d,
                        };

                        let sets = v2.difficulty_beatmap_sets.into_iter()
                            .map(|set| {
                                BeatmapSetScanData {
                                    set: set.beatmap_characteristic_name,
                                    diffs: set.difficulty_beatmaps
                                        .into_iter()
                                        .map(|d| d.difficulty)
                                        .collect()
                                }
                            })
                            .collect();

                        BeatmapScanData {
                            folder: map_folder.to_path_buf(),
                            cover_image,
                            info_version: v2.version,
                            title: v2.song_name,
                            subtitle: v2.song_sub_name,
                            author: v2.song_author_name,
                            mappers: v2.level_author_name.split(",").map(|a| a.trim().to_string()).collect(),
                            lighters: Vec::new(),
                            song_duration_seconds,
                            bpm: v2.bpm,
                            sets,
                        }
                    },
                    InfoFile::V4(v4) => {
                        let cover_image = if v4.cover_image_filename.is_empty() {
                            None
                        } else {
                            Some(map_folder.join(v4.cover_image_filename))
                        };

                        let audio_file = match map_folder.join(v4.audio.song_filename).canonicalize() {
                            Err(err) => {
                                errors.insert_next(err.into());
                                return;
                            }
                            Ok(f) => {
                                if f.starts_with(map_folder) {
                                    f
                                } else {
                                    return;
                                }
                            }
                        };

                        let song_duration_seconds = match Self::get_audio_length(&audio_file) {
                            Err(err) => {
                                errors.insert_next(err);
                                return;
                            }
                            Ok(d) => d,
                        };

                        let mut mappers = Vec::new();
                        let mut lighters = Vec::new();
                        let mut sets: Vec<BeatmapSetScanData> = Vec::new();

                        for diff in v4.difficulty_beatmaps {
                            let set = match sets.iter().enumerate().find_map(|(i, s)| (s.set == diff.characteristic).then_some(i)) {
                                Some(idx) => &mut sets[idx],
                                None => {
                                    sets.push(BeatmapSetScanData {
                                        set: diff.characteristic,
                                        diffs: Default::default(),
                                    });
                                    sets.last_mut().unwrap()
                                }
                            };
                            if !set.diffs.contains(&diff.difficulty) {
                                set.diffs.push(diff.difficulty);
                                set.diffs.sort_by_key(MapDifficulty::sort_order);
                            }
                            for mapper in diff.beatmap_authors.mappers {
                                if !mappers.contains(&mapper) {
                                    mappers.push(mapper);
                                }
                            }
                            for lighter in diff.beatmap_authors.lighters {
                                if !lighters.contains(&lighter) {
                                    lighters.push(lighter);
                                }
                            }
                        }

                        BeatmapScanData {
                            folder: map_folder.to_path_buf(),
                            cover_image,
                            info_version: v4.version,
                            title: v4.song.title,
                            subtitle: v4.song.sub_title,
                            author: v4.song.author,
                            mappers,
                            lighters,
                            song_duration_seconds,
                            bpm: v4.audio.bpm,
                            sets,
                        }
                    }
                }
            };

            results.insert_next(scan);
        }
    }

    fn get_audio_length(audio_file: &Path) -> Result<f32, ScanError> {

        let hint_str;
        let mut hint = Hint::new();
        if let Some(ext) = audio_file.extension() {
            hint_str = ext.to_string_lossy();
            hint.with_extension(&hint_str);
        }

        let file = File::open(audio_file)?;

        let mss = MediaSourceStream::new(Box::new(file), Default::default());
        let format = symphonia::default::get_probe()
            .probe(
                &hint,
                mss,
                Default::default(),
                Default::default(),
            )?;

        let track = format.default_track(TrackType::Audio).ok_or("No audio track")?;
        let base = track.time_base.ok_or("No time base")?;
        let duration = track.duration.ok_or("No duration")?;

        let duration = base.calc_duration_saturating(duration);

        Ok(duration.as_secs_f64() as f32)

    }

}
