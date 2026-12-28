use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure, StatusTone},
    diagnostics, text,
    theme::{GpuiTheme, GpuiThemeColor},
    BridgeError,
};
use bae_gpui_bae_kit_services::StorageInspector;
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, EntitySheet, GpuiButton,
    GpuiNotice, NoticeHeading, NoticeLook, NoticeRow, WindowAction,
};
use bae_gpui_components::{GpuiSheet, GpuiSheetFooter, SheetHeading, SheetLayout};
use gpui::{
    div, px, AnyElement, AnyWindowHandle, App, Context, Entity, FocusHandle, IntoElement,
    ParentElement, SharedString, Styled, Window,
};

use super::StorageInspectorServices;
use crate::failed_transfer_row::{absence, notice_details};

/// A source file that moved before it uploaded: put it back, then retry. A retry goes on after
/// the sheet closes.
pub(super) struct RestoreFileSheet {
    services: StorageInspectorServices,
    /// The file the upload waits for, the last one while the sheet closes.
    missing: String,
    retrying: bool,
    error: Option<DisplayError>,
    cancel: FocusHandle,
    retry: FocusHandle,
    details: FocusHandle,
    sheet: Option<EntitySheet>,
}

impl RestoreFileSheet {
    pub(super) fn new(
        missing: String,
        inspector: &Entity<StorageInspector>,
        services: StorageInspectorServices,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(inspector, |sheet, inspector, cx| {
            let Some(missing) = inspector.read(cx).waiting_file() else { return };
            if sheet.missing != missing {
                sheet.missing = missing.to_owned();
                cx.notify();
            }
        })
        .detach();
        cx.observe(&services.theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&services.strings, |_, _, cx| cx.notify()).detach();
        Self {
            services,
            missing,
            retrying: false,
            error: None,
            cancel: cx.focus_handle(),
            retry: cx.focus_handle(),
            details: cx.focus_handle(),
            sheet: None,
        }
    }

    /// Open the sheet over its window.
    pub(super) fn present(sheet: &Entity<Self>, window: &mut Window, cx: &mut App) {
        let (stack, retry) = {
            let view = sheet.read(cx);
            (view.services.presentations.clone(), view.retry.clone().tab_stop(true))
        };
        let open = EntitySheet::open(&stack, sheet, retry, Self::face, Self::cancel, window, cx);
        sheet.update(cx, |view, _| view.sheet = Some(open));
    }

    pub(super) fn is_presented(&self, cx: &App) -> bool {
        self.sheet.as_ref().is_some_and(|sheet| sheet.is_open(cx))
    }

    pub(super) fn close(&mut self, window: &mut Window, cx: &mut App) {
        if let Some(sheet) = self.sheet.take() {
            sheet.withdraw(window, cx);
        }
    }

    /// Cancel and Escape, which wait for a retry's answer.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.retrying {
            self.close(window, cx);
        }
    }

    fn retry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.retrying {
            return;
        }
        self.retrying = true;
        self.error = None;
        cx.notify();
        let call = (self.services.commands.retry_outbox)();
        let mut command = self.services.unanswered.command();
        // The task keeps the sheet, so the answer arrives after the sheet or its window closed.
        let sheet = cx.entity();
        let window = window.window_handle();
        let app: &mut App = cx;
        app.spawn(async move |cx| {
            let answer = command.run(call).await;
            cx.update(|cx| sheet.update(cx, |sheet, cx| sheet.answered(answer, window, cx)));
            drop(command);
        })
        .detach();
    }

    fn answered(
        &mut self,
        answer: Result<(), BridgeError>,
        window: AnyWindowHandle,
        cx: &mut Context<Self>,
    ) {
        self.retrying = false;
        cx.notify();
        // Closing a window takes its sheet with it.
        let presented = self.is_presented(cx) && window.update(cx, |_, _, _| ()).is_ok();
        let Err(error) = answer else {
            if presented {
                // The window is open, as just checked.
                window
                    .update(cx, |_, window, cx| self.close(window, cx))
                    .expect("the window of an open sheet is open");
            }
            return;
        };
        diagnostics::error_upload_retry(&error);
        let strings = self.services.strings.read(cx);
        let Some(failure) = error.display_error(strings) else { return };
        if presented {
            self.error = Some(failure);
            return;
        }
        let failure = failure.rewording(|line| {
            text!(strings, Localizable, "Could not retry the upload: %@", line).into_owned()
        });
        let window = window.window_id();
        self.services.ui.update(cx, |ui, cx| ui.show_error(window, failure, None, cx));
    }

    fn face(
        &self,
        entity: &Entity<Self>,
        cancel: &WindowAction,
        covered: bool,
        cx: &App,
    ) -> AnyElement {
        let strings = self.services.strings.read(cx);
        let theme = self.services.theme.read(cx).theme();
        GpuiSheet {
            width: px(440.),
            layout: SheetLayout::Content(Some(SheetHeading {
                title: absence(&self.missing, strings),
                message: Some(
                    text!(
                        strings,
                        Localizable,
                        "Put the file back where it was when it was imported, then retry."
                    )
                    .into_owned()
                    .into(),
                ),
            })),
            content: self.content(theme, cx),
            footer: Some(self.footer(entity, cancel, theme, cx).into_any_element()),
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }

    /// The failure of a retry, while the sheet shows one.
    fn content(&self, theme: GpuiTheme, cx: &App) -> AnyElement {
        let strings = self.services.strings.read(cx);
        let notice = self.error.as_ref().map(|error| {
            let title: SharedString = error.line.clone().into();
            let mut notice = GpuiNotice::new(
                "restore-file-error",
                NoticeHeading::Line(title.clone()),
                StatusTone::Danger,
                NoticeLook::Quiet(NoticeRow::default()),
            );
            notice.details = notice_details(
                error.clone(),
                title,
                None,
                &self.details,
                &self.services.presentations,
                &self.services.strings,
            );
            notice.element(theme, strings, cx)
        });
        div()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .children(notice)
            .into_any_element()
    }

    fn footer(
        &self,
        entity: &Entity<Self>,
        cancel: &WindowAction,
        theme: GpuiTheme,
        cx: &App,
    ) -> GpuiSheetFooter {
        let strings = self.services.strings.read(cx);
        let cancel = cancel.clone();
        let cancel =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "restore-file-cancel",
                        text!(strings, Localizable, "Cancel").into_owned(),
                        &self.cancel,
                    )
                    .enabled(!self.retrying),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| cancel(window, cx),
                    cx,
                );
        let sheet = entity.downgrade();
        let retry =
            GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "restore-file-retry",
                        text!(strings, Localizable, "Retry").into_owned(),
                        &self.retry,
                    )
                    .enabled(!self.retrying),
                    theme,
                    ButtonAction::Default,
                    move |window, cx| {
                        // A released sheet has closed.
                        sheet.update_unless_released(cx, |sheet, cx| sheet.retry(window, cx));
                    },
                    cx,
                );
        GpuiSheetFooter { leading: Vec::new(), trailing: vec![cancel, retry] }
    }
}
