use std::{env, process::Stdio};

use tokio::{io::AsyncReadExt as _, process::Command};

use crate::prelude::*;

pub async fn get_7z_path() -> Result<PathBuf> {
    let current_exe = env::current_exe().context("Failed to locate current executable path")?;
    let current_dir = current_exe
        .parent()
        .map(Path::to_path_buf)
        .context("Failed to get executable directory")?;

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
            let metadata = tokio::fs::metadata(&file_path)
                .await
                .with_context(|| format!("Failed to read metadata for {}", file_path.display()))?;

            metadata.len() != bytes.len() as u64
        } else {
            true
        };

        if needs_write {
            tokio::fs::write(&file_path, bytes).await.with_context(|| {
                format!(
                    "Failed to write embedded 7-Zip file {}",
                    file_path.display()
                )
            })?;
        }
    }

    Ok(current_dir.join("7z.exe"))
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

fn parse_7z_progress(output: &str) -> Option<f32> {
    if let Some(percent_str) = output.split('%').next() {
        if let Some(last_space) = percent_str.rfind(' ') {
            percent_str[last_space + 1..].trim().parse::<f32>().ok()
        } else {
            percent_str.trim().parse::<f32>().ok()
        }
    } else {
        None
    }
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
    output_path: PathBuf,
}

