pub mod modules {
    pub mod integration {
        pub mod cli;
        pub mod exit;

        #[cfg(windows)]
        pub mod windows {
            pub mod context_menu;
            pub mod elevate;
            pub mod theme;
        }
    }
    pub mod settings;
    pub mod tracing;
}
pub mod error;
pub(crate) mod prelude;

pub use modules::*;
