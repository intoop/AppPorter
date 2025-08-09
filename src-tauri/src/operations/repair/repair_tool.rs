use crate::{configs::Library, utils::*};
use anyhow::{Result, anyhow};

pub async fn repair_tool(id: &str) -> Result<()> {
    let library = Library::load().await?;
    let config = library
        .get_tool(id)
        .await
        .ok_or(anyhow!("Tool with ID {} not found", id))?;

    if let Some(path) = &config.details.config.add_to_path {
        remove_from_path(path, true)?;
    }

    if let Some(path) = &config.details.config.add_to_path {
        add_to_path(path, true)?;
    }

    Ok(())
}
