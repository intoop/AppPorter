pub(crate) use std::path::PathBuf;

pub(crate) use app_porter_shared::mpsc::OptionalSender;
pub(crate) use specta::specta;
pub(crate) use tauri::{AppHandle, Emitter, command};
pub(crate) use thiserror::Error;

pub(crate) use crate::commands::error::{CommandResult, MapCommandError};

pub(crate) type Result<T> = CommandResult<T>;
