use std::{env, os::windows::process::CommandExt as _, process::Stdio};

use tokio::{io::AsyncReadExt, process::Command};

use crate::prelude::*;

#[derive(Debug, Error)]
pub enum ArchiveError {
    #[error("Failed to locate current executable path")]
    CurrentExe(#[source] std::io::Error),
    #[error("Failed to get executable directory")]
    MissingExeDirectory,
    #[error("Failed to read metadata for {path}")]
    Metadata {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to write embedded 7-Zip file {path}")]
    WriteEmbedded {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to list archive {path}")]
    List {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Wrong password for archive")]
    WrongPassword,
    #[error("Failed to list archive contents")]
    ListFailed,
    #[error("Path traversal detected in archive entry {entry}")]
    PathTraversal { entry: String },
    #[error("Failed to spawn 7-Zip process")]
    Spawn(#[source] std::io::Error),
    #[error("Failed to capture 7-Zip stderr")]
    CaptureStderr,
    #[error("Failed to convert stderr handle")]
    ConvertStderr(#[source] std::io::Error),
    #[error("Failed to read 7-Zip stderr")]
    ReadStderr(#[source] std::io::Error),
    #[error("Failed to wait for 7-Zip process")]
    Wait(#[source] std::io::Error),
    #[error("Failed to join 7-Zip stderr reader task")]
    Join(#[source] tokio::task::JoinError),
    #[error("7-Zip extraction failed")]
    ExtractionFailed,
    #[error("Failed to canonicalize path {path}")]
    Canonicalize {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to canonicalize archive entry parent {path}")]
    CanonicalizeEntry {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

pub type ArchiveResult<T> = Result<T, ArchiveError>;

pub async fn get_7z_path() -> ArchiveResult<PathBuf> {
    let current_exe = env::current_exe().map_err(ArchiveError::CurrentExe)?;
    let current_dir = current_exe
        .parent()
        .map(Path::to_path_buf)
        .ok_or(ArchiveError::MissingExeDirectory)?;

    let files = vec![
        (
            "7z.dll",
            include_bytes!("../../resources/7z.dll").as_slice(),
        ),
        (
            "7z.exe",
            include_bytes!("../../resources/7z.exe").as_slice(),
        ),
    ];

    for (filename, bytes) in &files {
        let file_path = current_dir.join(filename);
        let needs_write = if file_path.exists() {
            let metadata =
                tokio::fs::metadata(&file_path)
                    .await
                    .map_err(|source| ArchiveError::Metadata {
                        path: file_path.clone(),
                        source,
                    })?;

            metadata.len() != bytes.len() as u64
        } else {
            true
        };

        if needs_write {
            tokio::fs::write(&file_path, bytes)
                .await
                .map_err(|source| ArchiveError::WriteEmbedded {
                    path: file_path.clone(),
                    source,
                })?;
        }
    }

    Ok(current_dir.join("7z.exe"))
}

#[must_use]
pub fn sanitize_path(path: &str) -> String {
    path.replace('/', "\\")
        .split('\\')
        .filter(|part| !part.is_empty() && *part != "." && *part != ".." && !part.contains(':'))
        .collect::<Vec<_>>()
        .join("\\")
}

pub async fn extract(
    archive_path: &Path,
    install_path: &Path,
    tx: &OptionalSender<u32>,
    password: Option<&str>,
) -> ArchiveResult<()> {
    let path_7z = get_7z_path().await?;
    let password_arg = format!("-p{}", password.unwrap_or(""));

    let output = Command::new(&path_7z)
        .args([
            "l",
            archive_path.to_str().unwrap_or_default(),
            "-y",
            &password_arg,
        ])
        .creation_flags(0x0800_0000)
        .output()
        .await
        .map_err(|source| ArchiveError::List {
            path: archive_path.to_owned(),
            source,
        })?;

    if !output.status.success() {
        let error_str = String::from_utf8_lossy(&output.stderr);
        return Err(
            if error_str.contains("Cannot open encrypted archive. Wrong password?") {
                ArchiveError::WrongPassword
            } else {
                ArchiveError::ListFailed
            },
        );
    }

    let paths = parse_7z_output(&String::from_utf8_lossy(&output.stdout));
    let canonical_install_path = tokio::fs::canonicalize(install_path)
        .await
        .map_err(|source| ArchiveError::Canonicalize {
            path: install_path.to_path_buf(),
            source,
        })?;

    for path in &paths {
        let target_path = Path::new(install_path).join(sanitize_path(path));
        let parent_path = target_path.parent().unwrap_or(Path::new(install_path));
        let canonical_path = tokio::fs::canonicalize(parent_path)
            .await
            .map_err(|source| ArchiveError::CanonicalizeEntry {
                path: parent_path.to_path_buf(),
                source,
            })?;

        if !canonical_path.starts_with(&canonical_install_path) {
            return Err(ArchiveError::PathTraversal {
                entry: path.clone(),
            });
        }
    }

    let output_dir = format!("-o{}", install_path.to_string_lossy());
    let mut extract_args = vec![
        "-bsp2",
        "x",
        archive_path.to_str().unwrap_or_default(),
        &output_dir,
        "-y",
        "-aoa",
        "-snl",
    ];

    if password.is_some() {
        extract_args.push(&password_arg);
    }

    let mut child = std::process::Command::new(&path_7z)
        .args(extract_args)
        .creation_flags(0x0800_0000)
        .stderr(Stdio::piped())
        .spawn()
        .map_err(ArchiveError::Spawn)?;

    let stderr = child.stderr.take().ok_or(ArchiveError::CaptureStderr)?;

    let tx_clone = tx.clone();
    let handle = tokio::task::spawn(async move {
        let mut stderr =
            tokio::process::ChildStderr::from_std(stderr).map_err(ArchiveError::ConvertStderr)?;
        let mut buffer = [0; 1024];

        loop {
            match AsyncReadExt::read(&mut stderr, &mut buffer).await {
                Ok(0) | Err(_) => break,
                Ok(n) => {
                    if let Ok(output) = String::from_utf8(buffer[..n].to_vec())
                        && let Some(percent_str) = output.split('%').next()
                        && let Ok(percent) = percent_str.trim().parse::<u32>()
                    {
                        let _ = tx_clone.send(percent).await;
                    }
                }
            }
        }
        Ok::<(), ArchiveError>(())
    });

    let status = child.wait().map_err(ArchiveError::Wait)?;
    if !status.success() {
        return Err(ArchiveError::ExtractionFailed);
    }
    handle.await.map_err(ArchiveError::Join)??;

    Ok(())
}

#[must_use]
pub fn parse_7z_output(output: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut is_output_section = false;

    for line in output.lines() {
        if line.contains("------------------------") {
            is_output_section = !is_output_section;
            continue;
        }

        if is_output_section && line.len() >= 53 {
            let filename = line[53..].trim();
            if !filename.is_empty() {
                let mut final_filename = filename.to_owned();
                if line.len() >= 25 {
                    let attr = &line[20..25];

                    if attr.starts_with('D') && !final_filename.ends_with('\\') {
                        final_filename.push('\\');
                    }
                }
                result.push(final_filename);
            }
        }
    }
    result
}
