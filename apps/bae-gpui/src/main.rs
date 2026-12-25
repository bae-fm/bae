//! The program that starts bae's GPUI app on the platform it runs on.

#![cfg_attr(windows, windows_subsystem = "windows")]

use std::{env, io, path::PathBuf, process::ExitCode, rc::Rc};

#[cfg(all(feature = "dev-reset", unix))]
use bae_gpui::instance::dev_reset_profile;
use bae_gpui::{
    diagnostics::{self, DatadogStamps},
    instance::{launch, Edition, Launch, LaunchError, OpenRequest},
    ApplicationServices, FirstRequest,
};
use bae_gpui_bae_kit::{
    appearance_preferences::{GpuiAppearance, GpuiAppearancePreferences},
    configure_local_logging,
    fonts::load_bundled_fonts,
    restore_preference::GpuiRestorePreference,
};
use bae_gpui_services::user_defaults_codable::BrowseSortPreferences;

#[cfg(windows)]
mod windows_console;

#[cfg(bae_native_crashes)]
mod native_capture;
#[cfg(bae_native_crashes)]
mod release_diagnostics;

#[cfg(bae_native_crashes)]
use release_diagnostics::start_capture;

/// The provider sign-in and telemetry settings a release stamps. Baeium has no provider sign-in
/// and sends no telemetry, so its program carries neither.
#[cfg(not(feature = "baeium"))]
const SIGN_IN_SETTINGS: Option<&str> = option_env!("BAE_OAUTH_CONFIG");
#[cfg(not(feature = "baeium"))]
const DATADOG: Option<DatadogStamps<'static>> = Some(DatadogStamps {
    site: option_env!("BAE_DATADOG_SITE"),
    client_token: option_env!("BAE_DATADOG_CLIENT_TOKEN"),
    environment: option_env!("BAE_ENVIRONMENT"),
});
#[cfg(feature = "baeium")]
const SIGN_IN_SETTINGS: Option<&str> = None;
#[cfg(feature = "baeium")]
const DATADOG: Option<DatadogStamps<'static>> = None;

#[cfg(not(bae_native_crashes))]
fn start_capture() -> io::Result<Option<Box<dyn diagnostics::CrashCapture>>> {
    Ok(None)
}

