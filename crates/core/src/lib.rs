#![allow(unused)]
use specta_typescript as _;

extern crate self as appporter_core;

mod modules {
    pub mod config;
    pub mod input;
    pub mod instance;
    pub mod operation;
    pub mod porter;
    pub mod preferences;
    pub(crate) mod provider;
    pub mod resource;
    pub mod source;
    pub(crate) mod task;
    pub(crate) mod transaction;
}
pub mod error;
pub(crate) mod prelude;

pub use modules::*;
