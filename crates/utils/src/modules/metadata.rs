use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::Value;
use systemicons::get_icon;
use tempfile::tempdir;
use tokio::process::Command;

use crate::{
    archive::{get_7z_path, sanitize_path},
    prelude::*,
};

#[derive(Debug, Error)]
pub enum MetadataError {
    #[error("Failed to create temporary directory")]
    TempDir(#[source] std::io::Error),
    #[error("Failed to create directory {path}")]
    CreateDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to convert temp directory path to string")]
    TempDirString,
    #[error("Path traversal detected for {path}")]
    PathTraversal { path: PathBuf },
    #[error("Failed to canonicalize path {path}")]
    Canonicalize {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to extract from archive")]
    ExtractIo(#[source] std::io::Error),
    #[error("Wrong archive password")]
    WrongPassword,
    #[error("Archive extraction failed: {message}")]
    ExtractFailed { message: String },
    #[error("Failed to locate executable file name")]
    MissingFileName,
    #[error("Executable not found: {path}")]
    ExecutableNotFound { path: PathBuf },
    #[error("Failed to extract icon: {message}")]
    IconExtract { message: String },
    #[error("PowerShell execution failed")]
    PowerShellIo(#[source] std::io::Error),
    #[error("PowerShell returned error: {stderr}")]
    PowerShellFailed { stderr: String },
    #[error("Failed to parse version metadata")]
    JsonParse(#[source] serde_json::Error),
    #[error("Failed to obtain 7z path")]
    SevenZip(#[source] anyhow::Error),
}

pub type MetadataResult<T> = Result<T, MetadataError>;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct ExePath {
    pub archive_path: String,
    pub executable_path: String,
    pub password: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
pub struct ExeDetails {
    pub product_name: String,
    pub version: String,
    pub copyright: String,
    pub icon_data_url: String,
}

pub async fn get(input: ExePath) -> MetadataResult<ExeDetails> {
    let archive_path = Path::new(&input.archive_path);
    let exe_path = Path::new(&input.executable_path);

    let archive_canonical = tokio::fs::canonicalize(archive_path).await.ok();
    let exe_canonical = tokio::fs::canonicalize(exe_path).await.ok();

    let is_same_file = match (archive_canonical, exe_canonical) {
        (Some(ap), Some(ep)) => ap == ep,
        _ => archive_path == exe_path,
    };

    let is_archive = archive_path.is_file()
        && !is_same_file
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

    let extracted_file = if is_archive {
        let temp_dir = tempdir().map_err(MetadataError::TempDir)?;

        let sanitized_path = sanitize_path(&input.executable_path);
        let temp_exe_path = temp_dir.path().join(&sanitized_path);

        if let Some(parent) = temp_exe_path.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|source| MetadataError::CreateDir {
                    path: parent.to_path_buf(),
                    source,
                })?;
        }

        let temp_dir_canonical =
            tokio::fs::canonicalize(temp_dir.path())
                .await
                .map_err(|source| MetadataError::Canonicalize {
                    path: temp_dir.path().to_path_buf(),
                    source,
                })?;
        let parent_canonical = if let Some(parent) = temp_exe_path.parent() {
            tokio::fs::canonicalize(parent)
                .await
                .map_err(|source| MetadataError::Canonicalize {
                    path: parent.to_path_buf(),
                    source,
                })
                .ok()
        } else {
            Some(temp_dir_canonical.clone())
        };

        if let Some(parent_path) = parent_canonical
            && !parent_path.starts_with(&temp_dir_canonical)
        {
            return Err(MetadataError::PathTraversal {
                path: temp_exe_path.clone(),
            });
        }

        let dir = format!(
            "-o{}",
            temp_dir
                .path()
                .to_str()
                .ok_or(MetadataError::TempDirString)?
        );

        let mut args = vec![
            "e",
            &input.archive_path,
            &input.executable_path,
            &dir,
            "-y",
            "-aoa",
            "-snl",
        ];

        let password_arg = input
            .password
            .as_ref()
            .map(|password| format!("-p{password}"));
        if let Some(password_str) = &password_arg {
            args.push(password_str.as_str());
        }

        let output1 = Command::new(
            get_7z_path()
                .await
                .map_err(|e| MetadataError::SevenZip(e.into()))?,
        )
        .args(args)
        .creation_flags(0x0800_0000)
        .output()
        .await
        .map_err(MetadataError::ExtractIo)?;
        if !output1.status.success() {
            let error_str = String::from_utf8_lossy(&output1.stderr).to_string();
            if error_str.contains("Cannot open encrypted archive. Wrong password?") {
                return Err(MetadataError::WrongPassword);
            }
            return Err(MetadataError::ExtractFailed { message: error_str });
        }

        let file_name = Path::new(&sanitized_path)
            .file_name()
            .ok_or(MetadataError::MissingFileName)?;

        let extracted_file = temp_dir.path().join(file_name);

        if !extracted_file.exists() {
            return Err(MetadataError::ExecutableNotFound {
                path: extracted_file,
            });
        }

        extracted_file
    } else {
        PathBuf::from(&input.executable_path)
    };

    let raw_icon = get_icon(&extracted_file.to_string_lossy(), 64).map_err(|e| {
        MetadataError::IconExtract {
            message: format!("{e:?}"),
        }
    })?;
    let icon_data_url = format!("data:image/png;base64,{}", STANDARD.encode(&raw_icon));

    let extracted_file_str = extracted_file.to_string_lossy();
    let safe_path_for_ps = extracted_file_str.replace('\'', "''");
    let ps_command = format!(
        r"[Console]::OutputEncoding = [System.Text.Encoding]::UTF8;
        $ErrorActionPreference = 'Stop';
        try {{
            $file_path = '{safe_path_for_ps}';
            $version_info = (Get-Item $file_path).VersionInfo;
            Write-Output (ConvertTo-Json -Compress @{{
                product_name = $version_info.ProductName;
                file_description = $version_info.FileDescription;
                original_filename = $version_info.OriginalFilename;
                product_version = $version_info.ProductVersion;
                file_version = $version_info.FileVersion;
                copyright = $version_info.LegalCopyright;
                filename = [System.IO.Path]::GetFileNameWithoutExtension($file_path);
            }})
        }} catch {{
            Write-Output (ConvertTo-Json -Compress @{{
                error = $_.Exception.Message;
            }})
        }}"
    );

    let output2 = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            &ps_command,
        ])
        .creation_flags(0x0800_0000)
        .output()
        .await
        .map_err(MetadataError::PowerShellIo)?;

    if !output2.status.success() {
        return Err(MetadataError::PowerShellFailed {
            stderr: String::from_utf8_lossy(&output2.stderr).to_string(),
        });
    }

    let output_str = String::from_utf8_lossy(&output2.stdout);
    let details: Value = serde_json::from_str(&output_str).map_err(MetadataError::JsonParse)?;

    let product_name = get_valid_str(&details["product_name"])
        .or_else(|| get_valid_str(&details["file_description"]))
        .or_else(|| {
            get_valid_str(&details["original_filename"]).map(|s| s.trim_end_matches(".exe"))
        })
        .or_else(|| get_valid_str(&details["filename"]))
        .unwrap_or_default();

    let version = get_valid_str(&details["product_version"])
        .or_else(|| get_valid_str(&details["file_version"]))
        .unwrap_or_default();

    let copyright = get_valid_str(&details["copyright"]).unwrap_or_default();

    Ok(ExeDetails {
        product_name: product_name.to_owned(),
        version: version.to_owned(),
        copyright: copyright.to_owned(),
        icon_data_url,
    })
}

fn get_valid_str(value: &Value) -> Option<&str> {
    value
        .as_str()
        .filter(|s| !s.trim().is_empty())
        .map(str::trim)
}
