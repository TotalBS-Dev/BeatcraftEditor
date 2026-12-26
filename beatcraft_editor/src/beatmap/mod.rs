use crate::data::config::{AudioDownloaderBackend, AudioDownloaderBackendData};

pub struct AudioDownloadData {
    pub backend: AudioDownloaderBackend,
    pub data: AudioDownloaderBackendData,
}
