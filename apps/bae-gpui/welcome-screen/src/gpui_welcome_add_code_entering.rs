use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, ThemeSpace},
    BridgeError,
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shot_text, ButtonAction, ButtonKind, GpuiButton,
    Presentations, WindowAction,
};
use bae_gpui_components::{GpuiSheet, GpuiSheetFooter, SheetHeading, SheetLayout};
use bae_gpui_form_fields::TextEditor;
use gpui::{
    div, px, App, Entity, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
};

use crate::failure_notice::{focus_of, FailureNotice};

/// The sheet that asks for a restore code or an invite to a library.
#[derive(IntoElement)]
pub(crate) struct GpuiWelcomeAddCodeEntering {
    pub code: Entity<TextEditor>,
    /// The library of the join this device had under way, shown while the field is empty: its code
    /// is kept, so Join resumes it.
    pub resumed_join: Option<SharedString>,
    pub error: Option<BridgeError>,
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
        let title = text!(strings, Localizable, "Enter code").into_owned();
        let message =
            text!(strings, Localizable, "Enter your restore code, or an invite to a library.")
                .into_owned();
        let cancel_label = text!(strings, Localizable, "Cancel").into_owned();
        let library_label = text!(strings, Localizable, "Library").into_owned();
        let (confirm_id, confirm_label, can_confirm) = if self.resumed_join.is_some() {
            ("welcome-code-join", text!(strings, Localizable, "Join").into_owned(), true)
        } else {
            let label = text!(strings, Localizable, "Continue").into_owned();
            ("welcome-code-continue", label, self.can_continue)
        };
        let library = self.resumed_join.map(|name| {
            div()
                .flex()
                .justify_between()
                .gap(ThemeSpace::GROUP)
                .child(shot_text(library_label, cx))
                .child(
                    div()
                        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                        .child(shot_text(name, cx)),
                )
        });
        let error = self.error.and_then(|error| {
            FailureNotice {
                id: "welcome-code-failure",
                title: None,
                advice: None,
                error: &error,
                retry: None,
            }
            .element(&self.stack, theme, &self.strings, window, cx)
        });
        let cancel_focus = focus_of("welcome-code-cancel", window, cx);
        let confirm_focus = focus_of(confirm_id, window, cx);
        let (cancel, confirm) = (self.cancel, self.confirm);
        let cancel = GpuiButton::default().element(
            Control::new("welcome-code-cancel", cancel_label, &cancel_focus),
            theme,
            ButtonAction::Press,
            move |window, cx| cancel(window, cx),
            cx,
        );
        let confirm = GpuiButton { kind: ButtonKind::Primary, ..Default::default() }.element(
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
                GpuiSheetFooter { leading: Vec::new(), trailing: vec![cancel, confirm] }
                    .into_any_element(),
            ),
            theme,
            dimmed: self.covered,
        }
    }
}
