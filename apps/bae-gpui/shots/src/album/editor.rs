//! The release editor over the open album's page: its fields' pickers and pop-ups, Change cover
//! over it, and what a save or an apply shows while it runs.

use std::time::Duration;

use bae_gpui_app_host::SceneHands;
use bae_gpui_bae_kit::BridgeStandingCredit;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::{
    album::editor,
    people_picker::{self, standing_credit, Catalogs},
};
use bae_gpui_shot_staging::MainWindowStage;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use super::choose_in_album_menu;
use crate::{shot, Draw};

pub(crate) const SCENES: [Scene<Draw>; 18] = [
    shot("gpui.album.change-cover", change_cover),
    shot("gpui.album.change-cover.no-linked-release", change_cover_no_linked_release),
    shot("gpui.album.edit", edit),
    shot("gpui.album.edit.album-picker", edit_album_picker),
    shot("gpui.album.edit.artist", edit_artist),
    shot("gpui.album.edit.artist-musicbrainz-busy", edit_artist_musicbrainz_busy),
    shot("gpui.album.edit.artist-new", edit_artist_new),
    shot("gpui.album.edit.artist-search", edit_artist_search),
    shot("gpui.album.edit.artist-searching", edit_artist_searching),
    shot("gpui.album.edit.artist-suggested", edit_artist_suggested),
    shot("gpui.album.edit.artist-unreachable", edit_artist_unreachable),
    shot("gpui.album.edit.country", edit_country),
    shot("gpui.album.edit.cover", edit_cover),
    shot("gpui.album.edit.cue-image", edit_cue_image),
    shot("gpui.album.edit.drop-tracks", edit_drop_tracks),
    shot("gpui.album.edit.musicbrainz-busy", edit_musicbrainz_busy),
    shot("gpui.album.edit.reading-file", edit_reading_file),
    shot("gpui.album.edit.save-waiting-on-musicbrainz", edit_save_waiting),
];

/// The release editor over the page of the album that the editor boards open, in the library
/// `host`, after `act` did what the scene shows over it.
fn open_editor(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    host: FakeBridgeHost,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let stage = MainWindowStage { host, open_album: Some(editor::ALBUM.title), active: true };
    stage.capture(renderer, name, board, |hands| {
        choose_in_album_menu(hands, "Edit…")?;
        act(hands)
    })
}

fn change_cover(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = editor::choosing_a_cover(true);
    open_editor(renderer, name, board, host, |hands| hands.press("Change cover"))
}

fn change_cover_no_linked_release(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let host = editor::choosing_a_cover(false);
    open_editor(renderer, name, board, host, |hands| hands.press("Change cover"))
}

fn edit(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    open_editor(renderer, name, board, editor::library(), |_| Ok(()))
}

fn edit_country(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_editor(renderer, name, board, editor::library(), |hands| hands.press("United States"))
}

fn edit_cue_image(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_editor(renderer, name, board, editor::cue_image(), |_| Ok(()))
}

/// The editor while it reads a release picked on Find online, which closes on the pick, and
/// MusicBrainz is busy.
fn edit_musicbrainz_busy(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_editor(renderer, name, board, editor::applying_while_busy(), |hands| {
        hands.press("Automatic")?;
        hands.host.line.hold("apply_release_edit_catalog");
        // The European pressing's row: the folder's catalog number is also a chip above it.
        hands.press("Europe")
    })
}

/// The editor while its save waits on a busy MusicBrainz.
fn edit_save_waiting(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_editor(renderer, name, board, editor::saving_while_busy(), |hands| {
        hands.host.line.hold("save_release_edit");
        hands.press("Save")
    })
}

/// Change cover over the editor, on the editor boards' window.
fn edit_cover(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let host = editor::choosing_a_cover_as_imported();
    open_editor(renderer, name, board, host, |hands| hands.press("Change cover"))
}

fn edit_album_picker(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_editor(renderer, name, board, editor::as_imported(), |hands| {
        // The album pop-up, by what it shows.
        hands.press("Northbound · Mara Quill")
    })
}

/// The album artist field that credits Mara Quill alone, after the album's card, its page's
/// header and the now playing bar, which say the name too.
const MARA: (&str, usize) = ("Mara Quill", 4);

/// The editor with its album artist field, which credits `credits`, open on its dropdown:
/// `opener` is the field's words and which of them on the page it is. With `catalogs`, the
/// person has typed a name, which they answer as they say.
fn open_artist_picker(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    credits: Vec<BridgeStandingCredit>,
    catalogs: Option<Catalogs>,
    opener: (&str, usize),
) -> gpui::Result<CapturedShot> {
    let host = editor::crediting(people_picker::field(credits), catalogs);
    open_editor(renderer, name, board, host, |hands| {
        hands.press_nth(opener.0, opener.1)?;
        if catalogs.is_some() {
            hands.type_text(people_picker::TYPED)?;
            // The library's search waits for its own pause, and the catalogs' for a longer one.
            hands.pass(Duration::from_millis(500))?;
        }
        Ok(())
    })
}

/// The field that credits Mara Quill alone, after the typed name's answers from `catalogs`,
/// if the person typed one.
fn open_on_mara(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    catalogs: Option<Catalogs>,
) -> gpui::Result<CapturedShot> {
    let credits = vec![standing_credit("Mara Quill", false, None)];
    open_artist_picker(renderer, name, board, credits, catalogs, MARA)
}

fn edit_artist(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_on_mara(renderer, name, board, None)
}

fn edit_artist_musicbrainz_busy(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_on_mara(renderer, name, board, Some(Catalogs::Busy))
}

fn edit_artist_new(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let mut mara = standing_credit("Mara Quill", false, None);
    mara.credited.join = Some(" & ".into());
    let credits = vec![mara, standing_credit("Juno Vale", true, None)];
    let opener = ("Mara Quill & Juno Vale 1 new", 0);
    open_artist_picker(renderer, name, board, credits, None, opener)
}

fn edit_artist_suggested(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let suggested = Some(people_picker::suggestions());
    let credits = vec![standing_credit("Juno Vale", true, suggested)];
    open_artist_picker(renderer, name, board, credits, None, ("Juno Vale New", 0))
}

fn edit_artist_search(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_on_mara(renderer, name, board, Some(Catalogs::Answered))
}

fn edit_artist_searching(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_on_mara(renderer, name, board, Some(Catalogs::Answering))
}

fn edit_artist_unreachable(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_on_mara(renderer, name, board, Some(Catalogs::OutOfReach))
}

/// The editor while its save reads the rip that the sheet's pop-up picked.
fn edit_reading_file(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_editor(renderer, name, board, editor::reading_a_file(), |hands| {
        hands.host.line.hold("save_release_edit");
        hands.press("Save")
    })
}

/// The alert that asks before Save deletes the data of the tracks that the ignored sheet made.
fn edit_drop_tracks(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    open_editor(renderer, name, board, editor::dropping_tracks(), |hands| hands.press("Save"))
}
