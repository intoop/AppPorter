pub mod compile;
pub mod runtime;
pub mod sdk;

use serde_json::Value;

use crate::prelude::*;

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct Porter {
    pub metadata: Metadata,
    pub entries: Entries,
    pub config: Config,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct Metadata {
    pub name: String,
    pub icon: Option<String>,
    pub version: String,
    pub author: String,
    pub description: String,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct Entries {
    pub archive: ArchiveEntry,
    pub dir: DirEntry,
    pub executable: ExecutableEntry,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct ArchiveEntry {
    pub enable_select: bool,
    pub folder_only: bool,
    pub filter_extensions: Vec<String>,
    pub select_extensions: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct DirEntry {
    pub enable_select: bool,
    pub folder_only: bool,
    pub filter_extensions: Vec<String>,
    pub select_extensions: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
#[serde(rename_all = "snake_case")]
pub struct ExecutableEntry {}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
#[serde(tag = "type")]
pub enum EntryInput {
    Archive(ArchiveEntryInput),
    Dir(DirEntryInput),
    Executable(ExecutableEntryInput),
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct ArchiveEntryInput {
    pub archive_path: String,
    pub password: Option<String>,
    pub selected_path: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct DirEntryInput {
    pub path: String,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct ExecutableEntryInput {
    pub path: String,
}
#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct Config {
    pub all: Vec<Section>,
    pub archive: Vec<Section>,
    pub dir: Vec<Section>,
    pub executable: Vec<Section>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct Section {
    pub name: String,
    pub config: Vec<Input>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub struct Input {
    pub name: String,
    pub label: String,
    pub r#type: InputType,
    pub default: Option<Value>,
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum InputType {
    String,
    Number,
    Bool,
    Path,
    Select(SelectInput),
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type)]
#[serde(rename_all = "snake_case")]
pub enum SelectInput {
    Scope,
    Custom(SelectType, Vec<String>),
}

#[derive(Debug, Deserialize, Serialize, Clone, PartialEq, Eq, Type, Copy)]
#[serde(rename_all = "snake_case")]
pub enum SelectType {
    Single,
    Multiple,
}
