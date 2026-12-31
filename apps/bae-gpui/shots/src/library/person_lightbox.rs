//! A person's pictures at full size, over their page.

use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_fixtures::library::{
    people::{self, Person},
    person_lightbox::{pictured, unpictured, Sources},
};
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::{choose_view, window};
use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 4] = [
    shot("gpui.library.person-lightbox", answered),
    shot("gpui.library.person-lightbox.fetching", fetching),
    shot("gpui.library.person-lightbox.no-pictures", no_pictures),
    shot("gpui.library.person-lightbox.offline", offline),
];

/// The lightbox over the page of `person` in `library`, which the page's round picture opens.
fn open(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    person: Person,
    library: impl FnOnce(&Person) -> FakeLibrary,
) -> gpui::Result<CapturedShot> {
    let host = FakeBridgeHost::with_library(library(&person));
    window(renderer, name, board, host, |hands| {
        choose_view(hands, "Artists")?;
        hands.press(person.name)?;
        // The person's row in the list is the first button of that name.
        hands.press_button(person.name, 1)
    })
}

fn answered(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    open(r, name, board, people::juno(), |person| pictured(person, Sources::Answered))
}

fn fetching(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    open(r, name, board, people::juno(), |person| pictured(person, Sources::Asked))
}

fn no_pictures(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    open(r, name, board, people::tomas_unpictured(), unpictured)
}

fn offline(r: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    open(r, name, board, people::juno(), |person| pictured(person, Sources::Unreachable))
}
