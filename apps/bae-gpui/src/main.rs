//! The program that starts bae's GPUI app on the platform it runs on.

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::{env, io, path::PathBuf};

use bae_gpui::diagnostics::{
    launch_diagnostics_config, log_failure, log_startup, LocalBugReporter,
};
use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearancePreferences,
    configure_diagnostics,
    diagnostics::report_message,
    fonts::load_bundled_fonts,
    strings::MessageBugs,
};

#[cfg(windows)]
mod windows_console;

fn main() -> io::Result<()> {
    #[cfg(windows)]
    let console = windows_console::attach_to_parent();
    let (config, missing_field) = launch_diagnostics_config();
    let _diagnostics = configure_diagnostics(config, Box::new(LocalBugReporter));
    log_startup(missing_field);
    #[cfg(windows)]
    if let Err(error) = console {
        log_failure("Attach to the parent console", &error);
    }

    let edition = if cfg!(feature = "baeium") { "baeium" } else { "bae" };
    let preferences = config_directory(edition)
        .and_then(|directory| GpuiAppearancePreferences::open(&directory))
        .inspect_err(|error| log_failure("Load appearance preferences", error))?;
    let platform = gpui_platform::current_platform(false);
    load_bundled_fonts(platform.text_system().as_ref())
        .inspect_err(|error| log_failure("Load bundled fonts", error))?;
    gpui::Application::with_platform(platform).run(|cx| {
        cx.set_global(preferences);
        cx.on_app_quit(|_| async {
            tracing::info!(target: "bae_gpui", "Closing bae");
        })
        .detach();
        let opening = bae_gpui::open_window(cx, MessageBugs::new(report_message));
        cx.spawn(async move |cx| {
            if let Err(error) = opening.await {
                log_failure("Open the bae window", error.as_ref());
                cx.update(|cx| cx.quit());
            }
        })
        .detach();
        cx.activate(true);
    });
    Ok(())
}

fn config_directory(edition: &str) -> io::Result<PathBuf> {
    let home = || env::var_os("HOME").filter(|path| !path.is_empty()).map(PathBuf::from);
    let config = match env::consts::OS {
        "windows" => env::var_os("APPDATA").map(PathBuf::from),
        "macos" => home().map(|home| home.join("Library").join("Application Support")),
        _ => env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|path| path.is_absolute())
            .or_else(|| home().map(|home| home.join(".config"))),
    }
    .filter(|path| path.is_absolute())
    .ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "Could not find the app configuration directory")
    })?;
    Ok(config.join(edition))
}
