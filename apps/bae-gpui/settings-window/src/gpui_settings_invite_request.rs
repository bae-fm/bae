use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiTheme, ThemeSpace},
};
use bae_gpui_bae_kit_views::{ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton};
use bae_gpui_components::{GpuiMatchCode, SheetHeading};
use gpui::{div, px, AnyElement, App, IntoElement, ParentElement, Pixels, Styled};

use crate::gpui_invite::{button, SheetButton};

pub(crate) const REQUEST_WIDTH: Pixels = px(400.);

/// A join request is titled with the name of who asks, over what the number is compared with.
pub(crate) fn request_heading(name: &str, strings: &Strings) -> SheetHeading {
    let title = text!(strings, Localizable, "%@ wants to join", name);
    let message = text!(strings, Core, "ui.gpui.invite.approve_if_codes_match");
    SheetHeading { title: title.into_owned().into(), message: Some(message.into_owned().into()) }
}

/// The number the asking device shows, which *Approve* is for when it matches.
pub(crate) fn request_content(
    confirmation: String,
    failure: Option<AnyElement>,
    theme: GpuiTheme,
) -> AnyElement {
    let code =
        GpuiMatchCode { code: confirmation.into(), dialog: true, waiting: None }.element(theme);
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(ThemeSpace::GROUP)
        .child(code)
        .children(failure)
        .into_any_element()
}

/// A join request's answers. *Close* keeps the request; the invite's row opens it again.
pub(crate) struct RequestButtons {
    pub busy: bool,
    pub close: SheetButton,
    pub decline: SheetButton,
    pub approve: SheetButton,
}

impl RequestButtons {
    /// The footer's leading and trailing buttons.
    pub(crate) fn elements(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> (Vec<AnyElement>, Vec<AnyElement>) {
        let close = button(
            "invite-close",
            text!(strings, Localizable, "Close").into_owned(),
            self.close,
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited),
            ButtonAction::Press,
            true,
            theme,
            cx,
        );
        let decline = button(
            "invite-decline",
            text!(strings, Localizable, "Decline").into_owned(),
            self.decline,
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited),
            ButtonAction::Press,
            !self.busy,
            theme,
            cx,
        );
        let approve = button(
            "invite-approve",
            text!(strings, Localizable, "Approve").into_owned(),
            self.approve,
            GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited),
            ButtonAction::Press,
            !self.busy,
            theme,
            cx,
        );
        (vec![close], vec![decline, approve])
    }
}
