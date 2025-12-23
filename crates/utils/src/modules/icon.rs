use base64::{Engine as _, engine::general_purpose::STANDARD};

use crate::prelude::*;

#[derive(Debug, Error)]
pub enum IconError {
    #[error("Invalid base64 data URL format")]
    InvalidDataUrl,
    #[error("Failed to decode base64 data")]
    Decode(#[source] base64::DecodeError),
    #[error("Failed to read existing icon {path}")]
    ReadExisting {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to read icon file {path}")]
    ReadFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to write icon {path}")]
    WriteFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to decode image data")]
    ImageDecode(#[source] image::ImageError),
    #[error("Failed to encode ico")]
    IcoEncode(#[source] anyhow::Error),
    #[error("Failed to create icon file {path}")]
    CreateFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("Icon file does not exist {path}")]
    Missing { path: PathBuf },
    #[error("Failed to get file extension for {path}")]
    MissingExtension { path: PathBuf },
    #[error("Failed to extract icon from executable: {message}")]
    ExtractExecutable { message: String },
    #[error("Unsupported icon format {ext}")]
    UnsupportedFormat { ext: String },
    #[error("Failed to join blocking task")]
    Join(#[source] tokio::task::JoinError),
}

pub type IconResult<T> = Result<T, IconError>;

pub async fn from_base64(base64_data: &str, install_path: &Path) -> IconResult<String> {
    let base64_clean = if base64_data.starts_with("data:") {
        base64_data
            .split(',')
            .nth(1)
            .ok_or(IconError::InvalidDataUrl)?
            .to_owned()
    } else {
        base64_data.to_owned()
    };

    let image_data = STANDARD
        .decode(&base64_clean)
        .map_err(IconError::Decode)?;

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
        move || -> IconResult<()> {
            let img = image::load_from_memory(&image_data).map_err(IconError::ImageDecode)?;

            let resized_img = img.resize(32, 32, image::imageops::FilterType::Lanczos3);

            let rgba_img = resized_img.to_rgba8();

            let mut ico_dir = ico::IconDir::new(ico::ResourceType::Icon);
            let ico_image = ico::IconImage::from_rgba_data(32, 32, rgba_img.into_raw());
            let entry = ico::IconDirEntry::encode(&ico_image)
                .map_err(|e| IconError::IcoEncode(e.into()))?;
            ico_dir.add_entry(entry);

            let mut file = std::fs::File::create(&output_path)
                .map_err(|source| IconError::CreateFile {
                    path: output_path.clone(),
                    source,
                })?;
            ico_dir
                .write(&mut file)
                .map_err(|e| IconError::IcoEncode(e.into()))?;

            Ok(())
        }
    })
    .await
    .map_err(IconError::Join)??;

    Ok(output_path.to_string_lossy().to_string())
}

pub async fn into_base64(path: &str) -> IconResult<String> {
    let path = Path::new(&path);

    if !path.exists() {
        return Err(IconError::Missing {
            path: path.to_path_buf(),
        });
    }

    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(str::to_lowercase)
        .ok_or(IconError::MissingExtension {
            path: path.to_path_buf(),
        })?;

    match extension.as_str() {
        "exe" => {
            let raw_icon = systemicons::get_icon(&path.to_string_lossy(), 64)
                .map_err(|e| IconError::ExtractExecutable {
                    message: format!("{e:?}"),
                })?;
            Ok(format!(
                "data:image/png;base64,{}",
                STANDARD.encode(&raw_icon)
            ))
        }
        "ico" => {
            let icon_data = tokio::fs::read(&path)
                .await
                .map_err(|source| IconError::ReadFile {
                    path: path.to_path_buf(),
                    source,
                })?;
            Ok(format!(
                "data:image/x-icon;base64,{}",
                STANDARD.encode(&icon_data)
            ))
        }
        "png" => {
            let icon_data = tokio::fs::read(&path)
                .await
                .map_err(|source| IconError::ReadFile {
                    path: path.to_path_buf(),
                    source,
                })?;
            Ok(format!(
                "data:image/png;base64,{}",
                STANDARD.encode(&icon_data)
            ))
        }
        _ => Err(IconError::UnsupportedFormat { ext: extension }),
    }
}
