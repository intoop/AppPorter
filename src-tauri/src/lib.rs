pub mod commands;
pub mod configs;
pub mod core;
pub mod library;
pub mod operations;
pub mod utils;

pub mod prelude;

pub const SUPPORTED_EXTENSIONS: [&str; 8] = ["zip", "7z", "rar", "tar", "gz", "bz2", "xz", "cab"];
