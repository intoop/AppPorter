use crate::core::extract_archive_files;
use crate::prelude::*;
use std::process::{Command, Stdio};
use tauri::AppHandle;

#[command(async)]
#[specta]
pub(crate) async fn run_installer(
    archive_path: &str,
    executable_path: &str,
    password: Option<&str>,
    app: AppHandle,
) -> Result<()> {
    let timestamp = chrono::Utc::now().timestamp_millis();
    let temp_dir = std::env::temp_dir()
        .join("AppPorter")
        .join(format!("installer_{timestamp}"));
    fs::create_dir_all(&temp_dir).await?;

    extract_archive_files(
        archive_path,
        &temp_dir,
        Some(&app),
        password,
        "installer_extract_progress",
    )
    .await?;

    let exe_full_path = temp_dir.join(executable_path.replace("/", "\\"));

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
        .wait_with_output()?;

    fs::remove_dir_all(&temp_dir).await?;

    if output.stderr.is_empty() {
        Ok(())
    } else {
        Err(err!(
            "Installer failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}
