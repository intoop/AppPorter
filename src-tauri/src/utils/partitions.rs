use crate::prelude::*;
use sysinfo::Disks;

pub async fn get_partitions() -> Result<Vec<Partitions>> {
    let mut partitions = Vec::new();

    let disks = Disks::new_with_refreshed_list();
    for disk in &disks {
        partitions.push(Partitions {
            mount_point: disk.mount_point().to_path_buf(),
            disk_type: disk.kind().to_string(),
            file_system: disk.file_system().to_string_lossy().to_string(),
            removable: disk.is_removable(),
            available_space: disk.available_space(),
            total_space: disk.total_space(),
        });
    }
    Ok(partitions)
}

#[derive(Debug, Deserialize, Serialize, Default, Clone, PartialEq, Eq, TS)]
#[ts(export)]
#[serde(default)]
pub struct Partitions {
    pub mount_point: PathBuf,
    pub disk_type: String,
    pub file_system: String,
    pub removable: bool,
    pub available_space: u64,
    pub total_space: u64,
}