pub async fn extract_all(
    archive_path: &Path,
    output_path: &Path,
    tx: &OptionalSender<f32>,
    password: Option<&str>,
) -> Result<ExtractHandle> {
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
        .with_context(|| format!("Failed to list archive {}", archive_path.display()))?;

    if !output.status.success() {
        let error_str = String::from_utf8_lossy(&output.stderr);
        if error_str.contains("Cannot open encrypted archive. Wrong password?") {
            anyhow::bail!("Wrong password for archive");
        }
        anyhow::bail!("Failed to list archive contents");
    }

    let paths = parse_7z_output(&String::from_utf8_lossy(&output.stdout));
    tokio::fs::create_dir_all(output_path)
        .await
        .with_context(|| format!("Failed to create directory {}", output_path.display()))?;
    let canonical_output_path = tokio::fs::canonicalize(output_path)
        .await
        .with_context(|| format!("Failed to canonicalize path {}", output_path.display()))?;

    for path in &paths {
        let target_path = Path::new(output_path).join(sanitize_path(path));
        let parent_path = target_path.parent().unwrap_or(Path::new(output_path));
        let canonical_path = tokio::fs::canonicalize(parent_path)
            .await
            .with_context(|| {
                format!(
                    "Failed to canonicalize archive entry parent {}",
                    parent_path.display()
                )
            })?;

        if !canonical_path.starts_with(&canonical_output_path) {
            anyhow::bail!("Path traversal detected in archive entry {path}");
        }
    }

    let parent_path = output_path
        .parent()
        .context("Failed to get parent directory")?;
    let temp_dir = tempfile::TempDir::new_in(parent_path).with_context(|| {
        format!(
            "Failed to write embedded 7-Zip file {}",
            parent_path.display()
        )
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
        .context("Failed to spawn 7-Zip process")?;

    let mut stderr = child
        .stderr
        .take()
        .context("Failed to capture 7-Zip stderr")?;
    let mut stdout = child
        .stdout
        .take()
        .context("Failed to capture 7-Zip stderr")?;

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

    let status = child
        .wait()
        .await
        .context("Failed to wait for 7-Zip process")?;
    stderr_task
        .await
        .context("Failed to join 7-Zip stderr reader task")?;
    stdout_task
        .await
        .context("Failed to join 7-Zip stderr reader task")?;

    if !status.success() {
        anyhow::bail!("7-Zip extraction failed");
    }

    Ok(ExtractHandle {
        temp_dir,
        output_path: output_path.to_path_buf(),
    })
}

impl ExtractHandle {
    pub async fn commit(self) -> Result<()> {
        if self.output_path.exists() {
            tokio::fs::remove_dir_all(&self.output_path)
                .await
                .with_context(|| {
                    format!("Failed to remove directory {}", self.output_path.display())
                })?;
        }
        tokio::fs::rename(self.temp_dir.path(), &self.output_path)
            .await
            .with_context(|| {
                format!(
                    "Failed to rename directory to {}",
                    self.output_path.display()
                )
            })?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct ExtractFileHandle {
    temp_file: PathBuf,
    target_path: PathBuf,
    _temp_dir: tempfile::TempDir,
}

pub async fn extract_file(
    archive_path: &Path,
    file_path_in_archive: &str,
    target_path: &Path,
    password: Option<&str>,
) -> Result<ExtractFileHandle> {
    if !archive_path.exists() {
        anyhow::bail!("Archive not found: {}", archive_path.display());
    }

    let is_archive = archive_path.is_file()
        && archive_path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|ext| {
                matches!(
                    ext.to_lowercase().as_str(),
                    "zip"
                        | "7z"
                        | "rar"
                        | "tar"
                        | "gz"
                        | "bz2"
                        | "xz"
                        | "tar.gz"
                        | "tar.bz2"
                        | "tar.xz"
                )
            });

    if !is_archive {
        anyhow::bail!("Not a supported archive: {}", archive_path.display());
    }

    let temp_dir = tempfile::TempDir::new_in(env::temp_dir())
        .context("Failed to create temporary extraction directory")?;

    let sanitized_path = sanitize_path(file_path_in_archive);

    let temp_dir_canonical = tokio::fs::canonicalize(temp_dir.path())
        .await
        .with_context(|| format!("Failed to canonicalize path {}", temp_dir.path().display()))?;

    let dir = format!(
        "-o{}",
        temp_dir
            .path()
            .to_str()
            .context("Failed to convert temp directory path to string")?
    );

    let mut args = vec![
        "e",
        archive_path.to_str().unwrap_or_default(),
        file_path_in_archive,
        &dir,
        "-y",
        "-aoa",
        "-snl",
    ];

    let password_arg = password.map(|p| format!("-p{p}"));
    if let Some(password_str) = &password_arg {
        args.push(password_str.as_str());
    }

    let output = Command::new(get_7z_path().await?)
        .args(args)
        .creation_flags(0x0800_0000)
        .output()
        .await
        .context("Failed to extract from archive")?;

    if !output.status.success() {
        let error_str = String::from_utf8_lossy(&output.stderr).to_string();
        if error_str.contains("Cannot open encrypted archive. Wrong password?") {
            anyhow::bail!("Wrong archive password");
        }
        anyhow::bail!("Archive extraction failed: {error_str}");
    }

    let file_name = Path::new(&sanitized_path)
        .file_name()
        .context("Failed to locate file name")?;

    let extracted_file = temp_dir.path().join(file_name);

    if !extracted_file.exists() {
        anyhow::bail!("File not found in archive: {}", extracted_file.display());
    }

    let canonical_file = tokio::fs::canonicalize(&extracted_file)
        .await
        .with_context(|| format!("Failed to canonicalize path {}", extracted_file.display()))?;

    if !canonical_file.starts_with(&temp_dir_canonical) {
        anyhow::bail!("Path traversal detected for {}", canonical_file.display());
    }

    Ok(ExtractFileHandle {
        temp_file: extracted_file,
        target_path: target_path.to_path_buf(),
        _temp_dir: temp_dir,
    })
}

impl ExtractFileHandle {
    pub async fn commit(self) -> Result<()> {
        if let Some(parent) = self.target_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .with_context(|| format!("Failed to create directory {}", parent.display()))?;
        }

        tokio::fs::copy(&self.temp_file, &self.target_path)
            .await
            .with_context(|| {
                format!(
                    "Failed to copy file from {} to {}",
                    self.temp_file.display(),
                    self.target_path.display()
                )
            })?;

        Ok(())
    }
}
