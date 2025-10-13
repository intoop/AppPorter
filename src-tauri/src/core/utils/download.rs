use crate::prelude::*;
use futures_util::StreamExt;
use std::cmp::min;
use tauri::Emitter;
use tokio::io::AsyncWriteExt;

#[derive(Debug, Serialize, Clone, Type)]
pub(crate) struct DownloadProgress {
    pub(crate) downloaded: u64,
    pub(crate) total: u64,
    pub(crate) percentage: f64,
}

#[command(async)]
#[specta]
pub(crate) async fn download_file(url: &str, app_handle: AppHandle) -> Result<PathBuf> {
    let temp_dir = std::env::temp_dir().join("AppPorter").join("Downloads");
    fs::create_dir_all(&temp_dir).await?;

    let url_path = url
        .split('/')
        .next_back()
        .ok_or(err!("Failed to extract filename"))?;
    let file_path = temp_dir.join(url_path);

    let client = reqwest::Client::new();

    let res = client.get(url).send().await?;
    let total_size = res
        .content_length()
        .ok_or(err!("Failed to get content length"))?;

    let mut file = fs::File::create(&file_path).await?;
    let mut downloaded: u64 = 0;
    let mut stream = res.bytes_stream();

    while let Some(item) = stream.next().await {
        let chunk = item?;
        file.write_all(&chunk).await?;
        let new = min(downloaded + (chunk.len() as u64), total_size);
        downloaded = new;

        let percentage = (downloaded as f64 / total_size as f64) * 100.0;
        let progress = DownloadProgress {
            downloaded,
            total: total_size,
            percentage,
        };

        let _ = app_handle.emit("download-progress", progress);
    }

    Ok(file_path)
}
