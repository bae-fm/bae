//! The app's one update check, which the launch and the three update controls run.

use std::{
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit_views::WindowAction;
use bae_gpui_services::web_links::{OpenPage, WebLinkError};
use gpui::{
    AppContext, AsyncApp, Context, Entity, EventEmitter, Task, WeakEntity, Window, WindowHandle,
    WindowId,
};
use reqwest::Url;
use semver::Version;

use super::{
    notice::{self, NoticeLook, UpdateNotice},
    release::{LINUX_TAGS, WINDOWS_TAGS},
    stage::{self, Check, PreviousAttempt},
    ReleaseCopy, UpdateError, UpdateService,
};
use crate::{diagnostics, instance::Edition, launch_notice, QuitChange};

const RELEASES: &str = "https://github.com/bae-fm/bae/releases";

impl ReleaseCopy {
    pub(super) fn system(self) -> &'static str {
        if self.os == "windows" {
            "Windows"
        } else {
            "Linux"
        }
    }

    /// The CPU as the names of a release's files write it.
    pub(super) fn cpu_name(self) -> &'static str {
        match self.cpu {
            "x86_64" => "x64",
            "aarch64" => "arm64",
            cpu => cpu,
        }
    }

    /// The releases of this system.
    pub(super) fn release_page(self) -> Url {
        // Each system's release workflow writes its tags so.
        let tags = if self.os == "windows" { WINDOWS_TAGS } else { LINUX_TAGS };
        Url::parse(&format!("{RELEASES}?q={tags}"))
            .expect("the address of a system's releases is well formed")
    }
}

/// Which copy the check is for, with what its check runs.
pub(super) enum RunningCopy {
    ReleasePage {
        copy: ReleaseCopy,
        check_failure: Option<Arc<UpdateError>>,
        open_page: OpenPage,
        /// Opens the page for the last request.
        opening: Task<()>,
    },
    Installed {
        service: UpdateService,
        /// Shows the notice of an install that failed, which the launch's check finds.
        reporter: diagnostics::Reporter,
        /// Whether a request waits on the check that runs.
        requested: bool,
        check: Task<()>,
    },
}

impl RunningCopy {
    pub(super) fn release_page(
        copy: ReleaseCopy,
        check_failure: Option<Arc<UpdateError>>,
        open_page: OpenPage,
    ) -> Self {
        Self::ReleasePage { copy, check_failure, open_page, opening: Task::ready(()) }
    }

    pub(super) fn installed(service: UpdateService, reporter: diagnostics::Reporter) -> Self {
        Self::Installed { service, reporter, requested: false, check: Task::ready(()) }
    }
}

/// What the notice shows of the check.
#[derive(Clone)]
pub(super) enum UpdateStatus {
    Checking,
    Downloading(Version),
    /// The installed version is the newest.
    Current(Version),
    Ready(Version),
    Failed(Arc<UpdateError>),
    /// The person downloads the new version from the release page.
    ReleasePage {
        copy: ReleaseCopy,
        /// Why bae could not check the installation that it would otherwise update.
        check_failure: Option<Arc<UpdateError>>,
        /// Why the browser did not open the page.
        failure: Option<WebLinkError>,
    },
}

/// The person asked to restart now, which the main window does as it closes.
struct RestartForUpdate;

enum Notice {
    Closed,
    Opening { _task: Task<()> },
    Open(WindowHandle<UpdateNotice>),
}

/// The update check of a release, which the app makes once.
pub struct AppUpdates {
    copy: RunningCopy,
    /// None until a check runs, and again once a quit cancels one.
    status: Option<UpdateStatus>,
    /// Whether a quit runs, which takes no request.
    quitting: bool,
    notice: Notice,
}

impl EventEmitter<RestartForUpdate> for AppUpdates {}

impl AppUpdates {
    /// The check of `copy` before anything has run it.
    pub(super) fn new(copy: RunningCopy) -> Self {
        Self { copy, status: None, quitting: false, notice: Notice::Closed }
    }

    /// A check that has ended in `status`, which a shot draws.
    #[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
    pub(super) fn showing(status: UpdateStatus, cx: &mut gpui::App) -> Entity<Self> {
        let copy = RunningCopy::release_page(
            ReleaseCopy::linux(Edition::Bae),
            None,
            Rc::new(bae_gpui_services::web_links::open_website),
        );
        cx.new(|_| Self { status: Some(status), ..Self::new(copy) })
    }

    /// Start a quit, which cancels the check that runs.
    pub(crate) fn begin_quit(&self) {
        if let RunningCopy::Installed { service, .. } = &self.copy {
            service.begin_quit();
        }
    }

    /// The quit did not go on, so nothing installs.
    pub(crate) fn cancel_quit(&self) {
        if let RunningCopy::Installed { service, .. } = &self.copy {
            service.cancel_quit();
        }
    }

