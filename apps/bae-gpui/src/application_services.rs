use std::{
    cell::OnceCell,
    io,
    path::PathBuf,
    rc::Rc,
    sync::{Arc, OnceLock},
};

use bae_gpui_bae_kit::{
    restore_preference::GpuiRestorePreference, BridgeAppDir, BridgeDiagnostics, BridgeHost,
    BridgeTelemetryEvent, BugReporter,
};
use bae_gpui_bae_kit_services::{BaeHost, HostStartError, LaunchProblems};
use bae_gpui_services::{
    network_names::NetworkNames, oauth_linking::OAuthLinking, scanner_camera::system_camera,
    this_computer::ThisComputer, user_defaults_codable::BrowseSortPreferences,
};
use bae_gpui_settings_window::BuildStamp;
use gpui::{App, AppContext, BackgroundExecutor, Task};

use crate::{diagnostics::log_failure, library_lifecycle::HostServices};

/// The provider sign-in settings the build supplies. Baeium has no provider sign-in.
#[cfg(not(feature = "baeium"))]
const SIGN_IN_SETTINGS: Option<&str> = option_env!("BAE_OAUTH_CONFIG");
#[cfg(feature = "baeium")]
const SIGN_IN_SETTINGS: Option<&str> = None;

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
}

impl ApplicationServices {
    pub fn new(
        home: io::Result<PathBuf>,
        diagnostics: Arc<BridgeDiagnostics>,
        sorts: BrowseSortPreferences,
        restore: GpuiRestorePreference,
        build: BuildStamp,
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
        reporter: Arc<dyn BugReporter>,
        cx: &mut App,
    ) -> HostServices<BridgeHost> {
        self.over_host
            .get_or_init(|| {
                let launch_problems = register_sign_in(&host);
                let diagnostics = self.diagnostics.clone();
                let report_screen = Rc::new(move |screen| {
                    diagnostics.event(BridgeTelemetryEvent::ScreenOpened { screen })
                });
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
                        network_names: Rc::new(|interfaces, cx| {
                            cx.background_spawn(NetworkNames::read(interfaces))
                        }),
                    },
                    self.build,
                    cx,
                )
            })
            .clone()
    }
}

fn register_sign_in(host: &BridgeHost) -> LaunchProblems {
    match OAuthLinking::load(SIGN_IN_SETTINGS) {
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
