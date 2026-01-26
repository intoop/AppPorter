use check_elevation::is_elevated;
use sysinfo::Disks;
use tokio::process::Command;

use crate::prelude::*;

#[must_use]
pub fn get_debug() -> bool {
    cfg!(debug_assertions)
}

pub fn get_elevated() -> Result<bool> {
    is_elevated().context("Failed to check elevation status")
}

#[must_use]
pub fn get_system_drive_letter() -> PathBuf {
    std::env::var("windir")
        .map(|s| s[..1].to_owned())
        .unwrap_or("C".to_owned())
        .into()
}

pub fn get_username() -> Result<String> {
    std::env::var("USERNAME").context("Failed to get USERNAME environment variable")
}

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
        .await
        .context("Failed to query user SID")?;

    if !output.status.success() {
        anyhow::bail!(
            "Failed to read SID: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let sid = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if sid.is_empty() {
        anyhow::bail!("SID output parse error");
    }
    Ok(sid)
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, Type)]
#[serde(default)]
pub struct Disk {
    pub mount_point: PathBuf,
    pub disk_type: String,
    pub file_system: String,
    pub removable: bool,
    pub available_space: u64,
    pub total_space: u64,
}

pub fn get_disk_list() -> Result<Vec<Disk>> {
    let mut result = Vec::new();

    let disks = Disks::new_with_refreshed_list();
    if disks.is_empty() {
        anyhow::bail!("No disks detected");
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
