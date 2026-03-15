pub(crate) use std::path::{Path, PathBuf};

pub(crate) use anyhow::anyhow;
pub(crate) use appporter_utils::mpsc::OptionalSender;
pub(crate) use specta::specta;
pub(crate) use tauri::{AppHandle, Emitter, command};
pub(crate) use thiserror::Error;

pub(crate) use crate::commands::{
    error::{CommandResult, MapCommandError},
    forward_channel, forward_channel_with_name,
};

pub(crate) type Result<T> = CommandResult<T>;
