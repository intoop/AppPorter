use futures_util::future::BoxFuture;

use crate::prelude::*;

pub async fn clean(path: &Path) -> Result<()> {
    if path.exists() {
        let path_clone = path.to_path_buf();

        tokio::task::spawn_blocking(move || {
            for attempt in 0..10 {
                match std::fs::remove_dir_all(&path_clone) {
                    Ok(()) => return Ok::<(), anyhow::Error>(()),
                    Err(_) if attempt < 9 => {
                        std::thread::sleep(std::time::Duration::from_millis(100 * (attempt + 1)));
                    }
                    Err(e) => {
                        anyhow::bail!("Failed to remove directory {}: {}", path_clone.display(), e);
                    }
                }
            }
            Ok(())
        })
        .await
        .context("Failed to join blocking task")??;
    }

    tokio::fs::create_dir_all(path).await.with_context(|| {
        format!("Failed to create directory {}", path.display())
    })?;

    Ok(())
}

pub async fn flatten(
    contents_path: &Path,
    original_exe_path: Option<PathBuf>,
) -> Result<Option<PathBuf>> {
    for iteration in 0..3 {
        let mut entries = tokio::fs::read_dir(contents_path).await.with_context(|| {
            format!("Failed to read directory {}", contents_path.display())
        })?;
        let mut items = Vec::new();

        while let Some(entry) = entries.next_entry().await.with_context(|| {
            format!("Failed to read directory entry in {}", contents_path.display())
        })? {
            items.push(entry.file_name().to_string_lossy().to_string());
        }

        if items.len() == 1 {
            let single_item = &items[0];
            let single_item_path = contents_path.join(single_item);

            if tokio::fs::metadata(&single_item_path)
                .await
                .with_context(|| {
                    format!("Failed to read metadata for {}", single_item_path.display())
                })?
                .is_dir()
            {
                let temp_dir = contents_path.join(format!("__temp_flatten_{iteration}__"));

                for attempt in 0..5 {
                    match tokio::fs::rename(&single_item_path, &temp_dir).await {
                        Ok(()) => break,
                        Err(_) if attempt < 4 => {
                            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                        }
                        Err(e) => {
                            anyhow::bail!(
                                "Failed to rename {} to {}: {}",
                                single_item_path.display(),
                                temp_dir.display(),
                                e
                            );
                        }
                    }
                }

                let mut temp_entries = tokio::fs::read_dir(&temp_dir).await.with_context(|| {
                    format!("Failed to read directory {}", temp_dir.display())
                })?;
                while let Some(entry) = temp_entries.next_entry().await.with_context(|| {
                    format!("Failed to read directory entry in {}", temp_dir.display())
                })? {
                    let source = entry.path();
                    let target = contents_path.join(entry.file_name());

                    for attempt in 0..5 {
                        match tokio::fs::rename(&source, &target).await {
                            Ok(()) => break,
                            Err(_) if attempt < 4 => {
                                tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                            }
                            Err(e) => {
                                anyhow::bail!(
                                    "Failed to rename {} to {}: {}",
                                    source.display(),
                                    target.display(),
                                    e
                                );
                            }
                        }
                    }
                }

                tokio::fs::remove_dir(&temp_dir).await.with_context(|| {
                    format!("Failed to remove directory {}", temp_dir.display())
                })?;
            } else {
                break;
            }
        } else {
            break;
        }
    }

    if let Some(exe_path) = original_exe_path {
        let potential_path = contents_path.join(&exe_path);

        if potential_path.exists() && potential_path.is_file() {
            return Ok(Some(exe_path));
        }

        let exe_name = exe_path
            .file_name()
            .context("Failed to find executable file name")?
            .to_string_lossy()
            .to_string();

        let actual_exe_path = find_executable(contents_path, &exe_name)
            .await?
            .with_context(|| {
                format!(
                    "Executable {} not found under {}",
                    exe_name,
                    contents_path.display()
                )
            })?;

        let relative_path = actual_exe_path
            .strip_prefix(contents_path)
            .map(Path::to_path_buf)
            .with_context(|| {
                format!(
                    "Failed to compute relative path for {}",
                    actual_exe_path.display()
                )
            })?;

        Ok(Some(relative_path))
    } else {
        Ok(None)
    }
}

#[must_use]
pub fn find_executable<'a>(
    dir_path: &'a Path,
    exe_name: &'a str,
) -> BoxFuture<'a, Result<Option<PathBuf>>> {
    Box::pin(async move {
        let mut entries = tokio::fs::read_dir(dir_path).await.with_context(|| {
            format!("Failed to read directory {}", dir_path.display())
        })?;

        while let Some(entry) = entries.next_entry().await.with_context(|| {
            format!("Failed to read directory entry in {}", dir_path.display())
        })? {
            let path = entry.path();
            let file_name = entry.file_name().to_string_lossy().to_string();

            if path.is_file() && file_name.eq_ignore_ascii_case(exe_name) {
                return Ok(Some(path));
            } else if path.is_dir()
                && let Ok(Some(found_path)) = find_executable(&path, exe_name).await
            {
                return Ok(Some(found_path));
            }
        }

        Ok(None)
    })
}