    /// The window closed, so the installer may run once bae ends.
    pub(crate) fn finish_quit(&self) {
        if let RunningCopy::Installed { service, .. } = &self.copy {
            service.finish_quit();
        }
    }

    /// Have the installer open bae again after the quit that is about to start.
    pub(crate) fn request_restart(&self) {
        let RunningCopy::Installed { service, .. } = &self.copy else {
            unreachable!("only the notice of an installed release offers a restart");
        };
        service.request_restart();
    }

    pub(super) fn status(&self) -> Option<&UpdateStatus> {
        self.status.as_ref()
    }

    /// Check after the player's window opened, which shows no notice.
    pub(crate) fn check_at_launch(&mut self, cx: &mut Context<Self>) {
        self.start_check(true, cx);
    }

    /// The command of the update controls.
    pub(crate) fn command(updates: Entity<Self>, look: NoticeLook) -> WindowAction {
        Rc::new(move |window, cx| {
            updates.update(cx, |updates, cx| updates.request(look.clone(), window, cx));
        })
    }

    /// Have `window`'s view restart the app when the notice asks, and take no request while that
    /// view's quit runs.
    pub(crate) fn follow_window<V: EventEmitter<QuitChange>>(
        updates: &Entity<Self>,
        window: &Window,
        cx: &mut Context<V>,
        restart: fn(&mut V, &mut Window, &mut Context<V>),
    ) {
        cx.subscribe_in(updates, window, move |view, _, _: &RestartForUpdate, window, cx| {
            restart(view, window, cx)
        })
        .detach();
        let updates = updates.clone();
        cx.subscribe_self(move |_, change: &QuitChange, cx| {
            updates.update(cx, |updates, _| updates.set_quitting(*change == QuitChange::Started))
        })
        .detach();
    }

    /// Check because the person asked, and show the notice. A copy that bae cannot replace
    /// opens its release page from `window`.
    pub(super) fn request(
        &mut self,
        look: NoticeLook,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.quitting {
            return;
        }
        match &mut self.copy {
            RunningCopy::ReleasePage { copy, check_failure, open_page, opening } => {
                let copy = *copy;
                let (check_failure, unopened) = (check_failure.clone(), check_failure.clone());
                let page = open_page(copy.release_page(), window, cx);
                *opening = cx.spawn(async move |updates, cx| {
                    if let Err(failure) = page.await {
                        // A released entity has no notice to tell.
                        updates.update_unless_released(cx, |updates, cx| {
                            let status = UpdateStatus::ReleasePage {
                                copy,
                                check_failure: unopened,
                                failure: Some(failure),
                            };
                            updates.set_status(Some(status), cx)
                        });
                    }
                });
                let status = UpdateStatus::ReleasePage { copy, check_failure, failure: None };
                self.set_status(Some(status), cx);
            }
            RunningCopy::Installed { service, .. } => match service.staged_version() {
                Some(version) => self.set_status(Some(UpdateStatus::Ready(version)), cx),
                None => self.start_check(false, cx),
            },
        }
        self.show_notice(look, window.window_handle().window_id(), cx);
    }

    fn set_quitting(&mut self, quitting: bool) {
        self.quitting = quitting;
    }

    /// Check again after a check failed.
    pub(super) fn retry(&mut self, cx: &mut Context<Self>) {
        self.start_check(false, cx);
    }

    pub(super) fn restart(&mut self, cx: &mut Context<Self>) {
        cx.emit(RestartForUpdate);
    }

    fn set_status(&mut self, status: Option<UpdateStatus>, cx: &mut Context<Self>) {
        self.status = status;
        cx.notify();
    }

    /// Run the launch's check, or one that the person asked for. A request while a check runs
    /// joins it.
    fn start_check(&mut self, launch: bool, cx: &mut Context<Self>) {
        let RunningCopy::Installed { service, reporter, requested, check } = &mut self.copy else {
            return;
        };
        let Some(token) = service.begin_check() else {
            *requested |= !launch;
            return;
        };
        *requested = !launch;
        let (service, reporter) = (service.clone(), reporter.clone());
        *check = cx.spawn(async move |updates, cx| {
            let outcome = stage_newest(&service, &reporter, &token, launch, &updates, cx).await;
            // A released entity has no notice to tell.
            updates.update_unless_released(cx, |updates, cx| {
                updates.end_check(&service, &token, outcome, cx)
            });
        });
        self.set_status(Some(UpdateStatus::Checking), cx);
    }

    /// Whether a request waits on the check that runs.
    fn requested(&self) -> bool {
        matches!(self.copy, RunningCopy::Installed { requested: true, .. })
    }

