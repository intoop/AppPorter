use std::process::Stdio;

use app_porter_shared::types::InstallScope;
use tokio::process::Command;

use crate::{archive::extract, prelude::*};

pub async fn program(path: &Path) -> Result<()> {
    let output = Command::new(path)
        .creation_flags(0x0800_0000)
        .output()
        .await?;
    if !output.stderr.is_empty() {
        return Err(err!(
            "Failed to open app: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}

pub async fn folder(path: &Path) -> Result<()> {
    let output = Command::new("explorer")
        .arg(path)
        .creation_flags(0x0800_0000)
        .output()
        .await?;
    if !output.stderr.is_empty() {
        return Err(err!(
            "Failed to open folder: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}

pub async fn registry(name: &str, install_scope: &InstallScope) -> Result<()> {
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
        .await?;

    if !output.status.success() {
        return Err(err!(
            "Failed to open registry: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(())
}

pub async fn program_from_archive(
    archive_path: &str,
    executable_path: &str,
    password: Option<&str>,
    tx: &OptionalSender<u32>,
) -> Result<()> {
    let timestamp = chrono::Utc::now().timestamp_millis();
    let temp_dir = std::env::temp_dir()
        .join("AppPorter")
        .join(format!("installer_{timestamp}"));
    tokio::fs::create_dir_all(&temp_dir).await?;

    extract(archive_path, &temp_dir, tx, password).await?;

    let exe_full_path = temp_dir.join(executable_path.replace('/', "\\"));

    if !exe_full_path.exists() {
        return Err(err!("Executable not found: {}", exe_full_path.display()));
    }

    let output = Command::new(&exe_full_path)
        .current_dir(
            exe_full_path
                .parent()
                .ok_or(err!("Failed to get parent directory"))?,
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
        Err(err!(
            "Installer failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}
