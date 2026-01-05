use sysinfo::Disks;

use crate::prelude::*;

pub fn check_disk(path: &Path, required_bytes: u64) -> Result<bool> {
    let disks = Disks::new_with_refreshed_list();

    let disk = disks.iter().find(|d| path.starts_with(d.mount_point()));

    if let Some(disk) = disk {
        let available = disk.available_space();
        Ok(available >= required_bytes)
    } else {
        Ok(true)
    }
}

pub async fn estimate_directory(path: &Path) -> Result<u64> {
    if !path.exists() {
        return Ok(0);
    }

    let mut total_size = 0u64;
    let mut stack = vec![path.to_path_buf()];

    while let Some(current_path) = stack.pop() {
        if current_path.is_dir() {
            let mut entries =
                tokio::fs::read_dir(&current_path)
                    .await
                    .with_context(|| format!("Failed to read directory {}", current_path.display()))?;
            while let Some(entry) =
                entries
                    .next_entry()
                    .await
                    .with_context(|| format!("Failed to read directory entry in {}", current_path.display()))?
            {
                let entry_path = entry.path();
                if entry_path.is_dir() {
                    stack.push(entry_path);
                } else {
                    let metadata = tokio::fs::metadata(&entry_path).await.with_context(|| {
                        format!("Failed to read metadata for {}", entry_path.display())
                    })?;
                    total_size += metadata.len();
                }
            }
        } else {
            let metadata =
                tokio::fs::metadata(&current_path)
                    .await
                    .with_context(|| format!("Failed to read metadata for {}", current_path.display()))?;
            total_size += metadata.len();
        }
    }

    Ok(total_size)
}

pub async fn estimate_requiring(contents_path: &Path, backup_needed: bool) -> Result<u64> {
    let contents_size = estimate_directory(contents_path).await?;

    let mut required = contents_size;

    if backup_needed {
        required += contents_size;
    }

    required += contents_size / 2;

    Ok(required)
}
