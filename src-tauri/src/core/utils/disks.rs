use sysinfo::Disks;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn get_disks() -> Result<Vec<Disk>> {
    let mut result = Vec::new();

    let disks = Disks::new_with_refreshed_list();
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
pub(crate) struct Disk {
    pub(crate) mount_point: PathBuf,
    pub(crate) disk_type: String,
    pub(crate) file_system: String,
    pub(crate) removable: bool,
    pub(crate) available_space: u64,
    pub(crate) total_space: u64,
}
