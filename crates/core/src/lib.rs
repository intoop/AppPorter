use specta_typescript as _;

mod modules {
    pub mod config;
    pub mod input;
    pub mod instance;
    pub mod operation;
    pub mod plugin;
    pub mod preferences;
    pub mod resource;
    pub(crate) mod task;
    pub(crate) mod transaction;
}
pub mod error;
pub(crate) mod prelude;

pub use modules::*;
