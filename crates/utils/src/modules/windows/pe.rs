use appporter_shared::types::ExecutableType;
use goblin::pe::PE;

use crate::prelude::*;

#[tracing::instrument(err)]
pub async fn get_executable_type(file_path: &Path) -> Result<ExecutableType> {
    let buffer = tokio::fs::read(file_path).await?;

    let pe = PE::parse(&buffer)?;

    let optional_header = pe
        .header
        .optional_header
        .ok_code(UtilsError::PeOptionalHeaderUnavailable)?;

    let subsystem = optional_header.windows_fields.subsystem;

    match subsystem {
        2 => Ok(ExecutableType::Gui),
        3 => Ok(ExecutableType::Cli),
        _ => Ok(ExecutableType::default()),
    }
}
