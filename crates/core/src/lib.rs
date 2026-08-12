use specta_typescript as _;

mod modules {
    pub mod config;
    pub mod input;
    pub mod instance;
    pub mod operation;
    pub mod plugin;
    pub mod preferences;
    pub mod resource;
}
pub mod error;
pub(crate) mod prelude;

pub use modules::*;
