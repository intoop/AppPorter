use crate::prelude::*;
use std::{
    io::{Read as _, Write as _},
    sync::LazyLock,
};

static CLIENT: LazyLock<Option<reqwest::blocking::Client>> =
    LazyLock::new(|| reqwest::blocking::Client::builder().build().ok());

#[derive(Debug, Clone, Copy)]
pub struct DownloadProgress {
    pub downloaded: u64,
    pub total: u64,
    pub percentage: u64,
}

#[tracing::instrument(skip(on_progress))]
pub fn from_url(url: &str, on_progress: impl Fn(DownloadProgress)) -> Result<PathBuf> {
    let temp_dir = std::env::temp_dir().join("AppPorter").join("Downloads");
    std::fs::create_dir_all(&temp_dir)?;

    let url_path = url
        .split('/')
        .next_back()
        .code(Error::UrlFileNameUnavailable)?;
    let file_path = temp_dir.join(url_path);

    let mut response = CLIENT
        .as_ref()
        .code(Error::Unknown)?
        .get(url)
        .send()?
        .error_for_status()?;
    let total = response
        .content_length()
        .code(Error::ContentLengthUnavailable)?;

    let mut file = std::fs::File::create(&file_path)?;
    let mut buf = vec![0u8; 64 * 1024];
    let mut downloaded = 0u64;

    loop {
        let n = response.read(&mut buf)?;
        if n == 0 {
            break;
        }
        file.write_all(&buf[..n])?;
        downloaded = downloaded.saturating_add(n as u64).min(total);

        on_progress(DownloadProgress {
            downloaded,
            total,
            percentage: if total > 0 {
                downloaded * 100 / total
            } else {
                100
            },
        });
    }

    Ok(file_path)
}
