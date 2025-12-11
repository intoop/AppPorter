use std::os::windows::fs::OpenOptionsExt;

use windows::Win32::Storage::FileSystem::FILE_FLAG_BACKUP_SEMANTICS;

use crate::{Context, prelude::*};

pub(crate) async fn fsync_file(path: &Path) -> Result<()> {
    let path = path.to_path_buf();
    let handle_result = tokio::task::spawn_blocking(move || {
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .with_context(|| format!("Failed to open file for sync: {}", path.display()))?;
        file.sync_all()
            .with_context(|| format!("Failed to sync file: {}", path.display()))?;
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
        match std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0)
            .open(&path)
        {
            Ok(file) => {
                if let Err(e) = file.sync_all()
                    && cfg!(debug_assertions)
                    && e.raw_os_error() != Some(5)
                {
                    eprintln!(
                        "Warning: Failed to sync directory {}: {}",
                        path.display(),
                        e
                    );
                }
                drop(file);
            }
            Err(e) => {
                if cfg!(debug_assertions) && e.raw_os_error() != Some(5) {
                    eprintln!(
                        "Warning: Failed to open directory for sync {}: {}",
                        path.display(),
                        e
                    );
                }
            }
        }
        Ok::<_, crate::Error>(())
    })
    .await
    .map_err(crate::Error::from)?;
    handle_result?;
    Ok(())
}

pub(crate) async fn write_and_sync(path: &Path, content: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .await
            .with_context(|| format!("Failed to create parent directory: {}", parent.display()))?;
    }

    let temp_path = path.with_extension("tmp");
    let path = path.to_path_buf();
    let content = content.to_vec();

    let handle_result = tokio::task::spawn_blocking(move || {
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&temp_path)
            .with_context(|| format!("Failed to create temp file: {}", temp_path.display()))?;

        use std::io::Write;
        file.write_all(&content)
            .with_context(|| format!("Failed to write to temp file: {}", temp_path.display()))?;
        file.sync_all()
            .with_context(|| format!("Failed to sync temp file: {}", temp_path.display()))?;
        drop(file);

        std::fs::rename(&temp_path, &path).with_context(|| {
            format!(
                "Failed to rename {} to {}",
                temp_path.display(),
                path.display()
            )
        })?;

        if let Some(parent) = path.parent() {
            match std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0)
                .open(parent)
            {
                Ok(file) => {
                    if let Err(e) = file.sync_all()
                        && cfg!(debug_assertions)
                        && e.raw_os_error() != Some(5)
                    {
                        eprintln!(
                            "Warning: Failed to sync parent directory {}: {}",
                            parent.display(),
                            e
                        );
                    }
                }
                Err(e) => {
                    if cfg!(debug_assertions) && e.raw_os_error() != Some(5) {
                        eprintln!(
                            "Warning: Failed to open parent directory for sync {}: {}",
                            parent.display(),
                            e
                        );
                    }
                }
            }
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
        std::fs::rename(&src, &dst)
            .with_context(|| format!("Failed to rename {} to {}", src.display(), dst.display()))?;

        if let Some(parent) = dst.parent() {
            match std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0)
                .open(parent)
            {
                Ok(file) => {
                    if let Err(e) = file.sync_all()
                        && cfg!(debug_assertions)
                        && e.raw_os_error() != Some(5)
                    {
                        eprintln!(
                            "Warning: Failed to sync destination parent directory {}: {}",
                            parent.display(),
                            e
                        );
                    }
                }
                Err(e) => {
                    if cfg!(debug_assertions) && e.raw_os_error() != Some(5) {
                        eprintln!(
                            "Warning: Failed to open destination parent directory for sync {}: {}",
                            parent.display(),
                            e
                        );
                    }
                }
            }
        }

        if let Some(src_parent) = src.parent()
            && src_parent != dst.parent().unwrap_or(Path::new(""))
        {
            match std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(FILE_FLAG_BACKUP_SEMANTICS.0)
                .open(src_parent)
            {
                Ok(file) => {
                    if let Err(e) = file.sync_all()
                        && cfg!(debug_assertions)
                        && e.raw_os_error() != Some(5)
                    {
                        eprintln!(
                            "Warning: Failed to sync source parent directory {}: {}",
                            src_parent.display(),
                            e
                        );
                    }
                }
                Err(e) => {
                    if cfg!(debug_assertions) && e.raw_os_error() != Some(5) {
                        eprintln!(
                            "Warning: Failed to open source parent directory for sync {}: {}",
                            src_parent.display(),
                            e
                        );
                    }
                }
            }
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
            let mut entries = fs::read_dir(&current_path)
                .await
                .with_context(|| format!("Failed to read directory: {}", current_path.display()))?;
            while let Some(entry) = entries.next_entry().await.with_context(|| {
                format!(
                    "Failed to read directory entry in: {}",
                    current_path.display()
                )
            })? {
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
    let contents_size = estimate_directory_size(contents_path)
        .await
        .with_context(|| {
            format!(
                "Failed to estimate directory size: {}",
                contents_path.display()
            )
        })?;

    let mut required = contents_size;

    if backup_needed {
        required += contents_size;
    }

    required += contents_size / 2;

    Ok(required)
}
