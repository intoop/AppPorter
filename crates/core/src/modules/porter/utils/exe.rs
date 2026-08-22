use crate::{instance::ExecutableType, prelude::*, resource::windows::fs::RelPath};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use pelite::{
    PeFile, Wrap,
    image::{
        IMAGE_DIRECTORY_ENTRY_RESOURCE, IMAGE_FILE_HEADER, IMAGE_SECTION_HEADER,
        IMAGE_SUBSYSTEM_WINDOWS_CUI, IMAGE_SUBSYSTEM_WINDOWS_GUI,
    },
};
use std::{io::Read as _, mem::offset_of};

#[derive(Debug, Serialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Details {
    pub name: String,
    pub version: String,
    pub publisher: String,
    pub icon: String,
    pub executable_type: ExecutableType,
}

#[tracing::instrument(skip(source))]
pub(crate) fn get_details(mut source: impl std::io::Read, path: &RelPath) -> Result<Details> {
    let mut buffer = Vec::new();
    (&mut source).take(64 * 1024).read_to_end(&mut buffer)?;

    let (start, size, pointer) = {
        let pe = PeFile::from_bytes(&buffer)?;
        let rva = pe
            .data_directory()
            .get(IMAGE_DIRECTORY_ENTRY_RESOURCE)
            .code(Error::IconExtractionFailed)?
            .VirtualAddress;
        let (index, section) = pe
            .section_headers()
            .image()
            .iter()
            .enumerate()
            .find(|(_, section)| {
                (section.VirtualAddress
                    ..section
                        .VirtualAddress
                        .wrapping_add(section.VirtualSize.max(section.SizeOfRawData)))
                    .contains(&rva)
            })
            .code(Error::IconExtractionFailed)?;
        (
            section.PointerToRawData as usize,
            section.SizeOfRawData as usize,
            pe.dos_header().e_lfanew as usize
                + size_of::<u32>()
                + size_of::<IMAGE_FILE_HEADER>()
                + pe.file_header().SizeOfOptionalHeader as usize
                + index * size_of::<IMAGE_SECTION_HEADER>()
                + offset_of!(IMAGE_SECTION_HEADER, PointerToRawData),
        )
    };

    if size > 64 * 1024 * 1024 {
        return Error::IconExtractionFailed.log();
    }

    if start > buffer.len() {
        let position = buffer.len();
        std::io::copy(
            &mut (&mut source).take((start - position) as u64),
            &mut std::io::sink(),
        )?;
        buffer
            .get_mut(pointer..pointer + size_of::<u32>())
            .code(Error::IconExtractionFailed)?
            .copy_from_slice(&u32::try_from(position).code(Error::Unknown)?.to_le_bytes());
        (&mut source).take(size as u64).read_to_end(&mut buffer)?;
    } else {
        (&mut source)
            .take((start + size).saturating_sub(buffer.len()) as u64)
            .read_to_end(&mut buffer)?;
    }

    let pe = PeFile::from_bytes(&buffer)?;

    let subsystem = match pe.optional_header() {
        Wrap::T32(header) => header.Subsystem,
        Wrap::T64(header) => header.Subsystem,
    };

    let executable_type = match subsystem {
        IMAGE_SUBSYSTEM_WINDOWS_GUI => ExecutableType::Gui,
        IMAGE_SUBSYSTEM_WINDOWS_CUI => ExecutableType::Cli,
        _ => Error::InvalidExeSubsystem.log()?,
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

    let fallback_name = path
        .segments()
        .last()
        .and_then(|segment| Path::new(segment).file_stem())
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();

    let (name, version, publisher) = resources
        .and_then(|resources| resources.version_info().ok())
        .and_then(|version_info| {
            let &lang = version_info.translation().first()?;
            let value = |key: &str| {
                version_info
                    .value(lang, key)
                    .map(|value| value.trim().to_owned())
                    .filter(|value| !value.is_empty())
            };

            Some((
                value("ProductName")
                    .or_else(|| value("FileDescription"))
                    .or_else(|| {
                        value("OriginalFilename")
                            .map(|value| value.trim_end_matches(".exe").to_owned())
                    })
                    .unwrap_or_else(|| fallback_name.clone()),
                value("ProductVersion")
                    .or_else(|| value("FileVersion"))
                    .unwrap_or_default(),
                value("CompanyName")
                    .or_else(|| value("LegalCopyright"))
                    .unwrap_or_default(),
            ))
        })
        .unwrap_or_else(|| (fallback_name.clone(), String::new(), String::new()));

    Ok(Details {
        name,
        version,
        publisher,
        icon,
        executable_type,
    })
}
