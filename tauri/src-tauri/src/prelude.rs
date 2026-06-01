pub(crate) use std::path::{Path, PathBuf};

pub(crate) use appporter_utils::channel::OptionalSender;
pub(crate) use specta::specta;
pub(crate) use tauri::{AppHandle, Emitter, command};
pub(crate) use thiserror::Error;

pub(crate) use crate::{
    commands::{forward_channel, forward_channel_with_name},
    error::{CommandResult, MapCommandError},
};

pub(crate) type Result<T> = CommandResult<T>;
