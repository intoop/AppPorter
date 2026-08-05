use serde_json::Value as JsonValue;

use crate::prelude::*;

#[derive(Debug, Clone, Default, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct Config(Vec<Section>);

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
struct Section {
    label_key: Option<String>,
    config: Vec<Field>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
struct Field {
    name: String,
    label_key: Option<String>,
    r#type: FieldType,
    default: Option<JsonValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
enum FieldType {
    String,
    Number,
    Bool,
    Select(SelectField),

    Subdirectory(SubdirectoryField),
    ExecutableType,
    Scope,
    Path,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
struct SelectField {
    r#type: SelectType,
    options: Vec<String>,
    expended_by_default: bool,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
enum SelectType {
    Single,
    Multiple,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
struct SubdirectoryField {
    extensions: Vec<String>,
    expended_by_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ConfigValue(pub JsonValue);
