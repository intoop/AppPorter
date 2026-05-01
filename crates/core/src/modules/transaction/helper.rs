#[cfg(windows)]
#[path = "helpers/windows.rs"]
pub(crate) mod definitions;

#[cfg(not(windows))]
pub(super) mod definitions {}