fn main() -> io::Result<ExitCode> {
    // Before bae starts a thread, as the environment may only change while no other one reads it.
    #[cfg(windows)]
    let restarted = bae_gpui::updates::take_installer_restart();
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    #[cfg(windows)]
    if bae_gpui::updates::run_installer_hook(cfg!(bae_release), &arguments)? {
        return Ok(ExitCode::SUCCESS);
    }

    #[cfg(windows)]
    let console = windows_console::attach_to_parent();
    configure_local_logging();
    let edition = if cfg!(feature = "baeium") { Edition::Baeium } else { Edition::Bae };
    let request = env::current_dir()
        .map(|directory| OpenRequest::from_launch(directory, arguments.iter().cloned()));
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    let located =
        bae_gpui::updates::LocatedCopy::locate(bae_gpui::updates::ReleaseBuild::from_launch(
            cfg!(bae_release),
            edition,
            option_env!("BAE_VERSION"),
            option_env!("BAE_UPDATE_PUBLIC_KEY"),
        ));
    // Before the election: the install ends a player that runs from the app's folder.
    #[cfg(windows)]
    if let Ok(request) = &request {
        if located.hand_over_to_install(restarted, request) {
            log_console_failure(console);
            return Ok(ExitCode::SUCCESS);
        }
    }
    let launch = request.map_err(LaunchError::Setup).and_then(|request| launch(edition, request));
    let capture = if edition == Edition::Bae && matches!(&launch, Ok(Launch::Primary(_))) {
        start_capture()
    } else {
        Ok(None)
    };
    let telemetry = diagnostics::telemetry(
        cfg!(bae_release),
        DATADOG,
        option_env!("BAE_VERSION"),
        option_env!("BAE_GIT_COMMIT"),
    );
    let (process_diagnostics, bridge, reporter) = diagnostics::start(capture, telemetry);
    #[cfg(windows)]
    log_console_failure(console);
    let primary = match launch {
        Ok(Launch::Primary(primary)) => primary,
        Ok(Launch::Forwarded) => return Ok(ExitCode::SUCCESS),
        Err(error) => {
            diagnostics::log_failure("Hand the launch to the player", &error);
            let appearance = load_appearance(edition)
                .map(|preferences| preferences.appearance())
                .unwrap_or_default();
            return fail_launch(edition, error, appearance, &reporter);
        }
    };
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    let updater = bae_gpui::updates::UpdateSupport::detect(located);
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    let update_service = match &updater {
        bae_gpui::updates::UpdateSupport::Installed(service) => Some(service.clone()),
        bae_gpui::updates::UpdateSupport::Off
        | bae_gpui::updates::UpdateSupport::ReleasePage(_) => None,
    };
    // The installer's taskbar identity, which the window takes.
    #[cfg(windows)]
    let installed_id = update_service.as_ref().map(|updater| updater.application_id());
    let preferences = match load_appearance(edition) {
        Ok(preferences) => preferences,
        Err(error) => {
            let error = LaunchError::Setup(error);
            return fail_launch(edition, error, GpuiAppearance::default(), &reporter);
        }
    };
    let platform = gpui_platform::current_platform(false);
    let fonts = load_bundled_fonts(platform.text_system().as_ref());
    let sorts = BrowseSortPreferences::new(preferences.edition_config());
    let restore = GpuiRestorePreference::open(preferences.edition_config());
    let build = bae_gpui::BuildStamp {
        // A release build stamps both; a development build has neither.
        version: option_env!("BAE_VERSION").unwrap_or("0.0-dev"),
        revision: option_env!("BAE_GIT_COMMIT"),
    };
    let services =
        ApplicationServices::new(home_directory(), bridge, sorts, restore, build, SIGN_IN_SETTINGS);
    // Only the launch that runs the player takes its profile: a running player receives the
    // others' files and folders.
    #[cfg(all(feature = "dev-reset", unix))]
    let dev_reset = dev_reset_profile(&arguments)?;
    #[cfg(all(feature = "dev-reset", unix))]
    let first =
        dev_reset.map_or(FirstRequest::Discover, |profile| FirstRequest::DevReset { profile });
    #[cfg(not(all(feature = "dev-reset", unix)))]
    let first = FirstRequest::Discover;
    let primary = Rc::new(primary);
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    let updates = {
        let reporter = reporter.clone();
        move |cx: &mut gpui::App| updater.into_check(reporter, cx)
    };
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    let updates = |_: &mut gpui::App| None;
    let status = bae_gpui::run(
        gpui::Application::with_platform(platform),
        primary.clone(),
        edition,
        services,
        reporter,
        updates,
        move |cx, services, reporter, alert, updates| {
            #[cfg(windows)]
            let app_id = installed_id.as_deref().unwrap_or_else(|| edition.app_id());
            #[cfg(not(windows))]
            let app_id = edition.app_id();
            cx.set_app_identity(app_id, edition.name());
            cx.set_global(preferences);
            bae_gpui::open_window(cx, fonts, reporter, services, alert, first, updates)
        },
    );
    process_diagnostics.finish();
    #[cfg(any(target_os = "linux", target_os = "windows"))]
    if let Some(service) = update_service {
        if let Err(error) = service.apply_after_exit() {
            diagnostics::log_failure("Start the update installer", &error);
        }
    }
    drop(primary);
    Ok(ExitCode::from(status))
}

/// Logs that bae could not attach to the console of the program that started it.
#[cfg(windows)]
fn log_console_failure(attached: io::Result<()>) {
    if let Err(error) = attached {
        diagnostics::log_failure("Attach to the parent console", &error);
    }
}

/// Says in a window of its own why bae can't start, and ends the launch once the person closes it.
fn fail_launch(
    edition: Edition,
    error: LaunchError,
    appearance: GpuiAppearance,
    reporter: &diagnostics::Reporter,
) -> io::Result<ExitCode> {
    bae_gpui::show_launch_error(edition, &error, appearance, reporter);
    Err(io::Error::other(error))
}

/// The appearance preferences in the edition's configuration directory, or why there is none.
fn load_appearance(edition: Edition) -> io::Result<GpuiAppearancePreferences> {
    config_directory(edition.name())
        .map(|directory| GpuiAppearancePreferences::open(&directory))
        .inspect_err(|error| diagnostics::log_failure("Find the configuration directory", error))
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
