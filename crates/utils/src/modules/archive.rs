use std::{env, process::Stdio};

use tokio::{io::AsyncReadExt as _, process::Command};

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

#[derive(Debug)]
pub struct ExtractHandle {
    temp_dir: tempfile::TempDir,
    install_path: PathBuf,
}

pub async fn extract_prepare(
    archive_path: &Path,
    install_path: &Path,
    tx: &OptionalSender<u32>,
    password: Option<&str>,
) -> ArchiveResult<ExtractHandle> {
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

    let parent_path = install_path
        .parent()
        .ok_or(ArchiveError::MissingExeDirectory)?;
    let temp_dir =
        tempfile::TempDir::new_in(parent_path).map_err(|e| ArchiveError::WriteEmbedded {
            path: parent_path.to_path_buf(),
            source: e,
        })?;

    let output_dir = format!("-o{}", temp_dir.path().to_string_lossy());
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

    let mut child = Command::new(&path_7z)
        .args(extract_args)
        .creation_flags(0x0800_0000)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(ArchiveError::Spawn)?;

    let mut stderr = child.stderr.take().ok_or(ArchiveError::CaptureStderr)?;
    let mut stdout = child.stdout.take().ok_or(ArchiveError::CaptureStderr)?;

    let tx_clone = tx.clone();
    let stderr_task = tokio::task::spawn(async move {
        let mut buffer = [0; 1024];
        while let Ok(n) = stderr.read(&mut buffer).await {
            if n == 0 {
                break;
            }
        }
    });

    let stdout_task = tokio::task::spawn(async move {
        let mut buffer = [0; 1024];
        while let Ok(n) = stdout.read(&mut buffer).await {
            if n == 0 {
                break;
            }
            let output = String::from_utf8_lossy(&buffer[..n]);
            if let Some(percentage) = parse_7z_progress(&output) {
                let _ = tx_clone.send(percentage).await;
            }
        }
    });

    let status = child.wait().await.map_err(ArchiveError::Wait)?;
    stderr_task.await.map_err(ArchiveError::Join)?;
    stdout_task.await.map_err(ArchiveError::Join)?;

    if !status.success() {
        return Err(ArchiveError::ExtractionFailed);
    }

    Ok(ExtractHandle {
        temp_dir,
        install_path: install_path.to_path_buf(),
    })
}

pub async fn extract_commit(handle: ExtractHandle) -> ArchiveResult<()> {
    if handle.install_path.exists() {
        tokio::fs::remove_dir_all(&handle.install_path)
            .await
            .map_err(|e| ArchiveError::Metadata {
                path: handle.install_path.clone(),
                source: e,
            })?;
    }
    tokio::fs::rename(handle.temp_dir.path(), &handle.install_path)
        .await
        .map_err(|e| ArchiveError::Metadata {
            path: handle.install_path.clone(),
            source: e,
        })?;
    Ok(())
}

pub async fn extract(
    archive_path: &Path,
    install_path: &Path,
    tx: &OptionalSender<u32>,
    password: Option<&str>,
) -> ArchiveResult<()> {
    let handle = extract_prepare(archive_path, install_path, tx, password).await?;
    extract_commit(handle).await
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

fn parse_7z_progress(output: &str) -> Option<u32> {
    if let Some(percent_str) = output.split('%').next() {
        if let Some(last_space) = percent_str.rfind(' ') {
            percent_str[last_space + 1..].trim().parse::<u32>().ok()
        } else {
            percent_str.trim().parse::<u32>().ok()
        }
    } else {
        None
    }
}
