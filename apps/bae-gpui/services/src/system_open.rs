//! Hands a web address or a path to the system, which opens it with the program
//! that handles it. Linux asks its portals instead.

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "macos")]
pub(crate) use macos::system_open;
#[cfg(target_os = "windows")]
pub(crate) use windows::system_open;
