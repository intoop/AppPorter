use crate::prelude::*;
use futures_util::StreamExt;
use std::cmp::min;
use tokio::io::AsyncWriteExt;

#[command(async)]
#[specta]
pub(crate) async fn download_file(url: &str) -> Result<String> {
    let temp_dir = std::env::temp_dir().join("AppPorter").join("Downloads");
    fs::create_dir_all(&temp_dir).await?;

    let url_path = url
        .split('/')
        .next_back()
        .ok_or(err!("Failed to extract filename"))?;
    let file_path = temp_dir.join(url_path);
    let file_path_str = file_path.to_string_lossy().to_string();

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
    }

    Ok(file_path_str)
}
