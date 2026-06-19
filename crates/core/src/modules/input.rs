use crate::prelude::*;

#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(default)]
pub struct Inputs {
    pub(crate) file: Option<FileInput>,
    pub(crate) dir: Option<DirInput>,
    pub(crate) archive: Option<ArchiveInput>,
    pub(crate) url: Option<UrlInput>,
    pub(crate) name: Option<NameInput>,

    pub(crate) other: Option<OtherInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FileInput {
    pub(crate) extensions: Vec<String>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DirInput {}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ArchiveInput {}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UrlInput {}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NameInput {
    pub(crate) supported_names: Vec<String>,
    pub(crate) support_search_fn: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OtherInput {}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
#[serde(tag = "type")]
pub enum InputValue {
    File(FileInputValue),
    Dir(DirInputValue),
    Archive(ArchiveInputValue),
    Url(UrlInputValue),
    Name(NameInputValue),

    Other(OtherInputValue),
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FileInputValue {
    pub(crate) path: String,
    pub(crate) parent_path: String,
    pub(crate) name: String,
    pub(crate) extension: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveInputValue {
    pub(crate) path: String,
    pub(crate) parent_path: String,
    pub(crate) name: String,
    pub(crate) password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct DirInputValue {
    pub(crate) path: String,
    pub(crate) parent_path: String,
    pub(crate) name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UrlInputValue {
    pub(crate) url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct NameInputValue {
    pub(crate) name: String,
    pub(crate) version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct OtherInputValue {
    pub(crate) value: String,
}

pub(crate) fn is_input_supported(entries: &Inputs, input: &InputValue) -> bool {
    fn normalize_token(value: &str) -> String {
        value.trim().trim_start_matches('.').to_ascii_lowercase()
    }

    match input {
        InputValue::File(file_input) => entries.file.as_ref().is_some_and(|file| {
            if file.extensions.is_empty() {
                return true;
            }

            let extension = normalize_token(&file_input.extension);
            file.extensions
                .iter()
                .any(|supported| normalize_token(supported) == extension)
        }),
        InputValue::Dir(_) => entries.dir.is_some(),
        InputValue::Archive(_) => entries.archive.is_some(),
        InputValue::Url(_) => entries.url.is_some(),
        InputValue::Name(name_input) => entries.name.as_ref().is_some_and(|input| {
            if input.supported_names.is_empty() {
                return true;
            }

            let target = name_input.name.trim().to_ascii_lowercase();
            input
                .supported_names
                .iter()
                .any(|name| name.trim().to_ascii_lowercase() == target)
        }),
        InputValue::Other(_) => entries.other.is_some(),
    }
}

pub async fn get_input_value(input: &str) -> Option<InputValue> {
    fn is_archive_extension(extension: &str) -> bool {
        matches!(
            extension.to_ascii_lowercase().as_str(),
            "zip" | "7z" | "rar" | "tar" | "gz" | "bz2" | "xz" | "tgz" | "tbz2" | "txz"
        )
    }

    let normalized = utils::validation::normalize_input(input);
    if normalized.is_empty() {
        return None;
    }

    if let Some(path) = utils::validation::is_file(&normalized) {
        let path_text = utils::validation::as_display_path(&path);
        let parent_path = utils::validation::path_parent(&path)?;
        let name = utils::validation::path_file_name(&path)?;
        let extension = utils::validation::path_extension(&path)?;

        if is_archive_extension(&extension) {
            return Some(InputValue::Archive(ArchiveInputValue {
                path: path_text,
                parent_path,
                name,
                password: None,
            }));
        }

        return Some(InputValue::File(FileInputValue {
            path: path_text,
            parent_path,
            name,
            extension,
        }));
    }

    if let Some(path) = utils::validation::is_folder(&normalized) {
        let path_text = utils::validation::as_display_path(&path);
        let parent_path = utils::validation::path_parent(&path)?;
        let name = utils::validation::path_dir_name(&path)?;

        return Some(InputValue::Dir(DirInputValue {
            path: path_text,
            parent_path,
            name,
        }));
    }

    if utils::validation::looks_like_web_url(&normalized) {
        let url_status = utils::validation::check_url(&normalized).await.ok()?;
        let url = if let utils::validation::UrlStatus::Valid(valid_url) = url_status {
            valid_url
        } else {
            normalized.clone()
        };
        return Some(InputValue::Url(UrlInputValue { url }));
    }

    if let Some((name, version)) = utils::validation::parse_name(&normalized) {
        return Some(InputValue::Name(NameInputValue { name, version }));
    }

    None
}
