//! The app's one update check, which the launch and the three update controls run.

use std::{
    rc::Rc,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
};

use bae_gpui_bae_kit_views::WindowAction;
use bae_gpui_services::web_links::{OpenPage, WebLinkError};
use gpui::{
    App, AppContext, AsyncApp, Context, Entity, EventEmitter, Global, Task, WeakEntity, Window,
    WindowHandle,
};
use reqwest::Url;
use semver::Version;

use super::{
    notice::{self, NoticeLook, UpdateNotice},
    stage::{self, Check},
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

    /// The releases of this system's folders.
    pub(super) fn release_page(self) -> Url {
        Url::parse(&format!("{RELEASES}?q=gpui-{}-v", self.os))
            .expect("the address of a system's releases is well formed")
    }
}

/// Which copy the check is for.
pub(super) enum RunningCopy {
    ReleasePage(ReleaseCopy),
    Installed(UpdateService),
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
pub(crate) struct AppUpdates {
    copy: RunningCopy,
    /// None until a check runs, and again once a quit cancels one.
    status: Option<UpdateStatus>,
    /// Whether a request waits on the check that runs.
    requested: bool,
    /// Whether a quit runs, which takes no request.
    quitting: bool,
    check: Task<()>,
    page: Task<()>,
    notice: Notice,
    reporter: diagnostics::Reporter,
    open_page: OpenPage,
}

/// The app's one update check, which a development build has none of.
struct AppUpdatesGlobal(Entity<AppUpdates>);

impl Global for AppUpdatesGlobal {}

impl EventEmitter<RestartForUpdate> for AppUpdates {}

impl AppUpdates {
    pub(super) fn install(
        copy: RunningCopy,
        reporter: diagnostics::Reporter,
        open_page: OpenPage,
        cx: &mut App,
    ) {
        let updates = cx.new(|_| Self {
            copy,
            status: None,
            requested: false,
            quitting: false,
            check: Task::ready(()),
            page: Task::ready(()),
            notice: Notice::Closed,
            reporter,
            open_page,
        });
        cx.set_global(AppUpdatesGlobal(updates));
    }

    /// The app's check, as a test reads it.
    #[cfg(any(test, all(debug_assertions, feature = "test-utils")))]
    pub(super) fn installed(cx: &App) -> Entity<Self> {
        cx.global::<AppUpdatesGlobal>().0.clone()
    }

    /// A check that has ended in `status`, which a shot draws.
    #[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
    pub(super) fn showing(status: UpdateStatus, cx: &mut App) -> Entity<Self> {
        cx.new(|_| Self {
            copy: RunningCopy::ReleasePage(ReleaseCopy::linux(Edition::Bae)),
            status: Some(status),
            requested: false,
            quitting: false,
            check: Task::ready(()),
            page: Task::ready(()),
            notice: Notice::Closed,
            reporter: diagnostics::Reporter::new(None),
            open_page: Rc::new(bae_gpui_services::web_links::open_website),
        })
    }

    pub(super) fn status(&self) -> Option<&UpdateStatus> {
        self.status.as_ref()
    }

    /// Check after the player's window opened, which shows no notice.
    pub(crate) fn check_at_launch(cx: &mut App) {
        let Some(AppUpdatesGlobal(updates)) = cx.try_global() else { return };
        updates.clone().update(cx, |updates, cx| updates.start_check(true, cx));
    }

    /// The command of the update controls, none where the app has no update check.
    pub(crate) fn command(look: NoticeLook, cx: &App) -> Option<WindowAction> {
        let updates = cx.try_global::<AppUpdatesGlobal>()?.0.clone();
        Some(Rc::new(move |window, cx| {
            updates.update(cx, |updates, cx| updates.request(look.clone(), window, cx));
        }))
    }

