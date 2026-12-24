//! Saving the Restore on launch choice from outside Settings.

use bae_gpui_bae_kit::{
    device_preferences::not_saved, restore_preference::GpuiRestorePreference, strings::Strings,
};
use bae_gpui_services::app_error_alert::AppErrorAlert;
use gpui::{App, Entity, Window};

/// Keeps the restore choice on this computer, and says in `window` when it was not saved.
pub(crate) fn choose_restore(
    restore: bool,
    preference: &Entity<GpuiRestorePreference>,
    alert: &Entity<AppErrorAlert>,
    strings: &Entity<Strings>,
    window: &Window,
    cx: &mut App,
) {
    let saved = preference.update(cx, |preference, cx| preference.choose(restore, cx));
    let Err((path, error)) = saved else { return };
    let error = not_saved(&path, &error, strings.read(cx));
    let window = window.window_handle().window_id();
    alert.update(cx, |alert, cx| alert.report(window, error, None, cx));
}
