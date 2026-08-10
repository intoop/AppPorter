use crate::prelude::*;
use base64::{Engine as _, engine::general_purpose::STANDARD};

#[tracing::instrument(err)]
pub async fn from_path(path: &str) -> Result<String> {
    let path = Path::new(&path);

    if !path.exists() {
        return Error::FileNotFound.log();
    }

    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_lowercase)
        .ok_code(Error::FileExtensionUnavailable)?;

    match extension.as_str() {
        "exe" => {
            let raw_icon = systemicons::get_icon(&path.to_string_lossy(), 64)
                .code(Error::IconExtractionFailed)?;
            Ok(format!(
                "data:image/png;base64,{}",
                STANDARD.encode(&raw_icon)
            ))
        }
        "ico" => {
            let icon_data = tokio::fs::read(&path).await?;
            Ok(format!(
                "data:image/x-icon;base64,{}",
                STANDARD.encode(&icon_data)
            ))
        }
        "png" => {
            let icon_data = tokio::fs::read(&path).await?;
            Ok(format!(
                "data:image/png;base64,{}",
                STANDARD.encode(&icon_data)
            ))
        }
        _ => Error::UnsupportedIconFormat.log(),
    }
}
