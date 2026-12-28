use std::{
    rc::Rc,
    time::{Duration, SystemTime},
};

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme},
    BridgeCountdown,
};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, ButtonSize, ButtonTone, CountdownLine, GpuiButton,
};
use bae_gpui_settings_window::GpuiSyncStatus;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, AnyElement, App, AppContext, IntoElement, ParentElement, SharedString, Styled, Window,
};

use crate::scenes::{component, preview, ComponentDraw};

#[derive(Clone, Copy)]
enum State {
    Status,
    NoTone,
    Cause,
    Countdown,
    ToneSuccess,
    Fix,
    LastSynced,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 7] = [
    component("gpui.component.sync-status.status", |w, cx| draw(State::Status, w, cx)),
    component("gpui.component.sync-status.no-tone", |w, cx| draw(State::NoTone, w, cx)),
    component("gpui.component.sync-status.cause", |w, cx| draw(State::Cause, w, cx)),
    component("gpui.component.sync-status.countdown", |w, cx| draw(State::Countdown, w, cx)),
    component("gpui.component.sync-status.tone-success", |w, cx| draw(State::ToneSuccess, w, cx)),
    component("gpui.component.sync-status.fix", |w, cx| draw(State::Fix, w, cx)),
    component("gpui.component.sync-status.last-synced", |w, cx| draw(State::LastSynced, w, cx)),
];

fn draw(state: State, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let strings = look.strings();
    let kept = window.use_keyed_state("sync-status", cx, |_, cx| {
        let strings = cx.new(|_| look.strings());
        let window_theme = GpuiWindowTheme::fixed(look.theme(), cx);
        let now = SystemTime::UNIX_EPOCH;
        let countdown = BridgeCountdown {
            key: "core.sync.cause.provider_wait.countdown".into(),
            until: now + Duration::from_secs(42),
        };
        let line = cx.new(|cx| {
            CountdownLine::new(
                countdown,
                &GpuiThemeTextStyle::DETAIL,
                GpuiThemeColor::TEXT_SECONDARY,
                strings,
                window_theme,
                now,
                Rc::new(|bug| panic!("{bug}")),
                cx,
            )
        });
        (line, cx.focus_handle())
    });
    let (countdown, focus) = kept.read(cx).clone();
    let mut status = GpuiSyncStatus {
        status: "Waiting to sync".into(),
        tone: Some(StatusTone::Warning),
        cause: None,
        countdown: None,
        fix: None,
        last_synced: None,
    };
    let cause = SharedString::from("Dropbox asked bae to slow down.");
    match state {
        State::Status => {}
        State::NoTone => status.tone = None,
        State::Cause => status.cause = Some(cause),
        State::Countdown => {
            status.cause = Some(cause);
            status.countdown = Some(CountdownLine::element(&countdown, cx));
        }
        State::ToneSuccess => status.tone = Some(StatusTone::Success),
        State::Fix => {
            let button =
                GpuiButton::new(ButtonKind::Primary, ButtonSize::Regular, ButtonTone::Inherited)
                    .element(
                        Control::new("sync-fix", "Retry now".to_owned(), &focus),
                        theme,
                        ButtonAction::Press,
                        |_, _| (),
                        cx,
                    );
            status.fix = Some(div().flex().child(button).into_any_element());
        }
        State::LastSynced => status.last_synced = Some("3 days ago".into()),
    }
    preview(div().w_full().child(status.element(theme, &strings, window, cx)))
}
