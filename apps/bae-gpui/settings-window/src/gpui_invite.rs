use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, MemberAccessWords},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeInvite, BridgeInviteShown, BridgeMessage, BridgePendingWait,
};
use bae_gpui_bae_kit_store::FastValueArrival;
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shot_text, ButtonAction, ButtonKind, GpuiButton, WindowAction,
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

/// Whether sync can't share the library with the invited address while this computer can't
/// reach its storage, and nothing else holds the invite's work.
pub(crate) fn waits_for_sharing(invite: &BridgeInvite, offline: bool) -> bool {
    matches!(invite.shown, BridgeInviteShown::Granting) && offline && invite.held.is_none()
}

/// Below the title, while this computer can't reach its storage and sync hasn't shared the
/// library with the invited address: the sheet says this in place of a bar.
pub(crate) fn code_waits_message(
    invite: &BridgeInvite,
    offline: bool,
    provider_name: &str,
    strings: &Strings,
) -> Option<SharedString> {
    waits_for_sharing(invite, offline).then(|| {
        let message = text!(
            strings,
            Core,
            "ui.gpui.invite.code_after_reconnect",
            provider_name,
            invite.label.as_str()
        );
        message.into_owned().into()
    })
}

/// What the invite's sheet shows: while sync shares the library with the invited address, a bar
/// saying so, or what holds it; then the code to scan or enter on their device.
pub(crate) struct GpuiInvite<'a> {
    pub invite: &'a BridgeInvite,
    /// Whether the sync state says this computer can't reach its storage.
    pub offline: bool,
    /// Why coven holds the invite's work, when it does.
    pub held: Option<AnyElement>,
    pub failure: Option<AnyElement>,
    pub share: Option<ShareCode>,
    /// Takes a code that no QR symbol holds.
    pub report_bug: Rc<dyn Fn(&str)>,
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
                Some(held) => Some(held),
                None if !self.offline => Some(self.sharing(theme, strings, window, cx)),
                None => None,
            },
            BridgeInviteShown::Code { code, .. } => {
                Some(self.code(code.clone(), theme, strings, window, cx))
            }
        };
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::GROUP)
            .children(body)
            .children(self.failure.take())
            .into_any_element()
    }

    /// The bar that says sync is sharing the library with the address.
    fn sharing(
        &self,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let label =
            text!(strings, Localizable, "Sharing the library with %@…", self.invite.label.as_str());
        let label: SharedString = label.into_owned().into();
        let track = window.use_keyed_state("invite-sharing", cx, |_, cx| {
            let mut track = GpuiProgressTrack::new("invite-sharing-track", theme, cx);
            track.show(label.clone(), ProgressFill::Indeterminate, FastValueArrival::Current, cx);
            track
        });
        track.update(cx, |track, cx| track.set_theme(theme, cx));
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
                    .child(shot_text(unused_line.into_owned(), cx))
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

/// Why coven holds the invite's work, a refused check or a failed grant, which
/// cancelling the invite ends. *Details* has the error behind it.
pub(crate) fn held_failure(held: &BridgePendingWait, strings: &Strings) -> DisplayError {
    let key = held.reason.key.clone();
    let line = strings.message(&BridgeMessage { key, args: Vec::new() });
    DisplayError { detail: held.reason.detail.clone(), ..DisplayError::new(line.to_string()) }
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
        GpuiButton { kind: ButtonKind::Primary, ..Default::default() },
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
