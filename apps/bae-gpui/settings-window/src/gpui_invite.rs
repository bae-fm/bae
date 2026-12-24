use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::MemberAccessWords,
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeInvite, BridgeInviteShown, BridgeMessage, BridgePendingWait,
};
use bae_gpui_bae_kit_store::FastValueArrival;
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shot_text, ButtonAction, ButtonKind, GpuiButton,
    GpuiErrorLine, WindowAction,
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

/// Below the title, while this computer can't reach its storage and sync hasn't shared the
/// library with the invited address: the sheet says this in place of a bar.
pub(crate) fn code_waits_message(
    invite: &BridgeInvite,
    offline: bool,
    provider_name: &str,
    strings: &Strings,
) -> Option<SharedString> {
    let waits =
        matches!(invite.shown, BridgeInviteShown::Granting) && offline && invite.held.is_none();
    waits.then(|| {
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
            BridgeInviteShown::Granting => match &self.invite.held {
                Some(held) => Some(held_reason(held, theme, strings, cx)),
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

/// Why coven holds the invite's work: a refused check or a failed grant, which
/// cancelling the invite ends.
fn held_reason(
    held: &BridgePendingWait,
    theme: GpuiTheme,
    strings: &Strings,
    cx: &App,
) -> AnyElement {
    let key = held.reason.key.clone();
    let reason = strings.message(&BridgeMessage { key, args: Vec::new() });
    let detail = held.reason.detail.as_ref().map(|detail| {
        GpuiThemeTextStyle::MONO
            .styled_div(true)
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(SelectableText {
                id: "invite-held-detail".into(),
                text: detail.clone().into(),
                cut: None,
                single_line: false,
                theme,
            })
    });
    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(ThemeSpace::RELATED)
        .child(GpuiErrorLine::element("invite-held", reason, theme, cx))
        .children(detail)
        .into_any_element()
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
