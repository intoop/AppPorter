pub(crate) mod icon;

use crate::prelude::*;
use appporter_shared::types::ExecutableType;
use tokio::sync::oneshot;

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Config(pub(crate) Vec<Section>);

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Section {
    pub(crate) id: Option<String>,
    pub(crate) fields: Vec<Field>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Field {
    pub(crate) id: String,
    pub(crate) r#type: FieldType,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum FieldType {
    String {
        default: Option<String>,
    },
    Number {
        default: Option<i32>,
    },
    Bool {
        default: Option<bool>,
    },
    Select {
        r#type: SelectType,
        options: Vec<String>,
        expended: bool,
        default: Option<String>,
    },
    Icon {
        default: Option<String>,
    },
    ChildPath {
        extensions: Vec<String>,
        default: Option<String>,
    },
    ExecutableType {
        default: Option<ExecutableType>,
    },
    Scope {
        default: Option<Scope>,
    },
    Path {
        default: Option<PathBuf>,
    },
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub(crate) enum SelectType {
    Single,
    Multiple,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ConfigValue {
    String(String),
    Number(i32),
    Bool(bool),
    Select(Vec<String>),
    Icon(String),
    ChildPath(String),
    ExecutableType(ExecutableType),
    Scope(Scope),
    Path(PathBuf),
}

impl appporter_utils::conv::Conv<SelectType> for SelectType {
    fn conv(self) -> SelectType {
        self
    }
}

macro_rules! config {
    ([$($body:tt)*]) => {
        $crate::config::Config(appporter_utils::lit!([$($body)*]))
    };
}

pub(crate) use config;

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ConfigPagePayload {
    pub id: Uuid,
    pub config: Config,
}

#[derive(Debug)]
pub struct ConfigPageRequest {
    pub payload: ConfigPagePayload,
    pub response: oneshot::Sender<ConfigValue>,
}

#[derive(Debug, Clone, Serialize, Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ConfigValuePayload {
    pub id: Uuid,
    pub config_value: ConfigValue,
}
