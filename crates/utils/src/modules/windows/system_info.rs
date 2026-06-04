use check_elevation::is_elevated;
use sysinfo::Disks;
use tokio::process::Command;

use crate::prelude::*;

#[must_use]
pub fn get_debug() -> bool {
    cfg!(debug_assertions)
}

#[tracing::instrument(err)]
pub fn get_elevated() -> Result<bool> {
    Ok(is_elevated()?)
}

#[must_use]
pub fn get_system_drive_letter() -> String {
    std::env::var("windir").map_or("C".to_owned(), |s| s[..1].to_owned())
}

#[tracing::instrument(err)]
pub fn get_username() -> Result<String> {
    Ok(std::env::var("USERNAME")?)
}

#[tracing::instrument(err)]
pub async fn get_user_sid() -> Result<String> {
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-Command",
            r#"Get-WmiObject Win32_UserAccount -Filter "Name='$env:USERNAME'" | Select-Object -ExpandProperty SID"#,
        ])
        .creation_flags(0x0800_0000)
        .output()
        .await?;

    if !output.status.success() {
        return Err(UtilsError::ExternalCommandFailed {
            operation: "Reading SID",
            stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        }
        .into());
    }
    let sid = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if sid.is_empty() {
        return Err(UtilsError::SidOutputInvalid.into());
    }
    Ok(sid)
}

#[derive(Debug, Serialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct Disk {
    pub mount_point: PathBuf,
    pub disk_type: String,
    pub file_system: String,
    pub removable: bool,
    pub available_space: u64,
    pub total_space: u64,
}

#[tracing::instrument(err)]
pub fn get_disk_list() -> Result<Vec<Disk>> {
    let mut result = Vec::new();

    let disks = Disks::new_with_refreshed_list();
    if disks.is_empty() {
        return Err(UtilsError::NoDisksDetected.into());
    }
    for disk in &disks {
        result.push(Disk {
            mount_point: disk.mount_point().to_path_buf(),
            disk_type: disk.kind().to_string(),
            file_system: disk.file_system().to_string_lossy().to_string(),
            removable: disk.is_removable(),
            available_space: disk.available_space(),
            total_space: disk.total_space(),
        });
    }
    Ok(result)
}
