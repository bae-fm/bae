//! Verified release updates for the Windows and Linux player.

mod app_updates;
mod installation;
#[cfg(windows)]
mod installer;
mod installer_lock;
mod notice;
mod release;
mod stage;
mod transport;

#[cfg(all(test, target_os = "linux"))]
mod tests;

use std::{fmt, io};

#[cfg(any(windows, test))]
use crate::instance::OpenRequest;
use crate::{diagnostics, instance::Edition, private_directory, release_stamps};
use bae_gpui_bae_kit::{diagnostics::AppBug, error_kind, ErrorFields, TypedError};

pub use app_updates::AppUpdates;
pub(crate) use notice::NoticeLook;
#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
pub use notice::{update_notice_for_shot, ShotUpdateNotice};

#[derive(thiserror::Error)]
pub enum UpdateError {
    #[error("The update configuration is invalid. {0}")]
    Configuration(String),
    #[error("Could not reach GitHub")]
    Network(#[from] reqwest::Error),
    #[error("Could not read an update response from GitHub")]
    NetworkBody(#[source] io::Error),
    #[error("Could not read the GitHub release listing")]
    Listing(#[source] serde_json::Error),
    #[error("The GitHub release is invalid. {0}")]
    Release(String),
    #[error("The update feed signature is invalid")]
    Signature(#[source] ed25519_dalek::SignatureError),
    #[error("The signed update feed is invalid")]
    Feed(#[source] serde_json::Error),
    #[error("The update package is invalid. {0}")]
    Package(String),
    #[error("Could not read or write update files")]
    Files(#[from] io::Error),
    #[error("Could not use the folder that bae keeps updates in")]
    Folder(#[source] io::Error),
    #[error("Could not create the folder that bae keeps updates in")]
    FolderCreation(#[source] io::Error),
    #[error("Velopack could not prepare the update")]
    Velopack(#[from] velopack::Error),
    #[error("Velopack could not start the update installer")]
    Spawn(#[source] velopack::Error),
    #[error("The update check stopped")]
    Cancelled,
}

impl fmt::Debug for UpdateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:#}", bae_gpui_bae_kit::CauseChain(self))
    }
}

impl TypedError for UpdateError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            UpdateError {
                Configuration,
                Network,
                NetworkBody,
                Listing,
                Release,
                Signature,
                Feed,
                Package,
                Files,
                Folder,
                FolderCreation,
                Velopack,
                Spawn,
                Cancelled,
            }
        ));
        match self {
            Self::NetworkBody(source)
            | Self::Files(source)
            | Self::Folder(source)
            | Self::FolderCreation(source) => source.record(fields),
            // The other causes have no typed fields.
            Self::Configuration(_)
            | Self::Network(_)
            | Self::Listing(_)
            | Self::Release(_)
            | Self::Signature(_)
            | Self::Feed(_)
            | Self::Package(_)
            | Self::Velopack(_)
            | Self::Spawn(_)
            | Self::Cancelled => {}
        }
    }
}

impl From<private_directory::OpenError> for UpdateError {
    fn from(error: private_directory::OpenError) -> Self {
        match error {
            private_directory::OpenError::Create(error) => Self::FolderCreation(error),
            private_directory::OpenError::Refused(error) => Self::Folder(error),
        }
    }
}

/// Build stamps supplied by a packaged release.
#[derive(Clone, Copy)]
pub struct ReleaseBuild {
    pub edition: Edition,
    pub version: Option<&'static str>,
    pub public_key: Option<&'static str>,
}

impl ReleaseBuild {
    /// Read the release identity stamped into the launch target.
    pub fn from_launch(
        release: bool,
        edition: Edition,
        version: Option<&'static str>,
        public_key: Option<&'static str>,
    ) -> Option<Self> {
        release.then_some(Self {
            edition,
            version: release_stamps::stamped(version),
            public_key: release_stamps::stamped(public_key),
        })
    }
}

/// The copy of bae that runs and where it is installed. A launch reads this before it elects the
/// player, and before it makes the client that checks for updates.
pub struct LocatedCopy(Option<(ReleaseCopy, Result<Location, UpdateError>)>);

impl LocatedCopy {
    /// Locate the copy that the build stamped; a development build has none.
    pub fn locate(build: Option<ReleaseBuild>) -> Self {
        Self::locate_on(build, std::env::consts::OS, std::env::consts::ARCH)
    }

    fn locate_on(build: Option<ReleaseBuild>, os: &'static str, cpu: &'static str) -> Self {
        Self(build.map(|build| {
            let copy = ReleaseCopy { edition: build.edition, os, cpu };
            (copy, Installation::locate(build, os, cpu))
        }))
    }

    /// Hand a launch during an install to the updater that opens bae once the install ends. Says
    /// whether it did, and so whether this launch ends.
    #[cfg(windows)]
    pub fn hand_over_to_install(&self, restarted: bool, request: &OpenRequest) -> bool {
        match &self.0 {
            Some((_, Ok(Location::Automatic(installation)))) => {
                installer::hand_over(installation, restarted, request, installer::start_updater)
            }
            // Only an installed copy that bae updates has installs. The update controls report
            // why a copy could not be located.
            Some((_, Ok(Location::Manual) | Err(_))) | None => false,
        }
    }
}

/// What kind of copy of bae runs, which says what the update controls do.
pub enum UpdateSupport {
    /// A development build, optimized or not: the controls are off.
    Off,
    /// A release that bae cannot replace, which opens the release page on request.
    ReleasePage {
        copy: ReleaseCopy,
        /// Why the installation failed its checks; none when the release or the way it is
        /// installed is one that bae does not replace.
        check_failure: Option<Arc<UpdateError>>,
    },
    /// A release that bae updates.
    Installed(UpdateService),
}

/// The download of a release that the person takes by hand.
#[derive(Clone, Copy)]
pub struct ReleaseCopy {
    pub edition: Edition,
    /// The system and the CPU of the build, as `std::env::consts` names them.
    os: &'static str,
    cpu: &'static str,
}

/// The update check of a release that bae cannot replace, as a test's controls find it. Each
/// release page that the check opens goes to `opened`.
#[cfg(all(debug_assertions, feature = "test-utils"))]
pub fn release_page_check_for_test(
    opened: Rc<RefCell<Vec<String>>>,
    cx: &mut App,
) -> Entity<AppUpdates> {
    let open_page: OpenPage = Rc::new(move |url, _, _| {
        opened.borrow_mut().push(url.to_string());
        gpui::Task::ready(Ok(()))
    });
    let copy = RunningCopy::release_page(ReleaseCopy::linux(Edition::Bae), None, open_page);
    cx.new(|_| AppUpdates::new(copy))
}

/// The update check of the installed release that `service` is, as a test of a quit or a restart
/// makes it.
#[cfg(all(debug_assertions, feature = "test-utils"))]
pub fn installed_check_for_test(service: UpdateService, cx: &mut App) -> Entity<AppUpdates> {
    let copy = RunningCopy::installed(service, diagnostics::Reporter::new(None));
    cx.new(|_| AppUpdates::new(copy))
}

#[cfg(all(debug_assertions, feature = "test-utils"))]
impl ReleaseCopy {
    /// The copy that a shot or a test draws.
    fn linux(edition: Edition) -> Self {
        Self { edition, os: "linux", cpu: "x86_64" }
    }
}

impl UpdateSupport {
    /// The kind of the located copy. A copy whose installation fails its checks is one that the
    /// person updates by hand, and the update notice says why.
    pub fn detect(located: LocatedCopy, reporter: &diagnostics::Reporter) -> Self {
        match located.0 {
            Some((copy, location)) => Self::installed_at(copy, location, reporter),
            None => Self::Off,
        }
    }

    fn installed_at(
        copy: ReleaseCopy,
        located: Result<Location, UpdateError>,
        reporter: &diagnostics::Reporter,
    ) -> Self {
        let service = located.and_then(|location| match location {
            Location::Automatic(installation) => {
                let github = transport::Github::new()?;
                Ok(Some(UpdateService::new(installation, Arc::new(github))))
            }
            Location::Manual => Ok(None),
        });
        match service {
            Ok(Some(service)) => Self::Installed(service),
            Ok(None) => Self::ReleasePage { copy, check_failure: None },
            Err(error) => {
                // A folder for updates that cannot be made or used is the computer's state. Any
                // other failure, a file that the installation lacks among them, is a fault of
                // the release or of bae.
                if matches!(error, UpdateError::Folder(_) | UpdateError::FolderCreation(_)) {
                    diagnostics::log_failure("Configure release updates", &error);
                } else {
                    let bug = AppBug::of_error(
                        "bae could not check its installation for updates",
                        &error,
                    );
                    reporter.bug_reports().report("Configure release updates", bug);
                }
                Self::ReleasePage { copy, check_failure: Some(Arc::new(error)) }
            }
        }
    }

    /// The app's one check, which its update controls run; none in a development build.
    pub fn into_check(
        self,
        reporter: diagnostics::Reporter,
        cx: &mut App,
    ) -> Option<Entity<AppUpdates>> {
        let copy = match self {
            Self::Off => return None,
            Self::ReleasePage { copy, check_failure } => {
                RunningCopy::release_page(copy, check_failure, Rc::new(open_website))
            }
            Self::Installed(service) => RunningCopy::installed(service, reporter),
        };
        Some(cx.new(|_| AppUpdates::new(copy)))
    }
}

/// Run an exact Windows installer hook before the application claims its session.
#[cfg(windows)]
pub fn run_installer_hook(release: bool, args: &[std::ffi::OsString]) -> io::Result<bool> {
    let Some(arguments) = installer_hook(release, args)? else { return Ok(false) };
    if std::env::args_os().next().is_none_or(|name| name.to_str().is_none()) {
        return Err(invalid_installer_command());
    }
    velopack::VelopackApp::build().set_args(arguments).set_auto_apply_on_startup(false).run();
    Ok(true)
}

#[cfg(any(windows, test))]
fn installer_hook(release: bool, args: &[std::ffi::OsString]) -> io::Result<Option<Vec<String>>> {
    use velopack::constants::{
        HOOK_CLI_INSTALL, HOOK_CLI_OBSOLETE, HOOK_CLI_UNINSTALL, HOOK_CLI_UPDATED,
    };
    let Some(first) = args.first() else { return Ok(None) };
    let reserved = first
        .as_encoded_bytes()
        .get(..b"--veloapp-".len())
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"--veloapp-"));
    if !reserved {
        return Ok(None);
    }
    match args {
        [hook, version] if release => {
            if let (Some(hook), Some(version)) = (hook.to_str(), version.to_str()) {
                if matches!(
                    hook,
                    HOOK_CLI_INSTALL | HOOK_CLI_UPDATED | HOOK_CLI_OBSOLETE | HOOK_CLI_UNINSTALL
                ) && semver::Version::parse(version).is_ok()
                {
                    return Ok(Some(vec![hook.to_owned(), version.to_owned()]));
                }
            }
        }
        _ => {}
    }
    Err(invalid_installer_command())
}

/// Whether an installer opened this bae as its last step. Takes the variable that says so out of
/// the environment, so that the programs bae starts don't inherit it.
#[cfg(windows)]
pub fn take_installer_restart() -> bool {
    let restarted = std::env::var_os(velopack::constants::HOOK_ENV_RESTART).is_some();
    std::env::remove_var(velopack::constants::HOOK_ENV_RESTART);
    restarted
}

/// What a launch names, as the arguments of a bae that opens later from another working folder.
/// The updater that passes them on takes Unicode alone, so another name is left out.
#[cfg(any(windows, test))]
fn reopen_arguments(request: &OpenRequest) -> Vec<OsString> {
    open_targets(&request.directory, &request.arguments)
        .into_iter()
        .filter_map(|target| match target {
            OpenTarget::Address(address) => Some(address.into()),
            OpenTarget::Path(path) if path.to_str().is_some() => Some(path.into_os_string()),
            OpenTarget::Path(path) => {
                tracing::warn!(
                    ?path,
                    "The updater takes Unicode arguments alone, so bae leaves a path out"
                );
                None
            }
        })
        .collect()
}

#[cfg(any(windows, test))]
fn invalid_installer_command() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "Invalid Windows installer command")
}

