//! The program that starts bae's GPUI app on the platform it runs on.

use std::{env, io, path::PathBuf};

use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearancePreferences,
    diagnostics::{configure_app_logging, report_launch, report_message},
    fonts::load_bundled_fonts,
    strings::MessageBugs,
};

fn main() -> io::Result<()> {
    configure_app_logging();
    let edition = if cfg!(feature = "baeium") { "baeium" } else { "bae" };
    let preferences = GpuiAppearancePreferences::open(&config_directory(edition)?)?;
    let platform = gpui_platform::current_platform(false);
    load_bundled_fonts(platform.text_system().as_ref())?;
    gpui::Application::with_platform(platform).run(|cx| {
        cx.set_global(preferences);
        let opening = bae_gpui::open_window(cx, MessageBugs::new(report_message));
        cx.spawn(async move |cx| {
            if let Err(error) = opening.await {
                report_launch(&format!("{error:#}"));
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
