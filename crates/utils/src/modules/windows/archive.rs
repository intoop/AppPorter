use std::{
    env,
    path::{Component, Path},
    process::Stdio,
};

use tokio::{
    io::AsyncReadExt as _,
    process::{Child, Command},
};

use crate::prelude::*;

pub(crate) const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const SEPARATOR_LINE: &str = "------------------------";
const ENTRY_NAME_START: usize = 53;
const ENTRY_ATTR_START: usize = 20;
const ENTRY_ATTR_END: usize = 25;

const SUPPORTED_ARCHIVE_SUFFIXES: [&str; 11] = [
    ".zip", ".7z", ".rar", ".tar", ".gz", ".bz2", ".xz", ".tar.gz", ".tar.bz2", ".tar.xz", ".tgz",
];

fn is_wrong_password(stderr: &[u8]) -> bool {
    String::from_utf8_lossy(stderr).contains("Cannot open encrypted archive. Wrong password?")
}

fn append_password_arg(args: &mut Vec<String>, password: Option<&str>) {
    if let Some(password_str) = password {
        args.push(format!("-p{password_str}"));
    }
}

async fn run_7z_output(path_7z: &Path, args: &[String]) -> std::io::Result<std::process::Output> {
    Command::new(path_7z)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .await
}

fn spawn_7z(path_7z: &Path, args: &[String]) -> std::io::Result<Child> {
    Command::new(path_7z)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
}

fn is_supported_archive(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }

    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_ascii_lowercase)
        .unwrap_or_default();

    SUPPORTED_ARCHIVE_SUFFIXES
        .iter()
        .any(|suffix| name.ends_with(suffix))
}

fn is_safe_relative_archive_path(path: &str) -> bool {
    let normalized = path.replace('/', "\\");
    let candidate = Path::new(&normalized);

    !candidate.is_absolute()
        && candidate.components().all(|component| {
            matches!(component, Component::Normal(_)) || matches!(component, Component::CurDir)
        })
}

async fn ensure_embedded_file(path: &Path, bytes: &[u8]) -> Result<()> {
    let needs_write = if path.exists() {
        let metadata = tokio::fs::metadata(path)
            .await
            .with_context(|| format!("Failed to read metadata for {}", path.display()))?;

        metadata.len() != bytes.len() as u64
    } else {
        true
    };

    if needs_write {
        tokio::fs::write(path, bytes)
            .await
            .with_context(|| format!("Failed to write embedded 7-Zip file {}", path.display()))?;
    }

    Ok(())
}

pub async fn get_7z_path() -> Result<PathBuf> {
    let current_exe = env::current_exe().context("Failed to locate current executable path")?;
    let current_dir = current_exe
        .parent()
        .map(Path::to_path_buf)
        .context("Failed to get executable directory")?;

    let files: [(&str, &[u8]); 2] = [
        (
            "7z.dll",
            include_bytes!("../../../resources/7z.dll").as_slice(),
        ),
        (
            "7z.exe",
            include_bytes!("../../../resources/7z.exe").as_slice(),
        ),
    ];

    for (filename, bytes) in files {
        let file_path = current_dir.join(filename);
        ensure_embedded_file(&file_path, bytes).await?;
    }

    Ok(current_dir.join("7z.exe"))
}

