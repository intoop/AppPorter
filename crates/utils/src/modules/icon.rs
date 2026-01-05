use base64::{Engine as _, engine::general_purpose::STANDARD};

use crate::prelude::*;

pub async fn from_base64(base64_data: &str, install_path: &Path) -> Result<String> {
    let base64_clean = if base64_data.starts_with("data:") {
        base64_data
            .split(',')
            .nth(1)
            .context("Invalid base64 data URL format")?
            .to_owned()
    } else {
        base64_data.to_owned()
    };

    let image_data = STANDARD
        .decode(&base64_clean)
        .context("Failed to decode base64 data")?;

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
            let img =
                image::load_from_memory(&image_data).context("Failed to decode image data")?;

            let resized_img = img.resize(32, 32, image::imageops::FilterType::Lanczos3);

            let rgba_img = resized_img.to_rgba8();

            let mut ico_dir = ico::IconDir::new(ico::ResourceType::Icon);
            let ico_image = ico::IconImage::from_rgba_data(32, 32, rgba_img.into_raw());
            let entry = ico::IconDirEntry::encode(&ico_image).context("Failed to encode ico")?;
            ico_dir.add_entry(entry);

            let mut file = std::fs::File::create(&output_path)
                .with_context(|| format!("Failed to create icon file {}", output_path.display()))?;
            ico_dir.write(&mut file).context("Failed to encode ico")?;

            Ok(())
        }
    })
    .await
    .context("Failed to join blocking task")??;

    Ok(output_path.to_string_lossy().to_string())
}

pub async fn into_base64(path: &str) -> Result<String> {
    let path = Path::new(&path);

    if !path.exists() {
        anyhow::bail!("Icon file does not exist {}", path.display());
    }

    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_lowercase)
        .with_context(|| format!("Failed to get file extension for {}", path.display()))?;

    match extension.as_str() {
        "exe" => {
            let raw_icon = systemicons::get_icon(&path.to_string_lossy(), 64)
                .map_err(|e| anyhow::anyhow!("Failed to extract icon from executable: {e:?}"))?;
            Ok(format!(
                "data:image/png;base64,{}",
                STANDARD.encode(&raw_icon)
            ))
        }
        "ico" => {
            let icon_data = tokio::fs::read(&path)
                .await
                .with_context(|| format!("Failed to read icon file {}", path.display()))?;
            Ok(format!(
                "data:image/x-icon;base64,{}",
                STANDARD.encode(&icon_data)
            ))
        }
        "png" => {
            let icon_data = tokio::fs::read(&path)
                .await
                .with_context(|| format!("Failed to read icon file {}", path.display()))?;
            Ok(format!(
                "data:image/png;base64,{}",
                STANDARD.encode(&icon_data)
            ))
        }
        _ => anyhow::bail!("Unsupported icon format {extension}"),
    }
}
