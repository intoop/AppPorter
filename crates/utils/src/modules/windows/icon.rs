use base64::{Engine as _, engine::general_purpose::STANDARD};

use crate::prelude::*;

#[tracing::instrument(skip(base64_data), err)]
pub async fn from_base64(base64_data: &str, install_path: &Path) -> Result<String> {
    let base64_clean = if base64_data.starts_with("data:") {
        base64_data
            .split(',')
            .nth(1)
            .ok_or(UtilsError::InvalidBase64DataUrl)?
            .to_owned()
    } else {
        base64_data.to_owned()
    };

    let image_data = STANDARD.decode(&base64_clean)?;

    let output_path = install_path.join("icon.ico");

    if output_path.exists() {
        let existing_data = tokio::fs::read(&output_path).await;
        if let Ok(existing_data) = existing_data
            && !existing_data.is_empty()
            && image_data == existing_data
        {
            return Ok(output_path.to_string_lossy().to_string());
        }
    }

    tokio::task::spawn_blocking({
        let output_path = output_path.clone();
        move || -> Result<()> {
            let img = image::load_from_memory(&image_data)?;

            let resized_img = img.resize(32, 32, image::imageops::FilterType::Lanczos3);

            let rgba_img = resized_img.to_rgba8();

            let mut ico_dir = ico::IconDir::new(ico::ResourceType::Icon);
            let ico_image = ico::IconImage::from_rgba_data(32, 32, rgba_img.into_raw());
            let entry = ico::IconDirEntry::encode(&ico_image)?;
            ico_dir.add_entry(entry);

            let mut file = std::fs::File::create(&output_path)?;
            ico_dir.write(&mut file)?;

            Ok(())
        }
    })
    .await??;

    Ok(output_path.to_string_lossy().to_string())
}

#[tracing::instrument(err)]
pub async fn into_base64(path: &str) -> Result<String> {
    let path = Path::new(&path);

    if !path.exists() {
        return Err(UtilsError::FileNotFound {
            path: path.to_path_buf(),
        }
        .into());
    }

    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_lowercase)
        .ok_or(UtilsError::FileExtensionUnavailable)?;

    match extension.as_str() {
        "exe" => {
            let raw_icon = systemicons::get_icon(&path.to_string_lossy(), 64).map_err(|error| {
                UtilsError::IconExtractionFailed {
                    details: format!("{error:?}"),
                }
            })?;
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
        _ => Err(UtilsError::UnsupportedIconFormat { extension }.into()),
    }
}
