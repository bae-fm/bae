use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayName, MemberAccessWords},
    diagnostics::AppBug,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeInvite, BridgeInviteShown, BridgeStorageLocation,
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shown_text, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    GpuiButton, WindowAction,
};
use bae_gpui_components::{
    GpuiProgress, GpuiProgressTrack, GpuiScanCode, ProgressFill, SelectableText,
};
use gpui::{
    div, px, AnyElement, App, FocusHandle, IntoElement, ParentElement, Pixels, SharedString,
    Styled, Window,
};

/// Hands the code's text to the system's share sheet.
pub(crate) type ShareCode = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// One button of an invite's sheet: its focus and what it does.
pub(crate) struct SheetButton {
    pub focus: FocusHandle,
    pub press: WindowAction,
}

pub(crate) const INVITE_WIDTH: Pixels = px(440.);

/// What the invite's sheet shows: while sync shares the library with the invited address, a bar
/// saying so, what holds it or why the code waits; while it makes an invite that names nobody, a
/// bar saying that; then the code to scan or enter on their device.
pub(crate) struct GpuiInvite<'a> {
    pub invite: &'a BridgeInvite,
    /// Where the library is stored, which names the provider the invite shares through.
    pub storage: &'a BridgeStorageLocation,
    /// Why coven holds the invite's work, when it does.
    pub held: Option<AnyElement>,
    /// That the computer keeping the library does not answer, which shows under a code.
    pub away: Option<AnyElement>,
    pub failure: Option<AnyElement>,
    pub share: Option<ShareCode>,
    /// Takes a code that no QR symbol holds.
    pub report_bug: Rc<dyn Fn(AppBug)>,
}

impl GpuiInvite<'_> {
    pub(crate) fn element(
        mut self,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let body = match &self.invite.shown {
            BridgeInviteShown::Granting => match self.held.take() {
                Some(held) => held,
                None => self.sharing(theme, strings, window, cx),
            },
            BridgeInviteShown::WaitingForStorage => match &self.invite.label {
                Some(address) => self.waiting(address, theme, strings, cx),
                None => self.sharing(theme, strings, window, cx),
            },
            BridgeInviteShown::Code { code, .. } => {
                self.code(code.clone(), theme, strings, window, cx)
            }
        };
        let shows_code = matches!(self.invite.shown, BridgeInviteShown::Code { .. });
        let away = self.away.take().filter(|_| shows_code);
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::GROUP)
            .child(body)
            .children(away)
            .children(self.failure.take())
            .into_any_element()
    }

    /// While the grant waits for this computer to reach its storage, this line stands in place
    /// of a bar.
    fn waiting(
        &self,
        address: &str,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &mut App,
    ) -> AnyElement {
        let provider = self.storage.display_name(strings);
        let message =
            text!(strings, Core, "ui.gpui.invite.code_after_reconnect", &*provider, address);
        let message: SharedString = message.into_owned().into();
        div()
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(shown_text(message, cx))
            .into_any_element()
    }

    /// The bar that says sync is sharing the library with the address, or making the invite that
    /// has none.
    fn sharing(
        &self,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let label = match &self.invite.label {
            Some(address) => {
                text!(strings, Localizable, "Sharing the library with %@…", address.as_str())
            }
            None => text!(strings, Core, "core.invite.making"),
        };
        let label: SharedString = label.into_owned().into();
        let track = GpuiProgressTrack::kept(
            "invite-sharing".into(),
            "invite-sharing-track",
            &label,
            ProgressFill::Indeterminate,
            theme,
            window,
            cx,
        );
        GpuiProgress::labelled(label, track, theme, cx).into_any_element()
    }

    /// The code to scan, with what an S3 invite says about its key under it.
    fn code(
        &self,
        code: String,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let code: SharedString = code.into();
        let scan = GpuiScanCode {
            instruction: text!(strings, Localizable, "Scan or enter the code on their device.")
                .into_owned()
                .into(),
            qr: code.clone(),
            code,
            share: self.share.clone(),
            report_bug: self.report_bug.clone(),
        }
        .element(theme, strings, window, cx);
        let lines = self
            .invite
            .access
            .key_line(strings)
            .zip(self.invite.access.unused_invite_line(strings));
        let detail = || {
            GpuiThemeTextStyle::DETAIL
                .styled_div(true)
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
        };
        let key = lines.map(|(key_line, unused_line)| {
            [
                detail()
                    .child(SelectableText {
                        id: "invite-key".into(),
                        text: key_line.into_owned().into(),
                        cut: None,
                        single_line: true,
                        theme,
                    })
                    .into_any_element(),
                detail()
                    .text_center()
                    .child(shown_text(unused_line.into_owned(), cx))
                    .into_any_element(),
            ]
        });
        div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(ThemeSpace::EDGE)
            .child(scan)
            .children(key.into_iter().flatten())
            .into_any_element()
    }
}

/// *Done*, which closes the invite's sheet.
pub(crate) fn done_button(
    done: SheetButton,
    theme: GpuiTheme,
    strings: &Strings,
    cx: &App,
) -> AnyElement {
    button(
        "invite-done",
        text!(strings, Localizable, "Done").into_owned(),
        done,
        GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited),
        ButtonAction::Default,
        true,
        theme,
        cx,
    )
}

/// A sheet's button, with its caption under the id `id`.
#[expect(clippy::too_many_arguments, reason = "a button's look, words and state")]
pub(crate) fn button(
    id: &'static str,
    label: String,
    button: SheetButton,
    look: GpuiButton,
    action: ButtonAction,
    enabled: bool,
    theme: GpuiTheme,
    cx: &App,
) -> AnyElement {
    let SheetButton { focus, press } = button;
    look.element(
        Control::new(id, label, &focus).enabled(enabled),
        theme,
        action,
        move |window, cx| press(window, cx),
        cx,
    )
    .into_any_element()
}
