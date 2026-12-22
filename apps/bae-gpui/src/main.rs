//! The program that starts bae's GPUI app on the platform it runs on.

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::{env, io, path::PathBuf, process::ExitCode};

use bae_gpui::{
    diagnostics,
    instance::{launch, Edition, Launch, LaunchError, OpenRequest},
};
use bae_gpui_bae_kit::{
    appearance_preferences::GpuiAppearancePreferences, diagnostics::report_message,
    fonts::load_bundled_fonts, strings::MessageBugs,
};

#[cfg(windows)]
mod windows_console;

fn main() -> io::Result<ExitCode> {
    #[cfg(windows)]
    let console = windows_console::attach_to_parent();
    let _diagnostics = diagnostics::start();
    #[cfg(windows)]
    if let Err(error) = console {
        diagnostics::log_failure("Attach to the parent console", &error);
    }

    let arguments = env::args_os().skip(1);
    #[cfg(windows)]
    let arguments = {
        let mut arguments = arguments.peekable();
        if arguments.peek().is_some_and(|argument| {
            matches!(
                argument.as_encoded_bytes(),
                b"--veloapp-install"
                    | b"--veloapp-updated"
                    | b"--veloapp-obsolete"
                    | b"--veloapp-uninstall"
            )
        }) {
            tracing::debug!("the installer hook does not start a player");
            return Ok(());
        }
        arguments
    };
    let (edition, primary) = {
        let edition = if cfg!(feature = "baeium") { Edition::Baeium } else { Edition::Bae };
        let launch = env::current_dir()
            .map_err(LaunchError::Setup)
            .and_then(|directory| launch(edition, OpenRequest::from_launch(directory, arguments)));
        match launch {
            Ok(Launch::Primary(primary)) => (edition, std::rc::Rc::new(primary)),
            Ok(Launch::Forwarded) => return Ok(ExitCode::SUCCESS),
            Err(error) => {
                diagnostics::log_failure("Hand the launch to the player", &error);
                bae_gpui::show_launch_error(edition, &error);
                return Err(io::Error::other(error));
            }
        }
    };
    let preferences = config_directory(edition.name())
        .and_then(|directory| GpuiAppearancePreferences::open(&directory))
        .inspect_err(|error| diagnostics::log_failure("Load appearance preferences", error))?;
    let platform = gpui_platform::current_platform(false);
    let fonts = load_bundled_fonts(platform.text_system().as_ref());
    let status = bae_gpui::run(gpui::Application::with_platform(platform), primary, edition, move |cx| {
        cx.set_global(preferences);
        bae_gpui::open_window(cx, fonts, MessageBugs::new(report_message))
    });
    Ok(ExitCode::from(status))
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
