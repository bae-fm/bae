//! Verified release updates for the Windows and Linux player.

mod installation;
mod release;
mod stage;
mod transport;

#[cfg(all(test, target_os = "linux"))]
mod tests;

use std::{fmt, io};

use crate::instance::Edition;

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
        release.then_some(Self { edition, version, public_key })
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

#[cfg(any(windows, test))]
fn invalid_installer_command() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "Invalid Windows installer command")
}

use std::{
    cell::RefCell,
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

use gpui::{App, AppContext, Global};

use crate::{diagnostics, launch_notice};

use self::{
    installation::{Installation, Location},
    stage::{Check, FailedAttempt, StagedUpdate},
};

/// The elected player's update check and staged package.
#[derive(Clone)]
pub struct UpdateService(Rc<RefCell<Service>>);

impl Global for UpdateService {}

struct Service {
    installation: Installation,
    github: transport::Github,
    failed_attempt: Option<FailedAttempt>,
    staged: Option<StagedUpdate>,
    active: Option<Arc<AtomicBool>>,
    quitting: bool,
    apply_on_exit: bool,
}

impl UpdateService {
    /// Prepare the release installation before creating the player window.
    pub fn prepare(build: ReleaseBuild) -> Result<Option<Self>, UpdateError> {
        let Location::Automatic(installation) = Installation::locate(build)? else {
            return Ok(None);
        };
        Ok(Some(Self(Rc::new(RefCell::new(Service {
            installation,
            github: transport::Github::new()?,
            failed_attempt: None,
            staged: None,
            active: None,
            quitting: false,
            apply_on_exit: false,
        })))))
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
            #[cfg(windows)]
            application_id: String::new(),
        };
        Self(Rc::new(RefCell::new(Service {
            installation,
            github: transport::Github::new().expect("the client of the tests starts"),
            failed_attempt: None,
            staged: None,
            active: None,
            quitting: false,
            apply_on_exit: false,
        })))
    }

    /// Use the installer’s taskbar identity for this process.
    #[cfg(windows)]
    pub fn application_id(&self) -> String {
        self.0.borrow().installation.application_id.clone()
    }

    /// Return the verified version that bae can install at quit.
    pub fn ready_version(&self) -> Option<String> {
        self.0.borrow().staged.as_ref().map(|staged| staged.version().to_string())
    }

    fn begin_check(&self) -> Option<Arc<AtomicBool>> {
        let mut state = self.0.borrow_mut();
        if state.active.is_some() || state.quitting {
            return None;
        }
        let cancelled = Arc::new(AtomicBool::new(false));
        state.active = Some(cancelled.clone());
        Some(cancelled)
    }

    pub(crate) fn start(&self, cx: &mut App, reporter: diagnostics::Reporter) {
        let Some(cancelled) = self.begin_check() else { return };
        let (installation, github) = {
            let state = self.0.borrow();
            (state.installation.clone(), state.github.clone())
        };
        let service = self.clone();
        cx.spawn(async move |cx| {
            let installed = installation.clone();
            let recovery = cx.background_spawn(async move {
                stage::clean_obsolete(&installed)?;
                stage::previous_attempt(&installed)
            }).await;

            let blocked = match recovery {
                Ok(failure) => {
                    let blocked = failure.as_ref().map(|failure| failure.version().clone());
                    let visible = failure.as_ref().filter(|failure| failure.visible())
                        .map(|failure| failure.version().to_string());
                    if cancelled.load(Ordering::Relaxed) {
                        return;
                    }
                    service.0.borrow_mut().failed_attempt = failure;
                    if let Some(version) = visible {
                        let service = service.clone();
                        cx.update(|cx| launch_notice::show_update_failure(
                            cx, installation.distribution.edition, &reporter, version,
                            move || service.dismiss_failure(),
                        ));
                    }
                    blocked
                }
                Err(error) => {
                    if service.finish(&cancelled, None) {
                        diagnostics::log_failure("Read the previous update attempt", &error);
                    }
                    return;
                }
            };
            let token = cancelled.clone();
            let result = cx.background_spawn(async move {
                stage::stage(&installation, &github, blocked.as_ref(), &token)
            }).await;
            match result {
                Ok(Check::Ready(staged)) => {
                    if service.finish(&cancelled, Some(staged)) {
                        let state = service.0.borrow();
                        if let Some(staged) = &state.staged {
                            tracing::info!(version = %staged.version(), "The update is ready to install at quit");
                        }
                    }
                }
                Ok(Check::Suppressed(version)) => {
                    if service.finish(&cancelled, None) {
                        tracing::debug!(%version, "Skipped an update that previously failed to install");
                    }
                }
                Ok(Check::Current) | Err(UpdateError::Cancelled) => {
                    service.finish(&cancelled, None);
                }
                Err(error) => {
                    if service.finish(&cancelled, None) {
                        diagnostics::log_failure("Check for an app update", &error);
                    }
                }
            }
        }).detach();
    }

    fn dismiss_failure(&self) -> bool {
        let mut state = self.0.borrow_mut();
        if let Some(failure) = state.failed_attempt.as_mut() {
            if let Err(error) = failure.dismiss() {
                diagnostics::log_failure("Dismiss the update installation failure", &error);
                return false;
            }
        }
        true
    }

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
        self.0.borrow_mut().quitting = false;
    }

    pub(crate) fn finish_quit(&self) {
        self.0.borrow_mut().apply_on_exit = true;
    }

    /// Run after the event loop and diagnostics finish.
    pub fn apply_after_exit(&self) -> Result<(), UpdateError> {
        self.apply_pending(StagedUpdate::apply)
    }

    fn apply_pending(
        &self,
        apply: impl FnOnce(StagedUpdate, &Installation) -> Result<(), UpdateError>,
    ) -> Result<(), UpdateError> {
        let mut state = self.0.borrow_mut();
        if state.apply_on_exit {
            if let Some(staged) = state.staged.take() {
                apply(staged, &state.installation)?;
            }
        }
        Ok(())
    }
}
