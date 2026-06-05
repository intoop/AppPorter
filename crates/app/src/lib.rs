pub mod modules {
    pub mod cli;
    pub mod exit;
    pub mod settings;
    pub mod tracing;
    #[cfg(windows)]
    pub mod windows {
        pub mod context_menu;
        pub mod elevate;
        pub mod theme;
    }
}
pub mod error;
pub(crate) mod prelude;

pub use modules::*;
