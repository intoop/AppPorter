use std::process::Stdio;

use tokio::process::Command;

use crate::{
    prelude::*,
    windows::{archive::extract_all, types::Scope},
};

pub async fn program(path: &Path) -> Result<()> {
    let output = Command::new(path)
        .creation_flags(0x0800_0000)
        .output()
        .await
        .with_context(|| format!("Failed to launch program: {}", path.display()))?;
    if !output.stderr.is_empty() {
        anyhow::bail!(
            "Failed to launch program: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(())
}

pub async fn folder(path: &Path) -> Result<()> {
    let output = Command::new("explorer")
        .arg(path)
        .creation_flags(0x0800_0000)
        .output()
        .await
        .with_context(|| format!("Failed to open folder: {}", path.display()))?;
    if !output.stderr.is_empty() {
        anyhow::bail!(
            "Failed to open folder: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(())
}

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
        .await
        .context("Failed to open registry")?;

    if !output.status.success() {
        anyhow::bail!(
            "Failed to open registry: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    Ok(())
}

pub async fn program_from_archive(
    archive_path: &Path,
    executable_path: &str,
    password: Option<&str>,
    tx: &OptionalSender<f64>,
) -> Result<()> {
    let timestamp = chrono::Utc::now().timestamp_millis();
    let temp_dir = std::env::temp_dir()
        .join("AppPorter")
        .join(format!("installer_{timestamp}"));
    tokio::fs::create_dir_all(&temp_dir)
        .await
        .with_context(|| format!("Failed to open folder: {}", temp_dir.display()))?;

    extract_all(archive_path, &temp_dir, tx, password)
        .await
        .context("Installer failed")?
        .commit()
        .await?;

    let exe_full_path = temp_dir.join(executable_path.replace('/', "\\"));

    if !exe_full_path.exists() {
        anyhow::bail!("Executable not found: {}", exe_full_path.display());
    }

    let output = Command::new(&exe_full_path)
        .current_dir(exe_full_path.parent().with_context(|| {
            format!(
                "Failed to get parent directory for {}",
                exe_full_path.display()
            )
        })?)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("Failed to launch program: {}", exe_full_path.display()))?
        .wait_with_output()
        .await
        .with_context(|| format!("Failed to launch program: {}", exe_full_path.display()))?;

    tokio::fs::remove_dir_all(&temp_dir)
        .await
        .with_context(|| format!("Failed to open folder: {}", temp_dir.display()))?;

    if output.stderr.is_empty() {
        Ok(())
    } else {
        anyhow::bail!(
            "Installer failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
