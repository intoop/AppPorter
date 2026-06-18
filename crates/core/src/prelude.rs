pub(crate) use std::path::{Path, PathBuf};

pub(crate) use appporter_shared::channel::OptionalSender;
#[cfg(windows)]
pub(crate) use appporter_shared::types::Scope;
pub(crate) use appporter_utils as utils;
pub(crate) use async_trait::async_trait;
pub(crate) use serde::{Deserialize, Serialize};
pub(crate) use specta::Type;
pub(crate) use uuid::Uuid;

pub(crate) use crate::error::{
    CoreError, ErrorCode as _, MapCoreError as _, OptionCoreError as _, Result,
};
