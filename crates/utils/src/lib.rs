mod modules {
    pub mod config_file;
    pub mod download;
    #[cfg(windows)]
    pub mod windows {
        pub mod exe_details;
        pub mod icon;
    }
}
pub mod error;
pub(crate) mod prelude;

pub use modules::*;
