use specta_typescript as _;

mod modules {
    pub mod app;
    pub mod draft;
    pub mod inputs;
    pub mod operation;
    pub mod porter;
    pub mod preferences;
    pub(crate) mod transaction;
}
pub mod error;
pub(crate) mod prelude;

pub use modules::*;
