//! A change that a page asks for, which goes on after the page closes: the app's alert then says
//! why it failed.

use std::future::Future;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    diagnostics::error_failed_call,
    strings::Strings,
    text, BridgeError,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_services::ui_store::{self, UiStore};
use gpui::{App, Context, Entity, WeakEntity, WindowId};

use crate::settings_pane_parts::SettingsPaneParts;

/// The changes a page asked for: how many run, and why one failed. More than one can run, as a
/// picture picked while the page's controls wait for another change does.
#[derive(Default)]
pub(crate) struct Changes {
    running: usize,
    failure: Option<DisplayError>,
}

impl Changes {
    /// Whether a change runs, which turns the page's controls off.
    pub(crate) fn running(&self) -> bool {
        self.running > 0
    }

    /// Why the last change to fail did, until another starts.
    pub(crate) fn failure(&self) -> Option<&DisplayError> {
        self.failure.as_ref()
    }

    /// Shows `failure` of something that runs no change, or clears the last one with none.
    pub(crate) fn show_failure(&mut self, failure: Option<DisplayError>) {
        self.failure = failure;
    }

    fn start(&mut self) {
        self.running += 1;
        self.failure = None;
    }

    /// A change that succeeded leaves why another one failed.
    fn end(&mut self, failure: Option<DisplayError>) {
        self.running -= 1;
        if failure.is_some() {
            self.failure = failure;
        }
    }
}

/// A page that shows that the changes it asked for run, and why one failed.
pub(crate) trait ShowsChanges: Sized + 'static {
    fn changes(&mut self) -> &mut Changes;
}

fn change_ended<P: ShowsChanges>(page: &mut P, failure: Option<DisplayError>, cx: &mut Context<P>) {
    page.changes().end(failure);
    cx.notify();
}

/// What the changes of one page are started with, in the window `window`.
pub(crate) struct PageChange<P> {
    page: WeakEntity<P>,
    pub(crate) ui: Entity<UiStore>,
    pub(crate) strings: Entity<Strings>,
    unanswered: UnansweredCount,
    pub(crate) window: WindowId,
}

impl<P> Clone for PageChange<P> {
    fn clone(&self) -> Self {
        Self {
            page: self.page.clone(),
            ui: self.ui.clone(),
            strings: self.strings.clone(),
            unanswered: self.unanswered.clone(),
            window: self.window,
        }
    }
}

impl<P: ShowsChanges> PageChange<P> {
    pub(crate) fn new(page: WeakEntity<P>, parts: &SettingsPaneParts, window: WindowId) -> Self {
        Self {
            page,
            ui: parts.ui.clone(),
            strings: parts.strings.clone(),
            unanswered: parts.unanswered().clone(),
            window,
        }
    }

    /// Shows why a change could not start, on the page or once it has closed in the app's
    /// alert under `title`. The page asks while it is being updated, so it hears after.
    pub(crate) fn failed(
        &self,
        failure: DisplayError,
        title: fn(&Strings) -> String,
        cx: &mut App,
    ) {
        let change = self.clone();
        cx.defer(move |cx| {
            let shown = |page: &mut P, cx: &mut Context<P>| {
                page.changes().show_failure(Some(failure.clone()));
                cx.notify();
            };
            if change.page.update(cx, shown).is_err() {
                let title = Some(title(change.strings.read(cx)));
                change.ui.update(cx, |ui, cx| ui.show_error(change.window, failure, title, cx));
            }
        });
    }

    /// Runs `call`, and hands what it answers to `done`. A failure shows on the page, or once
    /// the page has closed in the app's alert under `title`. `operation` names the change in the
    /// log.
    pub(crate) fn run<T: 'static>(
        &self,
        operation: &'static str,
        title: fn(&Strings) -> String,
        call: impl Future<Output = Result<T, BridgeError>> + 'static,
        done: impl FnOnce(T, &mut App) + 'static,
        cx: &mut App,
    ) {
        self.run_returning(operation, title, call, |_| {}, done, cx);
    }

    /// [`Self::run`], where `returned` hears on the page that the call has returned, whether or
    /// not it succeeded.
    pub(crate) fn run_returning<T: 'static>(
        &self,
        operation: &'static str,
        title: fn(&Strings) -> String,
        call: impl Future<Output = Result<T, BridgeError>> + 'static,
        returned: impl FnOnce(&mut P) + 'static,
        done: impl FnOnce(T, &mut App) + 'static,
        cx: &mut App,
    ) {
        // The page asks while it is being updated, so it hears after. A page that has closed shows
        // neither that the change runs nor how it failed.
        let page = self.page.clone();
        cx.defer(move |cx| {
            page.update_unless_released(cx, |page, cx| {
                page.changes().start();
                cx.notify();
            })
        });
        let change = self.clone();
        let mut command = self.unanswered.command();
        cx.spawn(async move |cx| {
            let answer = command.run(call).await;
            cx.update(|cx| match answer {
                Ok(answer) => {
                    change.page.update_unless_released(cx, |page, cx| {
                        returned(page);
                        change_ended(page, None, cx);
                    });
                    done(answer, cx);
                }
                Err(error) => {
                    error_failed_call(operation, &error);
                    let failure = error.display_error(change.strings.read(cx));
                    let shown = change
                        .page
                        .update(cx, |page, cx| {
                            returned(page);
                            change_ended(page, failure, cx);
                        })
                        .is_ok();
                    if !shown {
                        let title = Some(title(change.strings.read(cx)));
                        let (ui, strings) = (&change.ui, &change.strings);
                        ui_store::show_error(ui, strings, change.window, &error, title, cx);
                    }
                }
            });
            drop(command);
        })
        .detach();
    }
}

/// Heads the alert of a change to the person's own profile that failed.
pub(crate) fn save_failed(strings: &Strings) -> String {
    text!(strings, Localizable, "Save failed").into_owned()
}
