use futures_util::future::BoxFuture;

use crate::prelude::*;

#[derive(Debug, Error)]
pub enum FolderError {
    #[error("Failed to remove directory {path}")]
    RemoveDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to create directory {path}")]
    CreateDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to read directory {path}")]
    ReadDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to read directory entry in {path}")]
    ReadDirEntry {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to read metadata for {path}")]
    Metadata {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to rename {from} to {to}")]
    Rename {
        from: PathBuf,
        to: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to remove directory {path}")]
    Remove {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to find executable file name")]
    MissingExecutableName,
    #[error("Executable {name} not found under {root}")]
    ExecutableNotFound { name: String, root: PathBuf },
    #[error("Failed to compute relative path for {path}")]
    RelativePath { path: PathBuf },
    #[error("Failed to join blocking task")]
    Join(#[source] tokio::task::JoinError),
}

pub type FolderResult<T> = Result<T, FolderError>;

pub async fn clean(path: &Path) -> FolderResult<()> {
    if path.exists() {
        let path_clone = path.to_path_buf();

        tokio::task::spawn_blocking(move || {
            for attempt in 0..10 {
                match std::fs::remove_dir_all(&path_clone) {
                    Ok(()) => return Ok::<(), FolderError>(()),
                    Err(_) if attempt < 9 => {
                        std::thread::sleep(std::time::Duration::from_millis(100 * (attempt + 1)));
                    }
                    Err(e) => {
                        return Err(FolderError::RemoveDir {
                            path: path_clone.clone(),
                            source: e,
                        });
                    }
                }
            }
            Ok(())
        })
        .await
        .map_err(FolderError::Join)??;
    }

    tokio::fs::create_dir_all(path)
        .await
        .map_err(|source| FolderError::CreateDir {
            path: path.to_path_buf(),
            source,
        })?;

    Ok(())
}

pub async fn flatten(
    contents_path: &Path,
    original_exe_path: Option<PathBuf>,
) -> FolderResult<Option<PathBuf>> {
    for iteration in 0..3 {
        let mut entries =
            tokio::fs::read_dir(contents_path)
                .await
                .map_err(|source| FolderError::ReadDir {
                    path: contents_path.to_path_buf(),
                    source,
                })?;
        let mut items = Vec::new();

        while let Some(entry) =
            entries
                .next_entry()
                .await
                .map_err(|source| FolderError::ReadDirEntry {
                    path: contents_path.to_path_buf(),
                    source,
                })?
        {
            items.push(entry.file_name().to_string_lossy().to_string());
        }

        if items.len() == 1 {
            let single_item = &items[0];
            let single_item_path = contents_path.join(single_item);

            if tokio::fs::metadata(&single_item_path)
                .await
                .map_err(|source| FolderError::Metadata {
                    path: single_item_path.clone(),
                    source,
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
                            return Err(FolderError::Rename {
                                from: single_item_path.clone(),
                                to: temp_dir.clone(),
                                source: e,
                            });
                        }
                    }
                }

                let mut temp_entries = tokio::fs::read_dir(&temp_dir).await.map_err(|source| {
                    FolderError::ReadDir {
                        path: temp_dir.clone(),
                        source,
                    }
                })?;
                while let Some(entry) =
                    temp_entries
                        .next_entry()
                        .await
                        .map_err(|source| FolderError::ReadDirEntry {
                            path: temp_dir.clone(),
                            source,
                        })?
                {
                    let source = entry.path();
                    let target = contents_path.join(entry.file_name());

                    for attempt in 0..5 {
                        match tokio::fs::rename(&source, &target).await {
                            Ok(()) => break,
                            Err(_) if attempt < 4 => {
                                tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                            }
                            Err(e) => {
                                return Err(FolderError::Rename {
                                    from: source.clone(),
                                    to: target.clone(),
                                    source: e,
                                });
                            }
                        }
                    }
                }

                tokio::fs::remove_dir(&temp_dir)
                    .await
                    .map_err(|source| FolderError::Remove {
                        path: temp_dir.clone(),
                        source,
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
            .ok_or(FolderError::MissingExecutableName)?
            .to_string_lossy()
            .to_string();

        let actual_exe_path = find_executable(contents_path, &exe_name)
            .await?
            .ok_or_else(|| FolderError::ExecutableNotFound {
                name: exe_name.clone(),
                root: contents_path.to_path_buf(),
            })?;

        let relative_path = actual_exe_path
            .strip_prefix(contents_path)
            .map(Path::to_path_buf)
            .map_err(|_| FolderError::RelativePath {
                path: actual_exe_path.clone(),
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
) -> BoxFuture<'a, FolderResult<Option<PathBuf>>> {
    Box::pin(async move {
        let mut entries =
            tokio::fs::read_dir(dir_path)
                .await
                .map_err(|source| FolderError::ReadDir {
                    path: dir_path.to_path_buf(),
                    source,
                })?;

        while let Some(entry) =
            entries
                .next_entry()
                .await
                .map_err(|source| FolderError::ReadDirEntry {
                    path: dir_path.to_path_buf(),
                    source,
                })?
        {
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
