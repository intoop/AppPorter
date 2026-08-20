use crate::prelude::*;
use appporter_shared::channel::optional_watch;
use futures_util::StreamExt as _;
use std::cmp::min;
use tokio::io::AsyncWriteExt as _;

#[derive(Debug, Clone, Copy, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub downloaded: u64,
    pub total: u64,
    pub percentage: u64,
}

#[tracing::instrument(skip(tx), err)]
pub async fn from_url(url: &str, tx: &optional_watch::Sender<DownloadProgress>) -> Result<PathBuf> {
    let temp_dir = std::env::temp_dir().join("AppPorter").join("Downloads");
    tokio::fs::create_dir_all(&temp_dir).await?;

    let url_path = url
        .split('/')
        .next_back()
        .ok_code(Error::UrlFileNameUnavailable)?;
    let file_path = temp_dir.join(url_path);

    let client = reqwest::Client::new();

    let res = client.get(url).send().await?;
    let total_size = res
        .content_length()
        .ok_code(Error::ContentLengthUnavailable)?;

    let mut file = tokio::fs::File::create(&file_path).await?;
    let mut downloaded: u64 = 0;
    let mut stream = res.bytes_stream();

    while let Some(item) = stream.next().await {
        let chunk = item?;
        file.write_all(&chunk).await?;
        let new = min(downloaded + (chunk.len() as u64), total_size);
        downloaded = new;

        let percentage = (downloaded / total_size) * 100;
        let progress = DownloadProgress {
            downloaded,
            total: total_size,
            percentage,
        };

        tx.send(progress);
    }

    Ok(file_path)
}
