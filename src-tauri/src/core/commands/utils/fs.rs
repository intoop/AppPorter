use crate::prelude::*;

pub(crate) async fn fsync_file(path: &Path) -> Result<()> {
    let path = path.to_path_buf();
    let handle_result = tokio::task::spawn_blocking(move || {
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)?;
        file.sync_all()?;
        Ok::<_, crate::Error>(())
    })
    .await
    .map_err(crate::Error::from)?;
    handle_result?;
    Ok(())
}

pub(crate) async fn fsync_dir(path: &Path) -> Result<()> {
    if !path.exists() {
        return Ok(());
    }

    let path = path.to_path_buf();
    let handle_result = tokio::task::spawn_blocking(move || {
        let file = std::fs::OpenOptions::new().read(true).open(&path)?;
        file.sync_all()?;
        Ok::<_, crate::Error>(())
    })
    .await
    .map_err(crate::Error::from)?;
    handle_result?;
    Ok(())
}

pub(crate) async fn write_and_sync(path: &Path, content: &[u8]) -> Result<()> {
    let temp_path = path.with_extension("tmp");
    let path = path.to_path_buf();
    let content = content.to_vec();

    let handle_result = tokio::task::spawn_blocking(move || {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&temp_path)?;

        use std::io::Write;
        file.write_all(&content)?;
        file.sync_all()?;
        drop(file);

        std::fs::rename(&temp_path, &path)?;

        if let Some(parent) = path.parent() {
            let file = std::fs::OpenOptions::new().read(true).open(parent)?;
            file.sync_all()?;
        }

        Ok::<_, crate::Error>(())
    })
    .await
    .map_err(crate::Error::from)?;
    handle_result?;

    Ok(())
}

pub(crate) async fn rename_and_sync(src: &Path, dst: &Path) -> Result<()> {
    let src = src.to_path_buf();
    let dst = dst.to_path_buf();

    let handle_result = tokio::task::spawn_blocking(move || {
        std::fs::rename(&src, &dst)?;

        if let Some(parent) = dst.parent() {
            let file = std::fs::OpenOptions::new().read(true).open(parent)?;
            file.sync_all()?;
        }

        if let Some(src_parent) = src.parent()
            && src_parent != dst.parent().unwrap_or(Path::new(""))
        {
            let file = std::fs::OpenOptions::new().read(true).open(src_parent)?;
            file.sync_all()?;
        }

        Ok::<_, crate::Error>(())
    })
    .await
    .map_err(crate::Error::from)?;
    handle_result?;

    Ok(())
}

pub(crate) async fn check_disk_space(path: &Path, required_bytes: u64) -> Result<bool> {
    use sysinfo::Disks;

    let disks = Disks::new_with_refreshed_list();

    let disk = disks.iter().find(|d| path.starts_with(d.mount_point()));

    if let Some(disk) = disk {
        let available = disk.available_space();
        Ok(available >= required_bytes)
    } else {
        Ok(true)
    }
}

pub(crate) async fn estimate_directory_size(path: &Path) -> Result<u64> {
    if !path.exists() {
        return Ok(0);
    }

    let mut total_size = 0u64;
    let mut stack = vec![path.to_path_buf()];

    while let Some(current_path) = stack.pop() {
        if current_path.is_dir() {
            let mut entries = fs::read_dir(&current_path).await?;
            while let Some(entry) = entries.next_entry().await? {
                let entry_path = entry.path();
                if entry_path.is_dir() {
                    stack.push(entry_path);
                } else if let Ok(metadata) = fs::metadata(&entry_path).await {
                    total_size += metadata.len();
                }
            }
        } else if let Ok(metadata) = fs::metadata(&current_path).await {
            total_size += metadata.len();
        }
    }

    Ok(total_size)
}

pub(crate) async fn estimate_operation_space_required(
    contents_path: &Path,
    backup_needed: bool,
) -> Result<u64> {
    let contents_size = estimate_directory_size(contents_path).await?;

    let mut required = contents_size;

    if backup_needed {
        required += contents_size;
    }

    required += contents_size / 2;

    Ok(required)
}