#[must_use]
pub fn parse_7z_output(output: &str) -> Vec<String> {
    fn is_entry_line(line: &str) -> bool {
        let bytes = line.as_bytes();
        bytes.len() >= 19
            && bytes[0].is_ascii_digit()
            && bytes[1].is_ascii_digit()
            && bytes[2].is_ascii_digit()
            && bytes[3].is_ascii_digit()
            && bytes[4] == b'-'
            && bytes[5].is_ascii_digit()
            && bytes[6].is_ascii_digit()
            && bytes[7] == b'-'
            && bytes[8].is_ascii_digit()
            && bytes[9].is_ascii_digit()
            && bytes[10] == b' '
            && bytes[11].is_ascii_digit()
            && bytes[12].is_ascii_digit()
            && bytes[13] == b':'
            && bytes[14].is_ascii_digit()
            && bytes[15].is_ascii_digit()
            && bytes[16] == b':'
            && bytes[17].is_ascii_digit()
            && bytes[18].is_ascii_digit()
    }

    let mut result = Vec::new();
    let mut in_entries = false;

    for line in output.lines() {
        if line.contains(SEPARATOR_LINE) {
            in_entries = !in_entries;
            continue;
        }

        if in_entries && line.len() >= ENTRY_NAME_START && is_entry_line(line) {
            let filename = line[ENTRY_NAME_START..].trim();
            if !filename.is_empty() {
                let mut final_filename = filename.to_owned();
                if line.len() >= ENTRY_ATTR_END {
                    let attr = &line[ENTRY_ATTR_START..ENTRY_ATTR_END];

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
    let percent_str = output.split('%').next()?;
    let value_str = percent_str
        .rsplit_once(' ')
        .map_or(percent_str.trim(), |(_, right)| right.trim());
    value_str.parse::<f32>().ok()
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
    let archive_arg = archive_path.to_string_lossy().into_owned();

    let mut list_args = vec!["l".to_owned(), archive_arg.clone(), "-y".to_owned()];
    append_password_arg(&mut list_args, password);

    let output = run_7z_output(&path_7z, &list_args)
        .await
        .with_context(|| format!("Failed to list archive {}", archive_path.display()))?;

    if !output.status.success() {
        if is_wrong_password(&output.stderr) {
            anyhow::bail!("Wrong password for archive");
        }
        anyhow::bail!("Failed to list archive contents");
    }

    let paths = parse_7z_output(&String::from_utf8_lossy(&output.stdout));
    tokio::fs::create_dir_all(output_path)
        .await
        .with_context(|| format!("Failed to create directory {}", output_path.display()))?;

    for path in &paths {
        if !is_safe_relative_archive_path(path) {
            anyhow::bail!("Path traversal detected in archive entry {path}");
        }
    }

    let parent_path = output_path
        .parent()
        .context("Failed to get parent directory")?;
    let temp_dir = tempfile::TempDir::new_in(parent_path).with_context(|| {
        format!(
            "Failed to create temporary extraction directory in {}",
            parent_path.display()
        )
    })?;

    let mut extract_args = vec![
        "-bsp2".to_owned(),
        "x".to_owned(),
        archive_arg,
        format!("-o{}", temp_dir.path().to_string_lossy()),
        "-y".to_owned(),
        "-aoa".to_owned(),
        "-snl".to_owned(),
    ];

    append_password_arg(&mut extract_args, password);

    let mut child = spawn_7z(&path_7z, &extract_args).context("Failed to spawn 7-Zip process")?;

    let mut stderr = child
        .stderr
        .take()
        .context("Failed to capture 7-Zip stderr")?;
    let mut stdout = child
        .stdout
        .take()
        .context("Failed to capture 7-Zip stdout")?;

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
        .context("Failed to join 7-Zip stdout reader task")?;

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

    if !is_supported_archive(archive_path) {
        anyhow::bail!("Not a supported archive: {}", archive_path.display());
    }

    let temp_dir = tempfile::TempDir::new_in(env::temp_dir())
        .context("Failed to create temporary extraction directory")?;

    let sanitized_path = sanitize_path(file_path_in_archive);
    if sanitized_path.is_empty() {
        anyhow::bail!("Invalid path inside archive");
    }

    let temp_dir_canonical = tokio::fs::canonicalize(temp_dir.path())
        .await
        .with_context(|| format!("Failed to canonicalize path {}", temp_dir.path().display()))?;

    let mut args = vec![
        "e".to_owned(),
        archive_path.to_string_lossy().into_owned(),
        file_path_in_archive.to_owned(),
        format!("-o{}", temp_dir.path().to_string_lossy()),
        "-y".to_owned(),
        "-aoa".to_owned(),
        "-snl".to_owned(),
    ];

    append_password_arg(&mut args, password);

    let path_7z = get_7z_path().await?;
    let output = run_7z_output(&path_7z, &args)
        .await
        .context("Failed to extract from archive")?;

    if !output.status.success() {
        if is_wrong_password(&output.stderr) {
            anyhow::bail!("Wrong archive password");
        }
        let error_str = String::from_utf8_lossy(&output.stderr);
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
