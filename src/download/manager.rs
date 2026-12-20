use std::fs;
use std::path::{Path, PathBuf};

use crate::download::filename::{file_name_for, validate_url};
use crate::download::http::HttpClient;
use crate::error::Result;
use crate::util::files::unique_path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadRequest {
    pub game_id: String,
    pub title: String,
    pub url: String,
    pub destination_dir: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadedFile {
    pub path: PathBuf,
    pub size: u64,
}

#[derive(Debug, Clone, Default)]
pub struct DownloadManager {
    client: HttpClient,
}

impl DownloadManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn download(&self, request: &DownloadRequest) -> Result<DownloadedFile> {
        validate_url(&request.url)?;
        fs::create_dir_all(&request.destination_dir)?;
        let file_name = file_name_for(&request.url, &request.title);
        let destination = unique_path(&request.destination_dir, &file_name);
        let temporary = temporary_path(&destination);
        if temporary.exists() {
            fs::remove_file(&temporary)?;
        }
        let result = self.client.download(&request.url, &temporary);
        match result {
            Ok(size) => {
                fs::rename(&temporary, &destination)?;
                Ok(DownloadedFile {
                    path: destination,
                    size,
                })
            }
            Err(error) => {
                let _ = fs::remove_file(&temporary);
                Err(error)
            }
        }
    }
}

fn temporary_path(destination: &Path) -> PathBuf {
    let file_name = destination
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("download");
    destination.with_file_name(format!(".{file_name}.part"))
}
