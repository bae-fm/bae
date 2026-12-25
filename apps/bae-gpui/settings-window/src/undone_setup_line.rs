//! A storage setup that ended undone with no setup sheet there to hear it, such as one bae was
//! stopped partway through: that it stopped and where the music is, with *Details* and *Dismiss*.

use std::sync::Arc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{LocalizedFailure, StatusTone},
    diagnostics::error_failed_call,
    text, BridgeUndoneStorageSetup,
};
use bae_gpui_bae_kit_services::{Sync as LibrarySync, SyncStatusStore};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, GpuiNotice, NoticeAction, NoticeDetails,
    NoticeHeading, NoticeLook, NoticeRow,
};
use gpui::{
    div, Context, FocusHandle, IntoElement, ParentElement, Render, SharedString, Styled,
    Subscription, Task, Window,
};

use crate::settings_pane_parts::SettingsPaneParts;

pub(crate) struct UndoneSetupLine<S> {
    parts: SettingsPaneParts,
    status: SyncStatusStore,
    sync: Arc<S>,
    /// The *Dismiss* that runs, none while none does.
    dismissing: Option<Task<()>>,
    dismiss: FocusHandle,
    details: FocusHandle,
    _subscriptions: [Subscription; 3],
}

impl<S: LibrarySync> UndoneSetupLine<S> {
    pub(crate) fn new(
        parts: SettingsPaneParts,
        status: SyncStatusStore,
        sync: Arc<S>,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = [
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
            cx.observe(status.snapshot(), |_, _, cx| cx.notify()),
        ];
        Self {
            parts,
            status,
            sync,
            dismissing: None,
            dismiss: cx.focus_handle(),
            details: cx.focus_handle(),
            _subscriptions: subscriptions,
        }
    }

    fn dismiss(&mut self, operation: i64, window: &Window, cx: &mut Context<Self>) {
        let call = self.sync.clone().dismiss_undone_storage_setup(operation);
        let (ui, strings) = (self.parts.ui.clone(), self.parts.strings.clone());
        let window = window.window_handle().window_id();
        let mut command = self.parts.command();
        self.dismissing = Some(cx.spawn(async move |line, cx| {
            if let Err(error) = command.run(call).await {
                error_failed_call("Dismiss the undone storage setup", &error);
                cx.update(|cx| {
                    if let Some(error) = error.display_error(strings.read(cx)) {
                        ui.update(cx, |ui, cx| ui.show_error(window, error, None, cx));
                    }
                });
            }
            line.update_unless_released(cx, |line, cx| {
                line.dismissing = None;
                cx.notify();
            });
            drop(command);
        }));
        cx.notify();
    }
}

impl<S: LibrarySync> Render for UndoneSetupLine<S> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let undone: Option<&BridgeUndoneStorageSetup> = self
            .status
            .snapshot()
            .read(cx)
            .as_ref()
            .and_then(|snapshot| snapshot.undone_setup.as_ref());
        let Some((operation, error)) = undone
            .and_then(|undone| Some((undone.operation, undone.error.display_error(strings)?)))
        else {
            return div();
        };
        let label = text!(strings, Localizable, "Dismiss").into_owned();
        let line = cx.weak_entity();
        let action = NoticeAction::new(
            Control::new("undone-setup-dismiss", label, &self.dismiss)
                .enabled(self.dismissing.is_none()),
            move |window, cx| {
                // A released line has left the page.
                line.update_unless_released(cx, |line, cx| line.dismiss(operation, window, cx));
            },
        );
        let title: SharedString =
            text!(strings, Core, "ui.gpui.sync.undone_setup.title").into_owned().into();
        let advice = text!(strings, Core, "ui.gpui.sync.undone_setup.line").into_owned().into();
        let mut notice = GpuiNotice::new(
            "undone-setup",
            NoticeHeading::Titled {
                title: title.clone(),
                advice: Some(advice),
                listed: Vec::new(),
            },
            StatusTone::Warning,
            NoticeLook::Filled(NoticeRow::default()),
        );
        notice.action = Some(action);
        notice.details = NoticeDetails::alert_titled(
            self.parts.presentations.downgrade(),
            self.parts.strings.clone(),
            self.details.clone(),
            &error,
            title,
        );
        div().w_full().child(notice.element(theme, strings, cx))
    }
}
