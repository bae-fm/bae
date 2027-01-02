use bae_gpui_bae_kit::{
    strings::Strings, theme::GpuiWindowTheme, BridgeClosingProgress, BridgeClosingStep,
    BridgeError, BridgeErrorCategory, BridgeOpenError, BridgeStoredAt,
};
use bae_gpui_bae_kit_store::FastValueArrival;
use bae_gpui_components::{GpuiProgressContainer, GpuiProgressRing, ProgressLook, ProgressStep};
use bae_gpui_fixtures::welcome_screen as fixtures;
use bae_gpui_services::load_error::LoadError;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_welcome_screen::{GpuiWelcomeLibraryList, RowRemoval};
use gpui::{div, AnyElement, AnyView, App, AppContext, IntoElement, ParentElement, Styled, Window};

use crate::{
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
    welcome_stage::{choose, libraries, strings},
};

/// What the list shows beside its two libraries.
#[derive(Clone, Copy)]
pub(super) enum State {
    Open,
    /// The first library leaves this computer.
    Removing,
    OpenFailed,
    Unreadable,
    DamagedJoin,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.welcome-library-list.open", |w, cx| draw(State::Open, w, cx)),
    component("gpui.component.welcome-library-list.removing", |w, cx| draw(State::Removing, w, cx)),
    component("gpui.component.welcome-library-list.open-failed", |w, cx| {
        draw(State::OpenFailed, w, cx)
    }),
    component("gpui.component.welcome-library-list.unreadable", |w, cx| {
        draw(State::Unreadable, w, cx)
    }),
    component("gpui.component.welcome-library-list.damaged-join", |w, cx| {
        draw(State::DamagedJoin, w, cx)
    }),
];

/// The id of the damaged join's library.
pub(super) const DAMAGED_JOIN: &str = "3b9e07d4-51a2-4c8f-b6e3-0f2d9a7c4e81";

/// The open of `library_id` that failed with core's offer of a reset.
pub(super) fn open_failure(library_id: &str) -> LoadError {
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "The shot fails it");
    LoadError::open(
        library_id.to_owned(),
        BridgeOpenError::ResetOffered { from: BridgeStoredAt::Cloud, error: Box::new(error) },
    )
    .expect("a failed open is an error")
}

/// What the row shows while its library leaves this computer.
pub(super) fn leaving(window: &mut Window, cx: &mut App) -> RowRemoval {
    let held = window.use_keyed_state("welcome-leaving", cx, |_, cx| {
        let theme = GpuiWindowTheme::fixed(BaeShotLook::theme(), cx);
        let strings = cx.new(|_| BaeShotLook::strings());
        let turning = GpuiProgressRing::turning_ring(theme.clone(), cx);
        let closing = BridgeClosingProgress {
            step: BridgeClosingStep::LeavingLibrary,
            key: "core.library.closing_step.leaving_library".into(),
            fraction: None,
        };
        let mut view = |look, idle: AnyView| {
            let view = cx.new(|cx| {
                let idle = move |_: &Strings, _: &App| idle.clone().into_any_element();
                GpuiProgressContainer::new(strings.clone(), theme.clone(), look, idle, cx)
            });
            view.update(cx, |view, cx| {
                view.show(Some(ProgressStep::setup(&closing)), FastValueArrival::Current, cx)
            });
            view
        };
        let line = view(ProgressLook::Note, turning.clone().into());
        let ring = view(ProgressLook::Ring, turning.into());
        RowRemoval { line, ring }
    });
    held.read(cx).clone()
}

fn draw(state: State, window: &mut Window, cx: &mut App) -> AnyElement {
    let (strings, stack) = (strings(window, cx), stack(window, cx));
    let listed = libraries(match state {
        State::Unreadable => fixtures::libraries_with_an_unreadable_one(),
        State::Open | State::Removing | State::OpenFailed | State::DamagedJoin => {
            fixtures::libraries()
        }
    });
    let first = listed[0].id.clone();
    let removing = matches!(state, State::Removing);
    let list = GpuiWelcomeLibraryList {
        open_failure: matches!(state, State::OpenFailed).then(|| open_failure(&first)),
        unreadable_installation: matches!(state, State::DamagedJoin)
            .then(|| DAMAGED_JOIN.to_owned()),
        running: removing.then(|| (first, leaving(window, cx))),
        disabled: removing,
        open_library: None,
        libraries: listed,
        choose: choose(),
        stack,
        theme: BaeShotLook::theme(),
        strings,
    };
    preview(div().w_full().flex().justify_center().child(list))
}
