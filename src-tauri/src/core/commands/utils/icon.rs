use base64::{Engine, engine::general_purpose::STANDARD};

use crate::prelude::*;

pub(crate) async fn convert_base64_to_ico(
    base64_data: &str,
    install_path: &Path,
) -> Result<String> {
    let base64_clean = if base64_data.starts_with("data:") {
        base64_data
            .split(',')
            .nth(1)
            .ok_or(err!("Invalid base64 data URL format"))?
            .to_owned()
    } else {
        base64_data.to_owned()
    };

    let image_data = STANDARD
        .decode(&base64_clean)
        .map_err(|e| err!("Failed to decode base64 data: {}", e))?;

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
            ico_dir.add_entry(ico::IconDirEntry::encode(&ico_image)?);

            let mut file = std::fs::File::create(&output_path)?;
            ico_dir.write(&mut file)?;

            Ok(())
        }
    })
    .await??;

    Ok(output_path.to_string_lossy().to_string())
}
