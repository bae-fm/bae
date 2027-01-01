//! The sign-in that a sync state's fix starts: its steps while it runs and its failure after.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    diagnostics::{AppBug, BugReports},
    strings::Strings,
    theme::ThemeSpace,
    BridgeError, BridgeStorageSetupProgress,
};
use bae_gpui_bae_kit_services::{StorageSetupEnd, StorageSetupRunner, Sync as LibrarySync};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::{GpuiProgressContainer, ProgressLook, ProgressStep};
use bae_gpui_services::cloud_sync_setup::CloudSyncSetup;
use gpui::{
    div, AnyView, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement,
    Render, StyleRefinement, Styled, Subscription, Window,
};

use crate::{gpui_invite_parts::sheet_failure, settings_pane_parts::SettingsPaneParts};

/// The Sync page's sign-in to the library's provider again. The page holds it rather than the
/// button that starts it: core offers no fix while the setup that the sign-in runs is under
/// way, and only dropping the page cancels the sign-in.
pub(crate) struct SyncSignIn<S, C> {
    parts: SettingsPaneParts,
    sync: Arc<S>,
    cloud: Arc<C>,
    bugs: BugReports,
    runner: Entity<StorageSetupRunner>,
    steps: Option<Entity<GpuiProgressContainer>>,
    /// Why the last sign-in failed, until the next one.
    error: Option<DisplayError>,
    details: FocusHandle,
    _subscriptions: [Subscription; 4],
}

impl<S, C> SyncSignIn<S, C>
where
    S: LibrarySync,
    C: CloudSyncSetup<Run = S::Run>,
{
    pub(crate) fn new(
        parts: SettingsPaneParts,
        sync: Arc<S>,
        cloud: Arc<C>,
        bugs: BugReports,
        cx: &mut Context<Self>,
    ) -> Self {
        let runner = cx.new(|_| StorageSetupRunner::default());
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe(&runner, |sign_in, runner, cx| {
                if !runner.read(cx).is_running() {
                    sign_in.steps = None;
                }
                cx.notify();
            }),
            cx.subscribe(&runner, |sign_in, _, end, cx| {
                if let StorageSetupEnd::Failed(error) = end {
                    sign_in.error = error.display_error(sign_in.parts.strings.read(cx));
                    cx.notify();
                }
            }),
        ];
        Self {
            parts,
            sync,
            cloud,
            bugs,
            runner,
            steps: None,
            error: None,
            details: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    pub(crate) fn is_running(&self, cx: &App) -> bool {
        self.runner.read(cx).is_running()
    }

    /// Whether there are steps or a failure to draw.
    pub(crate) fn has_content(&self) -> bool {
        self.steps.is_some() || self.error.is_some()
    }

    /// Sign in to the library's provider again and connect the recorded location.
    pub(crate) fn start(&mut self, cx: &mut Context<Self>) {
        self.error = None;
        let (sync, cancel) = (self.sync.clone(), self.sync.clone());
        let cloud = self.cloud.clone();
        let unanswered = self.parts.unanswered().clone();
        let bugs = self.bugs.clone();
        let read_failed = move |error: BridgeError| {
            let bug = AppBug::of_error("Following the sign-in to storage failed", &error);
            bugs.report("Follow a sign-in to storage", bug);
        };
        self.runner.update(cx, |runner, cx| {
            runner.run(
                move || sync.follow_storage_setup(),
                move |run| async move { Ok(cloud.sign_in_again(run).await?.location) },
                move || cancel.cancel_storage_setup(),
                &unanswered,
                read_failed,
                cx,
            )
        });
        let steps = self.runner.read(cx).steps(cx).expect("the sign-in just started has steps");
        let (strings, theme) = (self.parts.strings.clone(), self.parts.theme.clone());
        let progress = cx.new(|cx| {
            let idle = |_: &Strings, _: &App| div().into_any_element();
            GpuiProgressContainer::new(strings, theme, ProgressLook::Line, idle, cx)
        });
        let step = |step: Option<&BridgeStorageSetupProgress>| step.map(ProgressStep::setup);
        GpuiProgressContainer::follow_values(&progress, &steps, step, cx);
        self.steps = Some(progress);
        cx.notify();
    }
}

impl<S, C> Render for SyncSignIn<S, C>
where
    S: LibrarySync,
    C: CloudSyncSetup<Run = S::Run>,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let steps = self.steps.clone().map(|steps| {
            let line = StyleRefinement::default().w_full().h(GpuiProgressContainer::line_height());
            AnyView::from(steps).cached(line)
        });
        let failure = self.error.as_ref().map(|error| {
            sheet_failure(
                "sync-sign-in-failure",
                error,
                &self.details,
                &self.parts.presentations.downgrade(),
                theme,
                &self.parts.strings,
                cx,
            )
        });
        div().w_full().flex().flex_col().gap(ThemeSpace::RELATED).children(steps).children(failure)
    }
}
