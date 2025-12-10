use futures_util::future::BoxFuture;

use crate::prelude::*;

pub(crate) async fn ensure_clean_dir(path: &Path) -> Result<()> {
    let parent_dir = path.parent().ok_or_else(|| err!("Invalid path"))?;

    if path.exists() {
        let path_clone = path.to_path_buf();

        tokio::task::spawn_blocking(move || {
            for attempt in 0..10 {
                match std::fs::remove_dir_all(&path_clone) {
                    Ok(_) => return Ok::<(), crate::Error>(()),
                    Err(_) if attempt < 9 => {
                        std::thread::sleep(std::time::Duration::from_millis(100 * (attempt + 1)));
                    }
                    Err(e) => return Err(crate::Error::from(e)),
                }
            }
            Ok(())
        })
        .await??;
    }

    fs::create_dir_all(path).await?;

    if parent_dir.exists() {
        let _ = super::fsync_dir(parent_dir).await;
    }

    Ok(())
}

pub(crate) async fn cleanup_dir(path: &Path) -> Result<()> {
    if path.exists() {
        fs::remove_dir_all(path).await?;
    }
    Ok(())
}

pub(crate) async fn safe_move_dir(src: PathBuf, dst: PathBuf) -> Result<()> {
    if src == dst {
        return Ok(());
    }

    match super::rename_and_sync(&src, &dst).await {
        Ok(_) => Ok(()),
        Err(e) => {
            if e.to_string().contains("cross") || e.to_string().contains("device") {
                copy_dir_recursive(src.clone(), dst.clone()).await?;
                fs::remove_dir_all(&src).await?;
                Ok(())
            } else {
                Err(e)
            }
        }
    }
}

pub(crate) async fn flatten_nested_folders(
    contents_path: &Path,
    original_exe_path: Option<PathBuf>,
) -> Result<Option<PathBuf>> {
    for iteration in 0..3 {
        let mut entries = fs::read_dir(contents_path).await?;
        let mut items = Vec::new();

        while let Some(entry) = entries.next_entry().await? {
            items.push(entry.file_name().to_string_lossy().to_string());
        }

        if items.len() == 1 {
            let single_item = &items[0];
            let single_item_path = contents_path.join(single_item);

            if fs::metadata(&single_item_path).await?.is_dir() {
                let temp_dir = contents_path.join(format!("__temp_flatten_{}__", iteration));

                for attempt in 0..5 {
                    match fs::rename(&single_item_path, &temp_dir).await {
                        Ok(_) => break,
                        Err(_) if attempt < 4 => {
                            tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                        }
                        Err(e) => return Err(e.into()),
                    }
                }

                let mut temp_entries = fs::read_dir(&temp_dir).await?;
                while let Some(entry) = temp_entries.next_entry().await? {
                    let source = entry.path();
                    let target = contents_path.join(entry.file_name());

                    for attempt in 0..5 {
                        match fs::rename(&source, &target).await {
                            Ok(_) => break,
                            Err(_) if attempt < 4 => {
                                tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                            }
                            Err(e) => return Err(e.into()),
                        }
                    }
                }

                fs::remove_dir(&temp_dir).await?;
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
            .ok_or(err!("Failed to get executable file name"))?
            .to_string_lossy()
            .to_string();

        let actual_exe_path = find_executable_in_directory(contents_path, &exe_name)
            .await?
            .ok_or_else(|| {
                err!(
                    "Executable file '{}' not found in {} after flattening",
                    exe_name,
                    contents_path.display()
                )
            })?;

        let relative_path = actual_exe_path
            .strip_prefix(contents_path)
            .map(|p| p.to_path_buf())
            .map_err(|_| err!("Failed to compute relative path"))?;

        Ok(Some(relative_path))
    } else {
        Ok(None)
    }
}

pub(crate) fn find_executable_in_directory<'a>(
    dir_path: &'a Path,
    exe_name: &'a str,
) -> BoxFuture<'a, Result<Option<PathBuf>>> {
    Box::pin(async move {
        let mut entries = fs::read_dir(dir_path).await?;

        while let Some(entry) = entries.next_entry().await? {
            let path = entry.path();
            let file_name = entry.file_name().to_string_lossy().to_string();

            if path.is_file() && file_name.eq_ignore_ascii_case(exe_name) {
                return Ok(Some(path));
            } else if path.is_dir()
                && let Ok(Some(found_path)) = find_executable_in_directory(&path, exe_name).await
            {
                return Ok(Some(found_path));
            }
        }

        Ok(None)
    })
}

pub(crate) fn copy_dir_recursive(src: PathBuf, dst: PathBuf) -> BoxFuture<'static, Result<()>> {
    Box::pin(async move {
        fs::create_dir_all(&dst).await?;
        let mut entries = fs::read_dir(&src).await?;

        while let Some(entry) = entries.next_entry().await? {
            let source_path = entry.path();
            let target_path = dst.join(entry.file_name());

            if source_path.is_dir() {
                copy_dir_recursive(source_path, target_path).await?;
            } else {
                fs::copy(&source_path, &target_path).await?;
            }
        }

        Ok(())
    })
}
