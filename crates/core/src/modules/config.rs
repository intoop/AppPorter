pub mod icon;

use crate::{
    config::icon::Icon,
    instance::ExecutableType,
    prelude::*,
    resource::windows::fs::{RelPath, ResPath},
};
pub use appporter_macros::config;
use std::sync::{RwLock, mpsc};

static HANDLER: RwLock<Option<Box<dyn Fn(ConfigRequest) + Send + Sync>>> = RwLock::new(None);

pub fn set_handler(handler: impl Fn(ConfigRequest) + Send + Sync + 'static) {
    if let Ok(mut current) = HANDLER.write() {
        *current = Some(Box::new(handler));
    }
}

pub(crate) fn request(config: Config) -> Result<Vec<ConfigValue>> {
    let (response, receiver) = mpsc::channel();

    if let Some(handler) = HANDLER
        .read()
        .code(Error::ConfigHandlerUnavailable)?
        .as_ref()
    {
        handler(ConfigRequest {
            payload: ConfigPayload {
                id: Uuid::new_v4(),
                config,
            },
            response,
        });
    } else {
        return Error::ConfigHandlerUnavailable.log();
    }

    Ok(receiver.recv().code(Error::ConfigCancelled)?.config_values)
}

#[derive(Debug, Clone)]
pub struct Config(pub Vec<Section>);

#[derive(Debug, Clone)]
pub struct Section {
    pub id: Option<String>,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone)]
pub struct Field {
    pub id: String,
    pub r#type: FieldType,
}

#[derive(Debug, Clone)]
pub enum FieldType {
    Text {
        default: Option<String>,
    },
    Number {
        default: Option<i32>,
    },
    Boolean {
        default: Option<bool>,
    },
    Select {
        r#type: SelectType,
        options: Vec<String>,
        expanded: bool,
        default: Option<String>,
    },
    Icon {
        default: Option<Icon>,
    },
    Entry {
        extensions: Vec<String>,
        entries: Vec<RelPath>,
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
pub enum SelectType {
    Single,
    Multiple,
}

#[derive(Debug, Clone)]
pub enum ConfigValue {
    Text(String),
    Number(i32),
    Boolean(bool),
    Select(Vec<String>),
    Icon(Icon),
    Entry(RelPath),
    ExecutableType(ExecutableType),
    Scope(Scope),
    Path(ResPath),
}

#[derive(Debug)]
pub struct ConfigRequest {
    pub payload: ConfigPayload,
    pub response: mpsc::Sender<ConfigValuePayload>,
}

#[derive(Debug, Clone)]
pub struct ConfigPayload {
    pub id: Uuid,
    pub config: Config,
}

#[derive(Debug, Clone)]
pub struct ConfigValuePayload {
    pub id: Uuid,
    pub config_values: Vec<ConfigValue>,
}