    /// Have `window`'s view restart the app when the notice asks, and take no request while that
    /// view's quit runs.
    pub(crate) fn follow_window<V: EventEmitter<QuitChange>>(
        window: &Window,
        cx: &mut Context<V>,
        restart: fn(&mut V, &mut Window, &mut Context<V>),
    ) {
        let Some(AppUpdatesGlobal(updates)) = cx.try_global() else { return };
        let updates = updates.clone();
        cx.subscribe_in(&updates, window, move |view, _, _: &RestartForUpdate, window, cx| {
            restart(view, window, cx)
        })
        .detach();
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
        match &self.copy {
            RunningCopy::ReleasePage(copy) => self.open_release_page(*copy, window, cx),
            RunningCopy::Installed(service) => match service.staged_version() {
                Some(version) => self.set_status(Some(UpdateStatus::Ready(version)), cx),
                None => self.start_check(false, cx),
            },
        }
        self.show_notice(look, cx);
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
        let RunningCopy::Installed(service) = &self.copy else { return };
        let Some(token) = service.begin_check() else {
            self.requested |= !launch;
            return;
        };
        let service = service.clone();
        self.requested = !launch;
        self.set_status(Some(UpdateStatus::Checking), cx);
        self.check = cx.spawn(async move |updates, cx| {
            let outcome = check(&service, &token, launch, &updates, cx).await;
            // A released entity has no notice to tell.
            drop(
                updates.update(cx, |updates, cx| updates.end_check(&service, &token, outcome, cx)),
            );
        });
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
                    tracing::debug!(%version, "Skipped an update that previously failed to install");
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

    fn open_release_page(
        &mut self,
        copy: ReleaseCopy,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_status(Some(UpdateStatus::ReleasePage { copy, failure: None }), cx);
        let opening = (self.open_page)(copy.release_page(), window, cx);
        self.page = cx.spawn(async move |updates, cx| {
            if let Err(failure) = opening.await {
                // A released entity has no notice to tell.
                drop(updates.update(cx, |updates, cx| {
                    let status = UpdateStatus::ReleasePage { copy, failure: Some(failure) };
                    updates.set_status(Some(status), cx)
                }));
            }
        });
    }

    fn edition(&self) -> Edition {
        match &self.copy {
            RunningCopy::ReleasePage(copy) => copy.edition,
            RunningCopy::Installed(service) => service.edition(),
        }
    }

    /// Bring the notice to the front, or open it.
    fn show_notice(&mut self, look: NoticeLook, cx: &mut Context<Self>) {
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
        let opening = notice::open(cx.entity(), self.edition(), look, cx);
        let task = cx.spawn(async move |updates, cx| {
            let opened = opening.await;
            // A released entity has no notice to keep.
            drop(updates.update(cx, |updates, _| {
                updates.notice = match opened {
                    Ok(window) => Notice::Open(window),
                    Err(error) => {
                        diagnostics::window_open_failed(error.as_ref());
                        Notice::Closed
                    }
                };
            }));
        });
        self.notice = Notice::Opening { _task: task };
    }
}

/// Stage the newest release. The launch's check reads how the last install ended first, and
/// skips the version whose install failed unless a request joined it.
async fn check(
    service: &UpdateService,
    token: &Arc<AtomicBool>,
    launch: bool,
    updates: &WeakEntity<AppUpdates>,
    cx: &mut AsyncApp,
) -> Result<Check, UpdateError> {
    let (installation, source) = service.check_parts();
    let mut blocked = None;
    if launch {
        let installed = installation.clone();
        let failure = cx
            .background_spawn(async move {
                stage::clean_obsolete(&installed)?;
                stage::previous_attempt(&installed)
            })
            .await?;
        if token.load(Ordering::Relaxed) {
            return Err(UpdateError::Cancelled);
        }
        blocked = failure.as_ref().map(|failure| failure.version().clone());
        let visible = failure
            .as_ref()
            .filter(|failure| failure.visible())
            .map(|failure| failure.version().to_string());
        service.keep_failed_attempt(failure);
        if let Some(version) = visible {
            let (service, edition) = (service.clone(), installation.distribution.edition);
            // A released entity has no reporter to show the notice with.
            drop(updates.update(cx, |updates, cx| {
                launch_notice::show_update_failure(
                    cx,
                    edition,
                    &updates.reporter,
                    version,
                    move || service.dismiss_failure(),
                )
            }));
        }
    }
    loop {
        let (sender, receiver) = async_channel::bounded(1);
        let staging = cx.background_spawn({
            let (installation, source, token) =
                (installation.clone(), source.clone(), token.clone());
            let blocked = blocked.take();
            async move {
                stage::stage(&installation, &*source, blocked.as_ref(), &token, |version| {
                    // The check that waits for this was dropped when it cannot take it.
                    drop(sender.try_send(version.clone()));
                })
            }
        });
        // The channel closes with no version when the check downloads nothing.
        if let Ok(version) = receiver.recv().await {
            drop(updates.update(cx, |updates, cx| {
                updates.set_status(Some(UpdateStatus::Downloading(version)), cx)
            }));
        }
        let outcome = staging.await;
        let retry = matches!(outcome, Ok(Check::Suppressed(_)))
            && updates.read_with(cx, |updates, _| updates.requested).unwrap_or(false);
        if !retry {
            return outcome;
        }
    }
}
