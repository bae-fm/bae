//! The program that starts bae's GPUI app on the platform it runs on.

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::{env, io, path::PathBuf, process::ExitCode};

use bae_gpui::{
    diagnostics,
    instance::{launch, Edition, Launch, LaunchError, OpenRequest},
    AppRuntime,
};
use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearancePreferences, configure_local_logging,
    fonts::load_bundled_fonts,
};

#[cfg(windows)]
mod windows_console;

#[cfg(bae_native_crashes)]
mod native_capture;
#[cfg(bae_native_crashes)]
mod release_diagnostics;

#[cfg(bae_native_crashes)]
use release_diagnostics::start_capture;

#[cfg(not(bae_native_crashes))]
fn start_capture() -> io::Result<Option<Box<dyn diagnostics::CrashCapture>>> {
    Ok(None)
}

fn main() -> io::Result<ExitCode> {
    #[cfg(windows)]
    let console = windows_console::attach_to_parent();
    configure_local_logging();
    let edition = if cfg!(feature = "baeium") { Edition::Baeium } else { Edition::Bae };
    let arguments = env::args_os().skip(1);
    let launch = env::current_dir()
        .map_err(LaunchError::Setup)
        .and_then(|directory| launch(edition, OpenRequest::from_launch(directory, arguments)));
    let capture = if edition == Edition::Bae && matches!(&launch, Ok(Launch::Primary(_))) {
        start_capture()
    } else {
        Ok(None)
    };
    let (process_diagnostics, reporter) = diagnostics::start(capture);
    #[cfg(windows)]
    if let Err(error) = console {
        diagnostics::log_failure("Attach to the parent console", &error);
    }
    let primary = match launch {
        Ok(Launch::Primary(primary)) => primary,
        Ok(Launch::Forwarded) => return Ok(ExitCode::SUCCESS),
        Err(error) => {
            diagnostics::log_failure("Hand the launch to the player", &error);
            let appearance = load_appearance(edition)
                .map(|preferences| preferences.appearance())
                .unwrap_or_default();
            bae_gpui::show_launch_error(edition, &error, appearance, &reporter);
            return Err(io::Error::other(error));
        }
    };
    let preferences = load_appearance(edition)?;
    let platform = gpui_platform::current_platform(false);
    let fonts = load_bundled_fonts(platform.text_system().as_ref());
    let runtime = AppRuntime::application(home_directory(), process_diagnostics.bridge());
    let status = bae_gpui::run(
        gpui::Application::with_platform(platform),
        primary,
        edition,
        runtime,
        reporter,
        move |cx, runtime, reporter| {
            cx.set_global(preferences);
            bae_gpui::open_window(cx, fonts, reporter, runtime)
        },
    );
    Ok(ExitCode::from(status))
}

fn load_appearance(edition: Edition) -> io::Result<GpuiAppearancePreferences> {
    config_directory(edition.name())
        .and_then(|directory| GpuiAppearancePreferences::open(&directory))
        .inspect_err(|error| diagnostics::log_failure("Load appearance preferences", error))
}

fn home_directory() -> io::Result<PathBuf> {
    let variable = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    env::var_os(variable).map(PathBuf::from).filter(|path| path.is_absolute()).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            format!("Could not find the home directory in {variable}"),
        )
    })
}

fn config_directory(edition: &str) -> io::Result<PathBuf> {
    let absolute_env =
        |variable| env::var_os(variable).map(PathBuf::from).filter(|path| path.is_absolute());
    let config = match env::consts::OS {
        "windows" => absolute_env("APPDATA").ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "Could not find the app configuration directory in APPDATA",
            )
        })?,
        "macos" => home_directory()?.join("Library").join("Application Support"),
        _ => match absolute_env("XDG_CONFIG_HOME") {
            Some(config) => config,
            None => home_directory()?.join(".config"),
        },
    };
    Ok(config.join(edition))
}
