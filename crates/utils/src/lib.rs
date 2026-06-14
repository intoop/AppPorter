mod modules {
    pub mod compile;
    pub mod config_file;
    pub mod download;
    pub mod file;
    pub mod folder;
    pub mod id;
    pub mod size;
    pub mod validation;

    #[cfg(windows)]
    pub mod windows {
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
}
pub mod error;
pub(crate) mod prelude;

pub use modules::*;
