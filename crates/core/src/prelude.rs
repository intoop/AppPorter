pub(crate) use std::path::{Path, PathBuf};

pub(crate) use appporter_utils as utils;
pub(crate) use appporter_utils::channel::OptionalSender;
#[cfg(windows)]
pub(crate) use appporter_utils::windows::types::Scope;
pub(crate) use async_trait::async_trait;
pub(crate) use serde::{Deserialize, Serialize};
pub(crate) use specta::Type;

pub(crate) use crate::error::{CoreError, MapCoreError as _, OptionCoreError as _, Result};