    fn end_check(
        &mut self,
        service: &UpdateService,
        token: &Arc<AtomicBool>,
        outcome: Result<Check, UpdateError>,
        cx: &mut Context<Self>,
    ) {
        // A check that a quit cancelled ends with no status, which closes the notice.
        let status = match outcome {
            Ok(Check::Ready(staged)) => {
                let version = staged.version().clone();
                service.finish(token, Some(staged)).then(|| {
                    tracing::info!(%version, "The update is ready to install at quit");
                    UpdateStatus::Ready(version)
                })
            }
            Ok(Check::Current) => service
                .finish(token, None)
                .then(|| UpdateStatus::Current(service.installed_version())),
            Ok(Check::Suppressed(version)) => {
                if service.finish(token, None) {
                    tracing::debug!(%version, "Skipped an update that bae already started to install");
                }
                None
            }
            Err(UpdateError::Cancelled) => {
                service.finish(token, None);
                None
            }
            Err(error) => service.finish(token, None).then(|| {
                diagnostics::log_failure("Check for an app update", &error);
                UpdateStatus::Failed(Arc::new(error))
            }),
        };
        self.set_status(status, cx);
    }

    fn edition(&self) -> Edition {
        match &self.copy {
            RunningCopy::ReleasePage { copy, .. } => copy.edition,
            RunningCopy::Installed { service, .. } => service.edition(),
        }
    }

    /// Bring the notice to the front, or open it. The alert of `asking` says when it does not
    /// open.
    fn show_notice(&mut self, look: NoticeLook, asking: WindowId, cx: &mut Context<Self>) {
        match &self.notice {
            Notice::Opening { .. } => return,
            Notice::Open(window) => {
                let shown = window.update(cx, |_, window, _| window.activate_window());
                // The person closed a notice whose window no longer updates.
                if shown.is_ok() {
                    return;
                }
            }
            Notice::Closed => {}
        }
        let opening = notice::open(cx.entity(), self.edition(), look.clone(), cx);
        let task = cx.spawn(async move |updates, cx| {
            let opened = opening.await;
            // A released entity has no notice to keep.
            updates.update_unless_released(cx, |updates, cx| {
                updates.notice = match opened {
                    Ok(window) => Notice::Open(window),
                    Err(error) => {
                        diagnostics::window_open_failed(error.as_ref());
                        look.report_unopened(asking, error.as_ref(), cx);
                        Notice::Closed
                    }
                };
            });
        });
        self.notice = Notice::Opening { _task: task };
    }
}

/// Stage the newest release. The launch's check reads how the last install ended first, and
/// skips a version whose install failed twice, or whose install it leaves alone, unless a
/// request joined it.
async fn stage_newest(
    service: &UpdateService,
    reporter: &diagnostics::Reporter,
    token: &Arc<AtomicBool>,
    launch: bool,
    updates: &WeakEntity<AppUpdates>,
    cx: &mut AsyncApp,
) -> Result<Check, UpdateError> {
    let (installation, source) = service.check_parts();
    let mut blocked = None;
    if launch {
        let (installed, bugs) = (installation.clone(), reporter.clone());
        let previous = cx
            .background_spawn(async move {
                stage::clean_obsolete(&installed)?;
                stage::previous_attempt(&installed, &bugs)
            })
            .await?;
        if token.load(Ordering::Relaxed) {
            return Err(UpdateError::Cancelled);
        }
        match previous {
            Some(PreviousAttempt::Installing(version)) => {
                tracing::info!(%version, "An installer works on an update or just finished, so bae leaves it alone");
                blocked = Some(version);
            }
            Some(PreviousAttempt::Retry(version)) => {
                tracing::warn!(%version, "An update did not install, so bae tries it again");
            }
            Some(PreviousAttempt::Failed(failure)) => {
                blocked = Some(failure.version().clone());
                let visible = failure.visible().then(|| failure.version().to_string());
                service.keep_failed_attempt(failure);
                if let Some(version) = visible {
                    let (service, edition) = (service.clone(), installation.distribution.edition);
                    cx.update(|cx| {
                        launch_notice::show_update_failure(
                            cx,
                            edition,
                            reporter,
                            version,
                            move || Ok(service.dismiss_failure()?),
                        )
                    });
                }
            }
            None => {}
        }
    }
    loop {
        let (sender, receiver) = async_channel::bounded(1);
        let staging = cx.background_spawn({
            let (installation, source, token) =
                (installation.clone(), source.clone(), token.clone());
            let (blocked, reporter) = (blocked.take(), reporter.clone());
            async move {
                let blocked = blocked.as_ref();
                stage::stage(&installation, &*source, blocked, &token, &reporter, |version| {
                    // The check that waits for this was dropped when it cannot take it.
                    drop(sender.try_send(version.clone()));
                })
            }
        });
        // The channel closes with no version when the check downloads nothing.
        if let Ok(version) = receiver.recv().await {
            updates.update_unless_released(cx, |updates, cx| {
                updates.set_status(Some(UpdateStatus::Downloading(version)), cx)
            });
        }
        let outcome = staging.await;
        let retry = matches!(outcome, Ok(Check::Suppressed(_)))
            && updates.read_with(cx, |updates, _| updates.requested()).unwrap_or(false);
        if !retry {
            return outcome;
        }
    }
}
