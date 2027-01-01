use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, ThemeSpace},
    BridgeInviteInfo,
};
use bae_gpui_bae_kit_views::{
    control::Control, focus::kept_focus, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    GpuiButton, WindowAction,
};
use bae_gpui_components::{GpuiMatchCode, GpuiProgressContainer, GpuiStep, GpuiStepActions};
use gpui::{div, App, Entity, IntoElement, ParentElement, RenderOnce, Styled, Window};

use crate::unreached_notice::unreached_notice;

/// A join running: the code to tell the inviter while it waits for approval, else the library's
/// name over what the join is doing. While the computer that keeps the library does not answer,
/// the step stays and a notice under it says so.
#[derive(IntoElement)]
pub(crate) struct GpuiWelcomeJoin {
    pub invite: BridgeInviteInfo,
    /// The number the inviter compares, once the request is sent.
    pub confirmation: Option<String>,
    pub progress: Option<Entity<GpuiProgressContainer>>,
    /// Whether the computer that keeps the library does not answer now.
    pub unanswered: bool,
    /// Stops the join, until its request may have been sent.
    pub cancel: Option<WindowAction>,
    pub theme: GpuiTheme,
    pub strings: Entity<Strings>,
}

impl RenderOnce for GpuiWelcomeJoin {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = self.theme;
        let strings = self.strings.read(cx);
        let inviter = self.invite.inviter;
        let unreached = self.unanswered.then(|| unreached_notice(true, theme, strings, cx));
        if let Some(code) = self.confirmation {
            let title = text!(strings, Localizable, "Tell %@ this code", inviter).into_owned();
            let waiting =
                text!(strings, Localizable, "Waiting for %@ to let you in…", inviter).into_owned();
            let code =
                GpuiMatchCode { code: code.into(), dialog: false, waiting: Some(waiting.into()) }
                    .element(theme);
            let content = div()
                .flex()
                .flex_col()
                .items_center()
                .gap(ThemeSpace::SECTION)
                .child(code)
                .children(unreached);
            return GpuiStep { title: title.into(), text: None, theme }
                .element("welcome-join-title", [content.into_any_element()]);
        }
        let cancel_label = text!(strings, Localizable, "Cancel").into_owned();
        let focus = kept_focus("welcome-setup-cancel", window, cx);
        let cancel = self.cancel.map(|cancel| {
            GpuiStepActions::element([GpuiButton::new(
                ButtonKind::Secondary,
                ButtonSize::Regular,
                ButtonTone::Inherited,
            )
            .element(
                Control::new("welcome-setup-cancel", cancel_label, &focus),
                theme,
                ButtonAction::Press,
                move |window, cx| cancel(window, cx),
                cx,
            )])
        });
        let content = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(ThemeSpace::SECTION)
            .children(self.progress)
            .children(unreached)
            .children(cancel);
        GpuiStep { title: self.invite.library_name.into(), text: None, theme }
            .element("welcome-join-title", [content.into_any_element()])
    }
}
