pub(crate) use inner::is_entry_supported;
pub use inner::{Entries, EntryInput, get_entry_input, get_matching_porters};

mod inner {
    use crate::{
        porter::{Porter as _, PorterDatabase, PorterDto, js::JsPorter},
        prelude::*,
    };

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
    #[serde(rename_all = "snake_case")]
    pub struct Entries {
        pub(crate) file: Option<FileEntry>,
        pub(crate) dir: Option<DirEntry>,
        pub(crate) archive: Option<ArchiveEntry>,
        pub(crate) url: Option<UrlEntry>,
        pub(crate) app_name: Option<AppNameEntry>,

        pub(crate) other: Option<OtherEntry>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
    #[serde(rename_all = "snake_case")]
    pub(crate) struct FileEntry {
        pub(crate) supported_extensions: Vec<String>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy, Default)]
    #[serde(rename_all = "snake_case")]
    pub(crate) struct DirEntry {}

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy, Default)]
    #[serde(rename_all = "snake_case")]
    pub(crate) struct ArchiveEntry {}

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy, Default)]
    #[serde(rename_all = "snake_case")]
    pub(crate) struct UrlEntry {}

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Default)]
    #[serde(rename_all = "snake_case")]
    pub(crate) struct AppNameEntry {
        pub(crate) supported_app_names: Vec<String>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy, Default)]
    #[serde(rename_all = "snake_case")]
    pub(crate) struct OtherEntry {}

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    #[serde(tag = "type")]
    pub enum EntryInput {
        File(FileEntryInput),
        Dir(DirEntryInput),
        Archive(ArchiveEntryInput),
        Url(UrlEntryInput),
        AppName(AppNameEntryInput),

        Other(OtherEntryInput),
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct FileEntryInput {
        pub(crate) path: String,
        pub(crate) parent_path: String,
        pub(crate) name: String,
        pub(crate) extension: String,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct ArchiveEntryInput {
        pub(crate) path: String,
        pub(crate) parent_path: String,
        pub(crate) name: String,
        pub(crate) password: Option<String>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct DirEntryInput {
        pub(crate) path: String,
        pub(crate) parent_path: String,
        pub(crate) name: String,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct UrlEntryInput {
        pub(crate) url: String,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct AppNameEntryInput {
        pub(crate) name: String,
        pub(crate) version: Option<String>,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct OtherEntryInput {
        pub(crate) value: String,
    }

    pub(crate) fn is_entry_supported(entries: &Entries, input: &EntryInput) -> bool {
        fn normalize_token(value: &str) -> String {
            value.trim().trim_start_matches('.').to_ascii_lowercase()
        }

        match input {
            EntryInput::File(file_input) => entries.file.as_ref().is_some_and(|file| {
                if file.supported_extensions.is_empty() {
                    return true;
                }

                let extension = normalize_token(&file_input.extension);
                file.supported_extensions
                    .iter()
                    .any(|supported| normalize_token(supported) == extension)
            }),
            EntryInput::Dir(_) => entries.dir.is_some(),
            EntryInput::Archive(_) => entries.archive.is_some(),
            EntryInput::Url(_) => entries.url.is_some(),
            EntryInput::AppName(app_name_input) => entries.app_name.as_ref().is_some_and(|entry| {
                if entry.supported_app_names.is_empty() {
                    return true;
                }

                let target = app_name_input.name.trim().to_ascii_lowercase();
                entry
                    .supported_app_names
                    .iter()
                    .any(|name| name.trim().to_ascii_lowercase() == target)
            }),
            EntryInput::Other(_) => entries.other.is_some(),
        }
    }

    pub async fn get_entry_input(input: &str) -> Option<EntryInput> {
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
                return Some(EntryInput::Archive(ArchiveEntryInput {
                    path: path_text,
                    parent_path,
                    name,
                    password: None,
                }));
            }

            return Some(EntryInput::File(FileEntryInput {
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

            return Some(EntryInput::Dir(DirEntryInput {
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
            return Some(EntryInput::Url(UrlEntryInput { url }));
        }

        if let Some((name, version)) = utils::validation::parse_app_name(&normalized) {
            return Some(EntryInput::AppName(AppNameEntryInput { name, version }));
        }

        None
    }

    pub async fn get_matching_porters(entry_input: EntryInput) -> Option<Vec<PorterDto>> {
        let matched = PorterDatabase::global()
            .await
            .ok()?
            .get_matching_porters(&entry_input)
            .await
            .ok()?;

        let mut matched_porters: Vec<PorterDto> = Vec::with_capacity(matched.len());

        for porter in matched {
            let js_porter = JsPorter::from_id(&porter.identifier).await.ok()?;
            matched_porters.push(js_porter.to_dto());
        }

        Some(matched_porters)
    }
}
