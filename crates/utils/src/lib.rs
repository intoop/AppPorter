mod modules {
    pub mod channel;
    pub mod compile;
    pub mod config_file;
    pub mod download;
    pub mod file;
    pub mod folder;
    pub mod id;
    pub mod size;
    pub mod types;
    pub mod validation;

    #[cfg(windows)]
    pub mod windows;
}
pub(crate) mod error;
pub(crate) mod prelude;

pub use modules::*;
