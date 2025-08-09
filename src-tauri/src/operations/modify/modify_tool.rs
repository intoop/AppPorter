use crate::configs::{ConfigFile, library::*};
use crate::utils::path::{add_to_path, remove_from_path};
use anyhow::{Result, anyhow};
use std::path::Path;
use tokio::fs as tokio_fs;

pub async fn modify_tool(new_tool: Tool, id: &str) -> Result<()> {
    let mut library = Library::load().await?;
    let old_tool = library
        .get_tool(id)
        .await
        .ok_or(anyhow!("Tool with ID {} not found", id))?;

    if old_tool.details.path.install_path != new_tool.details.path.install_path
        && Path::new(&old_tool.details.path.install_path).exists()
    {
        tokio_fs::create_dir_all(&new_tool.details.path.install_path).await?;
        fs_extra::dir::move_dir(
            &old_tool.details.path.install_path,
            &new_tool.details.path.install_path,
            &fs_extra::dir::CopyOptions::new()
                .overwrite(true)
                .content_only(true),
        )?;
    }

    if old_tool.details.config.add_to_path != new_tool.details.config.add_to_path {
        if let Some(old_path) = &old_tool.details.config.add_to_path {
            remove_from_path(old_path, true)?;
        }
        if let Some(new_path) = &new_tool.details.config.add_to_path {
            add_to_path(new_path, true)?;
        }
    }

    if let Some(tool) = library.tools.iter_mut().find(|t| t.id == id) {
        *tool = new_tool;
    }
    library.save().await?;
    Ok(())
}
