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
        let metadata = tokio::fs::metadata(path).await?;

        metadata.len() != bytes.len() as u64
    } else {
        true
    };

    if needs_write {
        tokio::fs::write(path, bytes).await?;
    }

    Ok(())
}

#[tracing::instrument(err)]
pub async fn get_7z_path() -> Result<PathBuf> {
    let current_exe = env::current_exe()?;
    let current_dir = current_exe
        .parent()
        .map(Path::to_path_buf)
        .ok_or(UtilsError::ExecutableDirectoryUnavailable)?;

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

fn parse_7z_progress(output: &str) -> Option<f64> {
    let percent_str = output.split('%').next()?;
    let value_str = percent_str
        .rsplit_once(' ')
        .map_or(percent_str.trim(), |(_, right)| right.trim());
    value_str.parse::<f64>().ok()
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

#[tracing::instrument(skip(tx, password), err)]
pub async fn extract_all(
    archive_path: &Path,
    output_path: &Path,
    tx: &OptionalSender<f64>,
    password: Option<&str>,
) -> Result<ExtractHandle> {
    let path_7z = get_7z_path().await?;
    let archive_arg = archive_path.to_string_lossy().into_owned();

    let mut list_args = vec!["l".to_owned(), archive_arg.clone(), "-y".to_owned()];
    append_password_arg(&mut list_args, password);

    let output = run_7z_output(&path_7z, &list_args).await?;

    if !output.status.success() {
        if is_wrong_password(&output.stderr) {
            return Err(UtilsError::WrongArchivePassword.into());
        }
        return Err(UtilsError::ArchiveListingFailed.into());
    }

    let paths = parse_7z_output(&String::from_utf8_lossy(&output.stdout));
    tokio::fs::create_dir_all(output_path).await?;

    for path in &paths {
        if !is_safe_relative_archive_path(path) {
            return Err(UtilsError::UnsafeArchivePath {
                path: PathBuf::from(path),
            }
            .into());
        }
    }

    let parent_path = output_path
        .parent()
        .ok_or(UtilsError::ParentDirectoryUnavailable)?;
    let temp_dir = tempfile::TempDir::new_in(parent_path)?;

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

    let mut child = spawn_7z(&path_7z, &extract_args)?;

    let mut stderr = child
        .stderr
        .take()
        .ok_or(UtilsError::ProcessStderrUnavailable)?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or(UtilsError::ProcessStdoutUnavailable)?;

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
                tx_clone.send(percentage);
            }
        }
    });

    let status = child.wait().await?;
    stderr_task.await?;
    stdout_task.await?;

    if !status.success() {
        return Err(UtilsError::ArchiveExtractionFailed.into());
    }

    Ok(ExtractHandle {
        temp_dir,
        output_path: output_path.to_path_buf(),
    })
}

impl ExtractHandle {
    #[tracing::instrument(skip(self), err)]
    pub async fn commit(self) -> Result<()> {
        if self.output_path.exists() {
            tokio::fs::remove_dir_all(&self.output_path).await?;
        }
        tokio::fs::rename(self.temp_dir.path(), &self.output_path).await?;
        Ok(())
    }
}

#[derive(Debug)]
pub struct ExtractFileHandle {
    temp_file: PathBuf,
    target_path: PathBuf,
    _temp_dir: tempfile::TempDir,
}

#[tracing::instrument(skip(password), err)]
pub async fn extract_file(
    archive_path: &Path,
    file_path_in_archive: &str,
    target_path: &Path,
    password: Option<&str>,
) -> Result<ExtractFileHandle> {
    if !archive_path.exists() {
        return Err(UtilsError::ArchiveNotFound {
            path: archive_path.to_path_buf(),
        }
        .into());
    }

    if !is_supported_archive(archive_path) {
        return Err(UtilsError::UnsupportedArchive {
            path: archive_path.to_path_buf(),
        }
        .into());
    }

    let temp_dir = tempfile::TempDir::new_in(env::temp_dir())?;

    let sanitized_path = sanitize_path(file_path_in_archive);
    if sanitized_path.is_empty() {
        return Err(UtilsError::InvalidArchivePath.into());
    }

    let temp_dir_canonical = tokio::fs::canonicalize(temp_dir.path()).await?;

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
    let output = run_7z_output(&path_7z, &args).await?;

    if !output.status.success() {
        if is_wrong_password(&output.stderr) {
            return Err(UtilsError::WrongArchivePassword.into());
        }
        let error_str = String::from_utf8_lossy(&output.stderr);
        return Err(UtilsError::ArchiveExtractionFailedWithDetails {
            details: error_str.into_owned(),
        }
        .into());
    }

    let file_name = Path::new(&sanitized_path)
        .file_name()
        .ok_or(UtilsError::FileNameUnavailable)?;

    let extracted_file = temp_dir.path().join(file_name);

    if !extracted_file.exists() {
        return Err(UtilsError::FileNotFound {
            path: extracted_file,
        }
        .into());
    }

    let canonical_file = tokio::fs::canonicalize(&extracted_file).await?;

    if !canonical_file.starts_with(&temp_dir_canonical) {
        return Err(UtilsError::UnsafeArchivePath {
            path: canonical_file,
        }
        .into());
    }

    Ok(ExtractFileHandle {
        temp_file: extracted_file,
        target_path: target_path.to_path_buf(),
        _temp_dir: temp_dir,
    })
}

impl ExtractFileHandle {
    #[tracing::instrument(skip(self), err)]
    pub async fn commit(self) -> Result<()> {
        if let Some(parent) = self.target_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        tokio::fs::copy(&self.temp_file, &self.target_path).await?;

        Ok(())
    }
}