#[cfg(any(windows, test))]
use std::ffi::OsString;
use std::{
    cell::RefCell,
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

#[cfg(any(windows, test))]
use bae_gpui_services::import_folder_entry::{open_targets, OpenTarget};
use bae_gpui_services::web_links::open_website;
#[cfg(all(debug_assertions, feature = "test-utils"))]
use bae_gpui_services::web_links::OpenPage;
use gpui::{App, AppContext, Entity};
use semver::Version;

use self::{
    app_updates::RunningCopy,
    installation::{Installation, Location},
    stage::{FailedAttempt, StagedUpdate},
    transport::ReleaseSource,
};

/// The elected player's update check and staged package.
#[derive(Clone)]
pub struct UpdateService(Rc<RefCell<Service>>);

struct Service {
    installation: Installation,
    source: Arc<dyn ReleaseSource>,
    failed_attempt: Option<FailedAttempt>,
    staged: Option<StagedUpdate>,
    active: Option<Arc<AtomicBool>>,
    quitting: bool,
    apply_on_exit: bool,
    /// Whether the installer opens bae again once it has installed.
    restart: bool,
}

impl UpdateService {
    /// The service before its first update check.
    fn new(installation: Installation, source: Arc<dyn ReleaseSource>) -> Self {
        Self(Rc::new(RefCell::new(Service {
            installation,
            source,
            failed_attempt: None,
            staged: None,
            active: None,
            quitting: false,
            apply_on_exit: false,
            restart: false,
        })))
    }

    /// The service of an installed release for the test of a quit, which checks for no update.
    #[cfg(all(debug_assertions, feature = "test-utils"))]
    pub fn unchecked_for_test() -> Self {
        let installation = installation::Installation {
            distribution: release::Distribution {
                edition: Edition::Bae,
                target: release::Target::LinuxX64,
            },
            version: semver::Version::new(0, 0, 0),
            key: ed25519_dalek::SigningKey::from_bytes(&[1; 32]).verifying_key(),
            locator: velopack::locator::VelopackLocatorConfig {
                RootAppDir: Default::default(),
                UpdateExePath: Default::default(),
                PackagesDir: Default::default(),
                ManifestPath: Default::default(),
                CurrentBinaryDir: Default::default(),
                IsPortable: false,
            },
            storage: Default::default(),
        };
        let github = transport::Github::new().expect("the client of the tests starts");
        Self::new(installation, Arc::new(github))
    }

    /// [`Self::unchecked_for_test`] with an update staged, which a request shows without a
    /// check.
    #[cfg(all(debug_assertions, feature = "test-utils"))]
    pub fn staged_for_test() -> Self {
        let service = Self::unchecked_for_test();
        service.0.borrow_mut().staged = Some(StagedUpdate::unverified_for_test());
        service
    }

    /// Whether a quit that is running will open bae again once it has installed the update.
    #[cfg(all(debug_assertions, feature = "test-utils"))]
    pub fn restarts_after_quit(&self) -> bool {
        self.0.borrow().restart
    }

    /// The verified version that bae can install at quit.
    fn staged_version(&self) -> Option<Version> {
        self.0.borrow().staged.as_ref().map(|staged| staged.version().clone())
    }

    /// The version that runs.
    fn installed_version(&self) -> Version {
        self.0.borrow().installation.version.clone()
    }

    fn edition(&self) -> Edition {
        self.0.borrow().installation.distribution.edition
    }

    /// What a check reads.
    fn check_parts(&self) -> (Installation, Arc<dyn ReleaseSource>) {
        let state = self.0.borrow();
        (state.installation.clone(), state.source.clone())
    }

    /// Start a check, unless one runs or bae quits. The token cancels it.
    fn begin_check(&self) -> Option<Arc<AtomicBool>> {
        let mut state = self.0.borrow_mut();
        if state.active.is_some() || state.quitting {
            return None;
        }
        let cancelled = Arc::new(AtomicBool::new(false));
        state.active = Some(cancelled.clone());
        Some(cancelled)
    }

    /// Keep the install that failed, which the notice can dismiss.
    fn keep_failed_attempt(&self, failure: FailedAttempt) {
        self.0.borrow_mut().failed_attempt = Some(failure);
    }

    fn dismiss_failure(&self) -> Result<(), UpdateError> {
        let mut state = self.0.borrow_mut();
        match state.failed_attempt.as_mut() {
            Some(failure) => failure.dismiss(),
            None => Ok(()),
        }
    }

    /// End the check of `token`. False when a quit cancelled it.
    fn finish(&self, token: &Arc<AtomicBool>, staged: Option<StagedUpdate>) -> bool {
        let mut state = self.0.borrow_mut();
        if state.active.as_ref().is_some_and(|active| Arc::ptr_eq(active, token)) {
            state.active = None;
            state.staged = staged;
            true
        } else {
            false
        }
    }

    pub(crate) fn begin_quit(&self) {
        let mut state = self.0.borrow_mut();
        state.quitting = true;
        if let Some(active) = state.active.take() {
            active.store(true, Ordering::Relaxed);
        }
    }

    pub(crate) fn cancel_quit(&self) {
        let mut state = self.0.borrow_mut();
        state.quitting = false;
        state.restart = false;
    }

    pub(crate) fn finish_quit(&self) {
        self.0.borrow_mut().apply_on_exit = true;
    }

    /// Have the installer open bae again, when the quit that is about to start installs.
    pub(crate) fn request_restart(&self) {
        self.0.borrow_mut().restart = true;
    }

    /// Run after the event loop and diagnostics finish.
    pub fn apply_after_exit(&self) -> Result<(), UpdateError> {
        self.apply_pending(StagedUpdate::apply)
    }

    fn apply_pending(
        &self,
        apply: impl FnOnce(StagedUpdate, &Installation, bool) -> Result<(), UpdateError>,
    ) -> Result<(), UpdateError> {
        let mut state = self.0.borrow_mut();
        if state.apply_on_exit {
            if let Some(staged) = state.staged.take() {
                apply(staged, &state.installation, state.restart)?;
            }
        }
        Ok(())
    }
}
