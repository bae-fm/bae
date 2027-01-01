use std::{
    cell::OnceCell,
    io,
    path::PathBuf,
    rc::Rc,
    sync::{Arc, OnceLock},
};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, restore_preference::GpuiRestorePreference, BridgeAppDir,
    BridgeDiagnostics, BridgeHost, BridgeTelemetryEvent,
};
use bae_gpui_bae_kit_services::{BaeHost, HostStartError, LaunchProblems};
use bae_gpui_services::{
    file_manager::open_in_file_manager, file_panels::pick_on_desktop, network_names::NetworkNames,
    oauth_linking::OAuthLinking, scanner_camera::system_camera, this_computer::ThisComputer,
    user_defaults_codable::BrowseSortPreferences, windows_security::windows_security_opener,
};
use bae_gpui_settings_window::BuildStamp;
use gpui::{App, AppContext, BackgroundExecutor, Task};

use crate::{diagnostics::log_failure, library_lifecycle::HostServices, release_stamps};

/// The installed application's process-wide services: what starts the host and, once it has
/// started, what is made over it.
#[derive(Clone)]
pub struct ApplicationServices {
    diagnostics: Arc<BridgeDiagnostics>,
    home: Result<String, Arc<io::Error>>,
    host: Arc<OnceLock<Result<Arc<BridgeHost>, HostStartError>>>,
    over_host: Rc<OnceCell<HostServices<BridgeHost>>>,
    sorts: BrowseSortPreferences,
    restore: GpuiRestorePreference,
    build: BuildStamp,
    sign_in: Option<&'static str>,
}

impl ApplicationServices {
    pub fn new(
        home: io::Result<PathBuf>,
        diagnostics: Arc<BridgeDiagnostics>,
        sorts: BrowseSortPreferences,
        restore: GpuiRestorePreference,
        build: BuildStamp,
        sign_in: Option<&'static str>,
    ) -> Self {
        let home = home
            .and_then(|home| {
                home.into_os_string().into_string().map_err(|path| {
                    io::Error::new(
                        io::ErrorKind::InvalidData,
                        format!("The home directory path {path:?} has invalid Unicode"),
                    )
                })
            })
            .map_err(Arc::new);
        Self {
            diagnostics,
            home,
            host: Arc::default(),
            over_host: Rc::default(),
            sorts,
            restore,
            build,
            sign_in,
        }
    }

    /// Start the process's host once, on a background thread: GPUI draws from the thread that
    /// would otherwise wait for it.
    pub(super) fn start_host(
        &self,
        background: &BackgroundExecutor,
    ) -> Task<Result<Arc<BridgeHost>, HostStartError>> {
        let (diagnostics, home, host) =
            (self.diagnostics.clone(), self.home.clone(), self.host.clone());
        background.spawn(async move {
            host.get_or_init(|| {
                let home = home.map_err(HostStartError::Home)?;
                let app_dir = BridgeAppDir::new(home).map_err(HostStartError::Directory)?;
                BaeHost::start(diagnostics, app_dir)
            })
            .clone()
        })
    }

    /// The services over the started `host`, made on the first call. The sign-in applications are
    /// registered with the host before any restore, join or sign-in can run.
    pub(super) fn over_host(
        &self,
        host: Arc<BridgeHost>,
        reporter: BugReports,
        cx: &mut App,
    ) -> HostServices<BridgeHost> {
        self.over_host
            .get_or_init(|| {
                let launch_problems = register_sign_in(&host, self.sign_in);
                let diagnostics = self.diagnostics.clone();
                let report_screen = Rc::new(move |screen| {
                    diagnostics.event(BridgeTelemetryEvent::ScreenOpened { screen })
                });
                let open_windows_security = windows_security_opener(&reporter);
                HostServices::new(
                    host,
                    reporter,
                    launch_problems,
                    self.sorts.clone(),
                    self.restore.clone(),
                    report_screen,
                    ThisComputer {
                        name: gethostname::gethostname().to_string_lossy().into_owned(),
                        scanner_camera: Rc::new(system_camera),
                        now: Rc::new(std::time::SystemTime::now),
                        time_zone: Rc::new(bae_gpui_bae_kit_services::read_device_zone),
                        network_names: Rc::new(|interfaces, cx| {
                            cx.background_spawn(NetworkNames::read(interfaces))
                        }),
                        open_folder: Rc::new(open_in_file_manager),
                        open_windows_security,
                        pick_path: Rc::new(pick_on_desktop),
                    },
                    self.build,
                    cx,
                )
            })
            .clone()
    }
}

/// Register the provider sign-in applications of `settings`, the build's sign-in stamp.
fn register_sign_in(host: &BridgeHost, settings: Option<&str>) -> LaunchProblems {
    match OAuthLinking::load(release_stamps::stamped(settings)) {
        Ok(linking) => {
            match linking {
                Some(linking) => linking.register(host),
                None => tracing::debug!(
                    target: "bae_gpui",
                    "The build supplies no sign-in settings, so provider sign-in is unavailable"
                ),
            }
            LaunchProblems::default()
        }
        Err(error) => {
            log_failure("Read provider sign-in settings", &error);
            LaunchProblems { sign_in_settings: Some(error) }
        }
    }
}
