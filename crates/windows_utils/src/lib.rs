pub mod modules {
    pub mod archive;
    pub mod env_var;
    pub mod file_metadata;
    pub mod file_viewer;
    pub mod icon;
    pub mod open;
    pub mod path_shim;
    pub mod pe;
    pub mod shortcut;
    pub mod system_info;
}

pub mod error;
pub(crate) mod prelude;

pub use modules::*;
