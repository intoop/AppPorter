pub mod install;
pub mod modify;
pub mod reinstall;
pub mod repair;
pub mod uninstall;

pub use install::*;
pub use modify::*;
pub use reinstall::*;
pub use repair::*;
pub use uninstall::*;

use crate::prelude::*;
use futures_util::future::BoxFuture;
use std::path::{Path, PathBuf};
use tokio::fs;

pub async fn flatten_nested_folders(
    contents_path: &Path,
    original_exe_path: Option<&Path>,
) -> Result<Option<PathBuf>> {
    for _ in 0..3 {
        let mut entries = fs::read_dir(contents_path).await?;
        let mut items = Vec::new();

        while let Some(entry) = entries.next_entry().await? {
            items.push(entry.file_name().to_string_lossy().to_string());
        }

        if items.len() == 1 {
            let single_item = &items[0];
            let single_item_path = contents_path.join(single_item);

            if fs::metadata(&single_item_path).await?.is_dir() {
                let temp_dir = contents_path.join("__temp_flatten__");
                fs::rename(&single_item_path, &temp_dir).await?;

                let mut temp_entries = fs::read_dir(&temp_dir).await?;
                while let Some(entry) = temp_entries.next_entry().await? {
                    let source = entry.path();
                    let target = contents_path.join(entry.file_name());
                    fs::rename(source, target).await?;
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
        let exe_name = exe_path
            .file_name()
            .ok_or(anyhow!("Failed to get executable file name"))?
            .to_string_lossy()
            .to_string();

        let actual_exe_path = find_executable_in_directory(contents_path, &exe_name)
            .await?
            .ok_or(anyhow!("Executable file not found after flattening"))?;

        let relative_path = actual_exe_path
            .strip_prefix(contents_path)
            .map(|p| p.to_path_buf())
            .map_err(|_| anyhow!("Failed to compute relative path"))?;

        Ok(Some(relative_path))
    } else {
        Ok(None)
    }
}

fn find_executable_in_directory<'a>(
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
            } else if path.is_dir() {
                if let Ok(Some(found_path)) = find_executable_in_directory(&path, exe_name).await {
                    return Ok(Some(found_path));
                }
            }
        }

        Ok(None)
    })
}
