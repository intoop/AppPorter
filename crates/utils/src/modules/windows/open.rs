use std::process::Stdio;

use appporter_shared::types::Scope;
use tokio::process::Command;

use crate::{prelude::*, windows::archive::extract_all};

#[tracing::instrument(err)]
pub async fn program(path: &Path) -> Result<()> {
    let output = Command::new(path)
        .creation_flags(0x0800_0000)
        .output()
        .await?;
    if !output.stderr.is_empty() {
        return UtilsError::fail_with(
            UtilsError::ExternalCommandFailed,
            String::from_utf8_lossy(&output.stderr),
        );
    }
    Ok(())
}

#[tracing::instrument(err)]
pub async fn folder(path: &Path) -> Result<()> {
    let output = Command::new("explorer")
        .arg(path)
        .creation_flags(0x0800_0000)
        .output()
        .await?;
    if !output.stderr.is_empty() {
        return UtilsError::fail_with(
            UtilsError::ExternalCommandFailed,
            String::from_utf8_lossy(&output.stderr),
        );
    }
    Ok(())
}

#[tracing::instrument(err)]
pub async fn registry(name: &str, scope: &Scope) -> Result<()> {
    let regpath = match scope {
        Scope::CurrentUser => {
            r"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Uninstall\"
        }
        Scope::AllUsers => {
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
        .await?;

    if !output.status.success() {
        return UtilsError::fail_with(
            UtilsError::ExternalCommandFailed,
            String::from_utf8_lossy(&output.stderr),
        );
    }
    Ok(())
}

#[tracing::instrument(skip(tx, password), err)]
pub async fn program_from_archive(
    archive_path: &Path,
    executable_path: &str,
    password: Option<&str>,
    tx: &optional_watch::Sender<f64>,
) -> Result<()> {
    let timestamp = chrono::Utc::now().timestamp_millis();
    let temp_dir = std::env::temp_dir()
        .join("AppPorter")
        .join(format!("installer_{timestamp}"));
    tokio::fs::create_dir_all(&temp_dir).await?;

    extract_all(archive_path, &temp_dir, tx, password)
        .await?
        .commit()
        .await?;

    let exe_full_path = temp_dir.join(executable_path.replace('/', "\\"));

    if !exe_full_path.exists() {
        return UtilsError::FileNotFound.log();
    }

    let output = Command::new(&exe_full_path)
        .current_dir(
            exe_full_path
                .parent()
                .ok_code(UtilsError::ParentDirectoryUnavailable)?,
        )
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?
        .wait_with_output()
        .await?;

    tokio::fs::remove_dir_all(&temp_dir).await?;

    if output.stderr.is_empty() {
        Ok(())
    } else {
        UtilsError::fail_with(
            UtilsError::ExternalCommandFailed,
            String::from_utf8_lossy(&output.stderr),
        )
    }
}
