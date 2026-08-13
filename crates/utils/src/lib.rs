mod modules {
    pub mod config_file;
    pub mod download;
    pub mod validation;

    #[cfg(windows)]
    pub mod windows {
        pub mod archive;
        pub mod exe_details;
        pub mod file_viewer;
        pub mod icon;
        pub mod open;
        pub mod shortcut;
    }
}
pub mod error;
pub(crate) mod prelude;

pub use modules::*;
