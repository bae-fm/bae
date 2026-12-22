//! The desktop's animation preference and its application to GPUI.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::DesktopMotion;
#[cfg(target_os = "windows")]
pub use windows::DesktopMotion;
