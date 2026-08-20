use crate::prelude::*;
use appporter_shared::types::ExecutableType;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use pelite::{
    FileMap, PeFile, Wrap,
    image::{IMAGE_SUBSYSTEM_WINDOWS_CUI, IMAGE_SUBSYSTEM_WINDOWS_GUI},
};

#[derive(Debug, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Details {
    pub name: String,
    pub version: String,
    pub publisher: String,
    pub icon: String,
    pub executable_type: ExecutableType,
}

#[tracing::instrument]
pub async fn get_details(path: &Path) -> Result<Details> {
    if !path.exists() {
        return Error::FileNotFound.log();
    }

    let owned_path = path.to_owned();
    let details = tokio::task::spawn_blocking(move || -> Result<_> {
        let map = FileMap::open(&owned_path)?;
        let pe = PeFile::from_bytes(&map)?;

        let subsystem = match pe.optional_header() {
            Wrap::T32(header) => header.Subsystem,
            Wrap::T64(header) => header.Subsystem,
        };

        let executable_type = match subsystem {
            IMAGE_SUBSYSTEM_WINDOWS_GUI => ExecutableType::Gui,
            IMAGE_SUBSYSTEM_WINDOWS_CUI => ExecutableType::Cli,
            _ => ExecutableType::default(),
        };

        let resources = pe.resources().ok();

        let icon = resources
            .and_then(|resources| resources.icons().flatten().next())
            .and_then(|(_, group)| {
                let mut buffer = Vec::new();
                group.write(&mut buffer).ok()?;
                Some(format!(
                    "data:image/x-icon;base64,{}",
                    STANDARD.encode(&buffer)
                ))
            })
            .code(Error::IconExtractionFailed)?;

        let Some(version_info) = resources.and_then(|resources| resources.version_info().ok())
        else {
            return Ok((None, None, None, executable_type, icon));
        };

        let Some(&lang) = version_info.translation().first() else {
            return Ok((None, None, None, executable_type, icon));
        };

        let value = |key: &str| {
            version_info
                .value(lang, key)
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
        };

        let name = value("ProductName")
            .or_else(|| value("FileDescription"))
            .or_else(|| {
                value("OriginalFilename").map(|value| value.trim_end_matches(".exe").to_owned())
            })
            .filter(|value| !value.is_empty());

        let version = value("ProductVersion").or_else(|| value("FileVersion"));
        let publisher = value("CompanyName").or_else(|| value("LegalCopyright"));

        Ok((name, version, publisher, executable_type, icon))
    })
    .await
    .code(Error::Unknown)??;

    let fallback_name = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();

    Ok(Details {
        name: details.0.unwrap_or(fallback_name),
        version: details.1.unwrap_or_default(),
        publisher: details.2.unwrap_or_default(),
        icon: details.4,
        executable_type: details.3,
    })
}
