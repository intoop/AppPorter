use sysinfo::Disks;

use crate::prelude::*;

#[derive(Debug, Error, Clone, Copy)]
pub enum DiskError {
    #[error("No disks detected")]
    NoDisks,
}

pub type DiskResult<T> = Result<T, DiskError>;

pub fn get_list() -> DiskResult<Vec<Disk>> {
    let mut result = Vec::new();

    let disks = Disks::new_with_refreshed_list();
    if disks.is_empty() {
        return Err(DiskError::NoDisks);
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
