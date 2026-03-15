pub(crate) use inner::is_entry_supported;
pub use inner::{Entries, EntryInput, ModeratorResponse, resolve};

mod inner {
    use std::collections::HashMap;

    use serde_json::Value as JsonValue;

    use crate::{
        porter::{Metadata, Porter, PorterDatabase, js::JsPorter},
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

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    #[serde(tag = "type")]
    pub enum Entry {
        File(FileEntry),
        Dir(DirEntry),
        Archive(ArchiveEntry),
        Url(UrlEntry),
        AppName(AppNameEntry),

        Other(OtherEntry),
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub(crate) struct ModeratorMatchedPorter {
        pub(crate) metadata: Metadata,
        pub(crate) entries: Entries,
        pub(crate) select_results: HashMap<String, JsonValue>,
        pub(crate) requires_file_viewer: bool,
    }

    #[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
    #[serde(rename_all = "snake_case")]
    pub struct ModeratorResponse {
        pub(crate) entry_input: EntryInput,
        pub(crate) matched_porters: Vec<ModeratorMatchedPorter>,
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

    fn is_archive_extension(extension: &str) -> bool {
        matches!(
            extension.to_ascii_lowercase().as_str(),
            "zip" | "7z" | "rar" | "tar" | "gz" | "bz2" | "xz" | "tgz" | "tbz2" | "txz"
        )
    }

    fn normalize_token(value: &str) -> String {
        value.trim().trim_start_matches('.').to_ascii_lowercase()
    }

    pub(crate) fn is_entry_supported(entries: &Entries, input: &EntryInput) -> bool {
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

    async fn get_entry_input(input: &str) -> Result<EntryInput> {
        let normalized = utils::validation::normalize_input(input);
        if normalized.is_empty() {
            return Err(anyhow!("Input is empty"));
        }

        if let Some(path) = utils::validation::is_file(&normalized) {
            let path_text = utils::validation::as_display_path(&path);
            let parent_path = utils::validation::path_parent(&path).unwrap_or_default();
            let name = utils::validation::path_file_name(&path).unwrap_or_default();
            let extension = utils::validation::path_extension(&path).unwrap_or_default();

            if is_archive_extension(&extension) {
                return Ok(EntryInput::Archive(ArchiveEntryInput {
                    path: path_text,
                    parent_path,
                    name,
                    password: None,
                }));
            }

            return Ok(EntryInput::File(FileEntryInput {
                path: path_text,
                parent_path,
                name,
                extension,
            }));
        }

        if let Some(path) = utils::validation::is_folder(&normalized) {
            let path_text = utils::validation::as_display_path(&path);
            let parent_path = utils::validation::path_parent(&path).unwrap_or_default();
            let name = utils::validation::path_dir_name(&path).unwrap_or_default();

            return Ok(EntryInput::Dir(DirEntryInput {
                path: path_text,
                parent_path,
                name,
            }));
        }

        if utils::validation::looks_like_web_url(&normalized) {
            let url_status = utils::validation::check_url(&normalized).await?;
            let url = if let utils::validation::UrlStatus::Valid(valid_url) = url_status {
                valid_url
            } else {
                normalized.clone()
            };
            return Ok(EntryInput::Url(UrlEntryInput { url }));
        }

        if let Some((name, version)) = utils::validation::parse_app_name(&normalized) {
            return Ok(EntryInput::AppName(AppNameEntryInput { name, version }));
        }

        Ok(EntryInput::Other(OtherEntryInput { value: normalized }))
    }

    async fn moderator(input: &str) -> Result<(EntryInput, Vec<Box<dyn Porter + Send + Sync>>)> {
        let entry_input = get_entry_input(input).await?;

        let matched = PorterDatabase::global()
            .await?
            .get_matching_porters(&entry_input)
            .await?;

        let mut matched_porters: Vec<Box<dyn Porter + Send + Sync>> =
            Vec::with_capacity(matched.len());

        for porter in matched {
            let js_porter = JsPorter::get_from_id(&porter.identifier).await?;
            matched_porters.push(Box::new(js_porter));
        }

        Ok((entry_input, matched_porters))
    }

    fn has_select_child_path(select_results: &HashMap<String, JsonValue>) -> bool {
        select_results
            .get("child_path")
            .and_then(JsonValue::as_str)
            .is_some_and(|value| !value.trim().is_empty())
    }

    pub async fn resolve(input: &str) -> Result<ModeratorResponse> {
        let (entry_input, matched_porters) = moderator(input).await?;
        let db = PorterDatabase::global().await?;

        let mut response_porters = Vec::with_capacity(matched_porters.len());

        for mut porter in matched_porters {
            let porter_id = porter.id().to_owned();

            let metadata = db
                .get_metadata(&porter_id)
                .await?
                .ok_or_else(|| anyhow!("Porter '{porter_id}' metadata not found"))?;

            let entries = db
                .get_entries(&porter_id)
                .await?
                .ok_or_else(|| anyhow!("Porter '{porter_id}' entries not found"))?;

            let select_results = porter.select(entry_input.clone()).await?;

            let needs_select = matches!(entry_input, EntryInput::Archive(_) | EntryInput::Dir(_));
            let requires_file_viewer = needs_select && !has_select_child_path(&select_results);

            response_porters.push(ModeratorMatchedPorter {
                metadata,
                entries,
                select_results,
                requires_file_viewer,
            });
        }

        Ok(ModeratorResponse {
            entry_input,
            matched_porters: response_porters,
        })
    }
}
