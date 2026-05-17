use std::cmp::min;

use futures_util::StreamExt as _;
use tokio::io::AsyncWriteExt as _;

use crate::prelude::*;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub downloaded: u64,
    pub total: u64,
    pub percentage: u64,
}

pub async fn from_url(url: &str, tx: &OptionalSender<DownloadProgress>) -> Result<PathBuf> {
    let temp_dir = std::env::temp_dir().join("AppPorter").join("Downloads");
    tokio::fs::create_dir_all(&temp_dir)
        .await
        .with_context(|| format!("Failed to create download directory {}", temp_dir.display()))?;

    let url_path = url
        .split('/')
        .next_back()
        .context("Failed to extract filename from url")?;
    let file_path = temp_dir.join(url_path);

    let client = reqwest::Client::new();

    let res = client.get(url).send().await.context("Request failed")?;
    let total_size = res
        .content_length()
        .context("Failed to get content length")?;

    let mut file = tokio::fs::File::create(&file_path)
        .await
        .with_context(|| format!("Failed to create file {}", file_path.display()))?;
    let mut downloaded: u64 = 0;
    let mut stream = res.bytes_stream();

    while let Some(item) = stream.next().await {
        let chunk = item.context("Request failed")?;
        file.write_all(&chunk).await.with_context(|| {
            format!("Failed to write download chunk to {}", file_path.display())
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
