pub mod icon;

use crate::{
    instance::ExecutableType,
    prelude::*,
    resource::windows::fs::{RelPath, ResPath},
};
pub use appporter_macros::config;
use tokio::sync::oneshot;

pub(crate) async fn request(config: Config) -> Result<Vec<ConfigValue>> {
    todo!()
}

#[derive(Debug, Clone)]
pub(crate) struct Config(pub(crate) Vec<Section>);

#[derive(Debug, Clone)]
pub(crate) struct Section {
    pub(crate) id: Option<String>,
    pub(crate) fields: Vec<Field>,
}

#[derive(Debug, Clone)]
pub(crate) struct Field {
    pub(crate) id: String,
    pub(crate) r#type: FieldType,
}

#[derive(Debug, Clone)]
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
        expanded: bool,
        default: Option<String>,
    },
    Icon {
        default: Option<String>,
    },
    ChildPath {
        extensions: Vec<String>,
        default: Option<RelPath>,
    },
    ExecutableType {
        default: Option<ExecutableType>,
    },
    Scope {
        default: Option<Scope>,
    },
    Path {
        default: Option<ResPath>,
    },
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum SelectType {
    Single,
    Multiple,
}

#[derive(Debug, Clone)]
pub enum ConfigValue {
    String(String),
    Number(i32),
    Bool(bool),
    Select(Vec<String>),
    Icon(String),
    ChildPath(RelPath),
    ExecutableType(ExecutableType),
    Scope(Scope),
    Path(ResPath),
}

#[derive(Debug)]
pub struct ConfigRequest {
    pub(crate) payload: ConfigPayload,
    pub(crate) response: oneshot::Sender<ConfigValuePayload>,
}

#[derive(Debug, Clone)]
pub(crate) struct ConfigPayload {
    pub(crate) id: Uuid,
    pub(crate) config: Config,
}

#[derive(Debug, Clone)]
pub(crate) struct ConfigValuePayload {
    pub(crate) id: Uuid,
    pub(crate) config_values: Vec<ConfigValue>,
}
