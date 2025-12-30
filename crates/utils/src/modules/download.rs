use std::cmp::min;

use futures_util::StreamExt as _;
use tokio::io::AsyncWriteExt as _;

use crate::prelude::*;

#[derive(Debug, Error)]
pub enum DownloadError {
    #[error("Failed to create download directory {path}")]
    CreateDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to extract filename from url")]
    FilenameMissing,
    #[error("Request failed")]
    Request(#[source] reqwest::Error),
    #[error("Failed to get content length")]
    ContentLengthMissing,
    #[error("Failed to create file {path}")]
    CreateFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to write download chunk to {path}")]
    WriteChunk {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

#[derive(Debug, Serialize, Clone, Type, Copy)]
pub struct DownloadProgress {
    pub downloaded: u64,
    pub total: u64,
    pub percentage: u64,
}

pub type DownloadResult<T> = Result<T, DownloadError>;

pub async fn from_url(url: &str, tx: &OptionalSender<DownloadProgress>) -> DownloadResult<PathBuf> {
    let temp_dir = std::env::temp_dir().join("UniPorter").join("Downloads");
    tokio::fs::create_dir_all(&temp_dir)
        .await
        .map_err(|source| DownloadError::CreateDir {
            path: temp_dir.clone(),
            source,
        })?;

    let url_path = url
        .split('/')
        .next_back()
        .ok_or(DownloadError::FilenameMissing)?;
    let file_path = temp_dir.join(url_path);

    let client = reqwest::Client::new();

    let res = client
        .get(url)
        .send()
        .await
        .map_err(DownloadError::Request)?;
    let total_size = res
        .content_length()
        .ok_or(DownloadError::ContentLengthMissing)?;

    let mut file = tokio::fs::File::create(&file_path)
        .await
        .map_err(|source| DownloadError::CreateFile {
            path: file_path.clone(),
            source,
        })?;
    let mut downloaded: u64 = 0;
    let mut stream = res.bytes_stream();

    while let Some(item) = stream.next().await {
        let chunk = item.map_err(DownloadError::Request)?;
        file.write_all(&chunk)
            .await
            .map_err(|source| DownloadError::WriteChunk {
                path: file_path.clone(),
                source,
            })?;
        let new = min(downloaded + (chunk.len() as u64), total_size);
        downloaded = new;

        let percentage = (downloaded / total_size) * 100;
        let progress = DownloadProgress {
            downloaded,
            total: total_size,
            percentage,
        };

        let _ = tx.send(progress).await;
    }

    Ok(file_path)
}
