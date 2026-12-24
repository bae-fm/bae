use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeAskedLibrary, BridgeAskedLibraryListing, BridgeLibraryListing};
use bae_gpui_bae_kit_services::LibraryListing;
use bae_gpui_bae_kit_views::Logo;
use bae_gpui_fixtures::welcome_screen as fixtures;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use bae_gpui_welcome_screen::GpuiWelcomeHome;
use gpui::{AnyElement, App, IntoElement, Window};

use crate::{
    gpui_presentations::stack,
    gpui_welcome_library_list::{leaving, open_failure, DAMAGED_JOIN},
    scenes::{component, ComponentDraw},
    welcome_stage::{choose, libraries, strings, welcome_window},
};

/// What the screen's computer has.
#[derive(Clone, Copy)]
enum State {
    Libraries,
    Empty,
    Removing,
    OpenFailed,
    Unreadable,
    DamagedJoin,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 6] = [
    component("gpui.component.welcome-home.libraries", |w, cx| draw(State::Libraries, w, cx)),
    component("gpui.component.welcome-home.empty", |w, cx| draw(State::Empty, w, cx)),
    component("gpui.component.welcome-home.removing", |w, cx| draw(State::Removing, w, cx)),
    component("gpui.component.welcome-home.open-failed", |w, cx| draw(State::OpenFailed, w, cx)),
    component("gpui.component.welcome-home.unreadable", |w, cx| draw(State::Unreadable, w, cx)),
    component("gpui.component.welcome-home.damaged-join", |w, cx| draw(State::DamagedJoin, w, cx)),
];

fn draw(state: State, window: &mut Window, cx: &mut App) -> AnyElement {
    let (strings, stack) = (strings(window, cx), stack(window, cx));
    let theme = BaeShotLook::COMPONENT.theme();
    let listed = match state {
        State::Empty => Vec::new(),
        State::Unreadable => libraries(fixtures::libraries_with_an_unreadable_one()),
        State::Libraries | State::Removing | State::OpenFailed | State::DamagedJoin => {
            libraries(fixtures::libraries())
        }
    };
    let first = listed.first().map(|library| library.id.clone());
    let removing = matches!(state, State::Removing);
    let failed = first.clone().filter(|_| matches!(state, State::OpenFailed));
    let listing = BridgeLibraryListing {
        has_libraries: !listed.is_empty(),
        libraries: listed,
        active_neighbors: None,
    };
    let home = GpuiWelcomeHome {
        logo: Rc::new(move |side, cx| {
            Logo { side, bob: true, glow: true, theme }.element("welcome-logo".into(), cx)
        }),
        load_error: failed.as_deref().map(open_failure),
        running: first.filter(|_| removing).map(|id| (id, leaving(window, cx))),
        unreadable_installation: matches!(state, State::DamagedJoin)
            .then(|| DAMAGED_JOIN.to_owned()),
        listing: LibraryListing::Listed(BridgeAskedLibraryListing {
            listing,
            // The library that failed to open is the first one listed.
            asked: failed.map(|id| BridgeAskedLibrary { id, listed: true }),
        }),
        launch_problem: None,
        setup_error: None,
        unfinished: None,
        busy: removing,
        open_library: None,
        choose: choose(),
        stack,
        theme,
        strings,
    };
    welcome_window(home, cx).into_any_element()
}
