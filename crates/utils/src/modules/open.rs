use std::process::Stdio;

use app_porter_shared::types::InstallScope;
use tokio::process::Command;

use crate::{archive::extract, prelude::*};

#[derive(Debug, Error)]
pub enum OpenError {
    #[error("Failed to launch program: {message}")]
    ProgramLaunch { message: String },
    #[error("Failed to open folder: {message}")]
    FolderOpen { message: String },
    #[error("Failed to open registry: {message}")]
    Registry { message: String },
    #[error("Executable not found: {path}")]
    ExecutableMissing { path: PathBuf },
    #[error("Failed to get parent directory for {path}")]
    ParentMissing { path: PathBuf },
    #[error("Installer failed: {message}")]
    InstallerFailed { message: String },
}

pub type OpenResult<T> = Result<T, OpenError>;

pub async fn program(path: &Path) -> OpenResult<()> {
    let output = Command::new(path)
        .creation_flags(0x0800_0000)
        .output()
        .await
        .map_err(|e| OpenError::ProgramLaunch {
            message: e.to_string(),
        })?;
    if !output.stderr.is_empty() {
        return Err(OpenError::ProgramLaunch {
            message: String::from_utf8_lossy(&output.stderr).to_string(),
        });
    }
    Ok(())
}

pub async fn folder(path: &Path) -> OpenResult<()> {
    let output = Command::new("explorer")
        .arg(path)
        .creation_flags(0x0800_0000)
        .output()
        .await
        .map_err(|e| OpenError::FolderOpen {
            message: e.to_string(),
        })?;
    if !output.stderr.is_empty() {
        return Err(OpenError::FolderOpen {
            message: String::from_utf8_lossy(&output.stderr).to_string(),
        });
    }
    Ok(())
}

pub async fn registry(name: &str, install_scope: &InstallScope) -> OpenResult<()> {
    let regpath = match install_scope {
        InstallScope::CurrentUser => {
            r"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Uninstall\"
        }
        InstallScope::AllUsers => {
            r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\"
        }
    };

    let ps_command = format!(
        r#"
        New-ItemProperty -Path "HKCU:\Software\Microsoft\Windows\CurrentVersion\Applets\Regedit" -Name "LastKey" -Value "{regpath}{name}" -Force
        Start-Process regedit
        "#,
    );

    let output = Command::new("powershell")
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
        .map_err(|e| OpenError::Registry {
            message: e.to_string(),
        })?;

    if !output.status.success() {
        return Err(OpenError::Registry {
            message: String::from_utf8_lossy(&output.stderr).to_string(),
        });
    }
    Ok(())
}

pub async fn program_from_archive(
    archive_path: &str,
    executable_path: &str,
    password: Option<&str>,
    tx: &OptionalSender<u32>,
) -> OpenResult<()> {
    let timestamp = chrono::Utc::now().timestamp_millis();
    let temp_dir = std::env::temp_dir()
        .join("AppPorter")
        .join(format!("installer_{timestamp}"));
    tokio::fs::create_dir_all(&temp_dir)
        .await
        .map_err(|e| OpenError::FolderOpen {
            message: e.to_string(),
        })?;

    extract(archive_path, &temp_dir, tx, password)
        .await
        .map_err(|e| OpenError::InstallerFailed {
            message: e.to_string(),
        })?;

    let exe_full_path = temp_dir.join(executable_path.replace('/', "\\"));

    if !exe_full_path.exists() {
        return Err(OpenError::ExecutableMissing {
            path: exe_full_path,
        });
    }

    let output = Command::new(&exe_full_path)
        .current_dir(
            exe_full_path
                .parent()
                .ok_or(OpenError::ParentMissing {
                    path: exe_full_path.clone(),
                })?,
        )
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| OpenError::ProgramLaunch {
            message: e.to_string(),
        })?
        .wait_with_output()
        .await
        .map_err(|e| OpenError::ProgramLaunch {
            message: e.to_string(),
        })?;

    tokio::fs::remove_dir_all(&temp_dir)
        .await
        .map_err(|e| OpenError::FolderOpen {
            message: e.to_string(),
        })?;

    if output.stderr.is_empty() {
        Ok(())
    } else {
        Err(OpenError::InstallerFailed {
            message: String::from_utf8_lossy(&output.stderr).to_string(),
        })
    }
}
