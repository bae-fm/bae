use bae_gpui_bae_kit::{
    bridge_recovery_lines,
    strings::Strings,
    text,
    theme::{GpuiTheme, ThemeSpace},
    BridgeError, BridgeMessage,
};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    GpuiButton, GpuiRow, NoticeLook, NoticeRow, Presentations, RowText, RowValue, WindowAction,
};
use bae_gpui_components::{GpuiSheet, GpuiSheetFooter, SheetHeading, SheetLayout};
use bae_gpui_form_fields::TextEditor;
use gpui::{
    div, px, App, Entity, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
};

use crate::{failure_notice::FailureNotice, unreached_notice::unreached_notice};

/// What the sheet asks for a code for.
pub(crate) enum CodeRequest {
    /// Add a library, with a restore code or an invite.
    Add,
    /// Restore over this computer's copy of a library, with what that does to the copy and the
    /// button that scans the code.
    RestoreOver { warning: BridgeMessage, scan: WindowAction },
    /// Finish a restore under way, with the button that scans the code.
    FinishRestore { scan: WindowAction },
}

/// The sheet that asks for a restore code or an invite to a library, or for the code that
/// restores over this computer's copy of one.
#[derive(IntoElement)]
pub(crate) struct GpuiWelcomeAddCodeEntering {
    pub request: CodeRequest,
    pub code: Entity<TextEditor>,
    /// The library of the join this device had under way, shown while the field is empty: its code
    /// is kept, so Join resumes it.
    pub resumed_join: Option<SharedString>,
    pub error: Option<BridgeError>,
    /// Whether the last setup did not reach the computer that keeps the library, so that the
    /// button starts it again.
    pub unreached: bool,
    pub can_continue: bool,
    /// Whether an alert covers the sheet.
    pub covered: bool,
    pub cancel: WindowAction,
    pub confirm: WindowAction,
    pub stack: Entity<Presentations>,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeAddCodeEntering {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let strings = self.strings.read(cx);
        let (title, message, confirm_words) = match &self.request {
            CodeRequest::Add => {
                let title = text!(strings, Localizable, "Enter code");
                let message = text!(
                    strings,
                    Localizable,
                    "Enter your restore code, or an invite to a library."
                );
                (title, message, text!(strings, Localizable, "Continue"))
            }
            CodeRequest::RestoreOver { warning, .. } => {
                let title = text!(strings, Localizable, "Restore this library");
                let message = strings.message(warning);
                (title, message, text!(strings, Localizable, "Restore"))
            }
            CodeRequest::FinishRestore { .. } => {
                let title = text!(strings, Localizable, "Finish restoring this library");
                let line = strings.message(&BridgeMessage {
                    key: bridge_recovery_lines().restore_unfinished,
                    args: Vec::new(),
                });
                (title, line, text!(strings, Localizable, "Finish restoring"))
            }
        };
        let (title, message) = (title.into_owned(), message.into_owned());
        let confirm_words = confirm_words.into_owned();
        let cancel_label = text!(strings, Localizable, "Cancel").into_owned();
        let library_label = text!(strings, Localizable, "Library").into_owned();
        let (confirm_id, confirm_label, can_confirm) = if self.unreached {
            ("welcome-code-try-again", text!(strings, Localizable, "Try again").into_owned(), true)
        } else if self.resumed_join.is_some() {
            ("welcome-code-join", text!(strings, Localizable, "Join").into_owned(), true)
        } else {
            ("welcome-code-continue", confirm_words, self.can_continue)
        };
        let library = self.resumed_join.map(|name| {
            let row = GpuiRow {
                value: Some(RowValue::Line(RowText { text: name, tone: None })),
                ..GpuiRow::new(library_label)
            };
            row.element(theme, self.strings.read(cx), cx)
        });
        let error = self.error.and_then(|error| {
            if self.unreached {
                return Some(unreached_notice(false, theme, self.strings.read(cx), cx));
            }
            FailureNotice {
                id: "welcome-code-failure",
                title: None,
                error: &error,
                button: None,
                look: NoticeLook::Quiet(NoticeRow::default()),
            }
            .element(&self.stack, theme, &self.strings, window, cx)
        });
        let scan = match self.request {
            CodeRequest::Add => None,
            CodeRequest::RestoreOver { scan, .. } | CodeRequest::FinishRestore { scan } => {
                Some(scan)
            }
        };
        let scan = scan.map(|scan| {
            let label = text!(self.strings.read(cx), Localizable, "Scan code…").into_owned();
            let focus = kept_focus("welcome-code-scan", window, cx);
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("welcome-code-scan", label, &focus),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| scan(window, cx),
                    cx,
                )
        });
        let cancel_focus = kept_focus("welcome-code-cancel", window, cx);
        let confirm_focus = kept_focus(confirm_id, window, cx);
        let (cancel, confirm) = (self.cancel, self.confirm);
        let cancel =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("welcome-code-cancel", cancel_label, &cancel_focus),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| cancel(window, cx),
                    cx,
                );
        let confirm =
            GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(confirm_id, confirm_label, &confirm_focus).enabled(can_confirm),
                    theme,
                    ButtonAction::Default,
                    move |window, cx| confirm(window, cx),
                    cx,
                );
        let content = div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED)
            .children(library)
            .child(self.code)
            .children(error);
        GpuiSheet {
            width: px(400.),
            layout: SheetLayout::Content(Some(SheetHeading {
                title: title.into(),
                message: Some(message.into()),
            })),
            content: content.into_any_element(),
            footer: Some(
                GpuiSheetFooter {
                    leading: scan.into_iter().collect(),
                    trailing: vec![cancel, confirm],
                }
                .into_any_element(),
            ),
            theme,
            dimmed: self.covered,
        }
    }
}
