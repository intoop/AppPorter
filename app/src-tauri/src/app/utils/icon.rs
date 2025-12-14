use base64::{Engine, engine::general_purpose::STANDARD};
use systemicons::get_icon;

use crate::prelude::*;

#[command(async)]
#[specta]
pub(crate) async fn convert_icon_to_base64(path: &str) -> Result<String> {
    let path = Path::new(&path);

    if !path.exists() {
        return Err(err!("Icon file does not exist"));
    }

    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_lowercase())
        .ok_or(err!("Failed to get file extension"))?;

    match extension.as_str() {
        "exe" => {
            let raw_icon = get_icon(&path.to_string_lossy(), 64)
                .map_err(|e| err!("Failed to extract icon from exe: {:?}", e))?;
            Ok(format!(
                "data:image/png;base64,{}",
                STANDARD.encode(&raw_icon)
            ))
        }
        "ico" => {
            let icon_data = fs::read(&path).await?;
            Ok(format!(
                "data:image/x-icon;base64,{}",
                STANDARD.encode(&icon_data)
            ))
        }
        "png" => {
            let icon_data = fs::read(&path).await?;
            Ok(format!(
                "data:image/png;base64,{}",
                STANDARD.encode(&icon_data)
            ))
        }
        _ => Err(err!(
            "Unsupported icon format. Only .ico, .png, and .exe files are supported"
        )),
    }
}
